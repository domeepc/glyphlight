//! Games over the network for a few friends. One of them, or a program without a window, hosts and decides everything;
//! the others join by its address and a key. What is sent is bytes, whose meaning is the game's: it must check them.
//!
//! Whoever holds the key is trusted: they could pose as another guest. Those without it can neither join nor read.
//! shortcut: IPv4 only, as one socket for both does not work the same on every system.
use crate::rand::Rng;
use glam::{Quat, Vec3};
use renet::{ChannelConfig, ConnectionConfig, RenetClient, SendType};
use renetcode::{
    ClientAuthentication, ConnectToken, DisconnectReason, NetcodeClient, NetcodeServer, ServerAuthentication,
    ServerConfig, ServerResult, generate_random_bytes,
};
use std::collections::VecDeque;
use std::fmt;
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::str::FromStr;
use std::time::{Duration, Instant};

/// The host, among the peers of a guest.
pub const HOST: u32 = 0;
/// Longest message sent with `Send::Once`: it must fit one packet.
pub const MOST_ONCE: usize = 1200;
/// Longest message sent with `Send::Surely`.
pub const MOST_SURELY: usize = 1 << 20;
/// Longest greeting of a guest.
pub const MOST_HELLO: usize = 255;
/// Most guests of one host.
pub const MOST_GUESTS: usize = 1024;

/// Seconds without a word before the other side is given up.
const PATIENCE: i32 = 10;
/// Told apart from other games by the key, and from other versions of this protocol by this.
const PROTOCOL: u64 = 0x676C_7970_6800_0001;
/// Must be in the token and known to the host, but where packets go is kept here: a host behind a router does not know
/// its own address.
const NOWHERE: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 1);
/// Bytes a peer is sent at each `flush`, 4 megabits a second at 60 a second.
/// shortcut: this does not adapt to the line, a slow one loses packets while much is sent.
const BUDGET: u64 = 8000;
/// Bytes that may wait for a peer's receipt.
const WAITING: usize = 4 * MOST_SURELY;
/// What of a long message goes into one packet.
const PART: usize = 1100;
/// Packets read in one `update`, so that a flood cannot hold up the frame for ever.
const FLOOD: usize = 4096;
/// Channels. The first is served first, so that a long message does not hold up what is urgent.
const ONCE: u8 = 0;
const SURELY: u8 = 1;

/// What lets someone join. Written out and read back as 64 hexadecimal digits.
#[derive(Clone, PartialEq, Eq)]
pub struct Key([u8; 32]);

impl Key {
    /// A new one, from the system's own randomness.
    pub fn random() -> Self {
        Self(generate_random_bytes())
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl FromStr for Key {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim().as_bytes();
        let digit = |c: u8| (c as char).to_digit(16).ok_or("a key has only the digits 0 to 9 and a to f");
        if text.len() != 64 {
            return Err("a key has 64 digits");
        }
        let mut key = [0; 32];
        for (byte, pair) in key.iter_mut().zip(text.chunks(2)) {
            *byte = (digit(pair[0])? << 4 | digit(pair[1])?) as u8;
        }
        Ok(Self(key))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Send {
    /// May be lost, and may arrive out of order. For what the next one replaces: where everyone is.
    Once,
    /// Arrives, and in the order sent. For what must not be missed.
    Surely,
}

/// Why a peer is gone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// It left, or the host put this guest out or closed the game.
    Closed,
    /// Nothing was heard of it for ten seconds.
    Silent,
    /// The host never answered: a wrong address, key or version, or no way through its router. It does not say which.
    NoAnswer,
    /// The host has all the guests it takes.
    Full,
    /// It sent what is no part of the protocol, or too much is waiting for it.
    Broken,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Event {
    /// A guest came in, with what it gave `Net::join` to say; or the host let this guest in, and then `hello` is empty.
    Joined {
        peer: u32,
        hello: Vec<u8>,
    },
    /// For a guest it is the end: a new `Net` is needed to join again.
    Left {
        peer: u32,
        why: Why,
    },
    Message {
        peer: u32,
        bytes: Vec<u8>,
    },
}

/// The messages to and from one peer, over packets that may be lost.
struct Link {
    peer: u32,
    /// The id that renetcode knows it by.
    id: u64,
    packets: RenetClient,
    /// The parts so far of a long message.
    parts: Vec<u8>,
}

impl Link {
    fn new(peer: u32, id: u64) -> Self {
        let channel = |channel_id, send_type| ChannelConfig { channel_id, max_memory_usage_bytes: WAITING, send_type };
        let resend_time = Duration::from_millis(300);
        let both =
            vec![channel(ONCE, SendType::Unreliable), channel(SURELY, SendType::ReliableOrdered { resend_time })];
        let packets = RenetClient::new(ConnectionConfig {
            available_bytes_per_tick: BUDGET,
            server_channels_config: both.clone(),
            client_channels_config: both,
        });
        Self { peer, id, packets, parts: Vec::new() }
    }

    fn send(&mut self, bytes: &[u8], how: Send) -> bool {
        match how {
            Send::Once if bytes.len() <= MOST_ONCE => self.packets.send_message(ONCE, bytes.to_vec()),
            Send::Surely if bytes.len() <= MOST_SURELY => {
                let count = bytes.len().div_ceil(PART).max(1);
                // Or renet would end the connection.
                if !self.packets.can_send_message(SURELY, bytes.len() + count) {
                    return false;
                }
                for i in 0..count {
                    // Each part says whether more follow.
                    let mut part = vec![(i + 1 < count) as u8];
                    part.extend(&bytes[i * PART..bytes.len().min((i + 1) * PART)]);
                    self.packets.send_message(SURELY, part);
                }
            }
            _ => return false,
        }
        true
    }

    /// Takes in what a packet held. False if it breaks the protocol.
    fn receive(&mut self, packet: &[u8], events: &mut VecDeque<Event>) -> bool {
        // renet's own cutting of long messages, which is not used here: it panics on a part past the last (2.0.1).
        if matches!(packet.first(), Some(2 | 3)) {
            return false;
        }
        self.packets.process_packet(packet);
        while let Some(bytes) = self.packets.receive_message(ONCE) {
            events.push_back(Event::Message { peer: self.peer, bytes: bytes.to_vec() });
        }
        while let Some(part) = self.packets.receive_message(SURELY) {
            let Some((&more, part)) = part.split_first() else { return false };
            if self.parts.len() + part.len() > MOST_SURELY {
                return false;
            }
            self.parts.extend(part);
            if more == 0 {
                events.push_back(Event::Message { peer: self.peer, bytes: std::mem::take(&mut self.parts) });
            }
        }
        !self.packets.is_disconnected()
    }
}

/// Whether renetcode can read a packet without harm: before it decrypts, 2.0.0 panics on a packet number of more than
/// 8 bytes, on one near the largest, and on a packet with no room for its seal.
fn sound(packet: &[u8]) -> bool {
    let Some(first) = packet.first() else { return false };
    let number = (first >> 4) as usize;
    number < 8 && packet.len() >= 1 + number + 16
}

/// The socket, and what `Net::worsen` does to what goes out.
struct Line {
    socket: UdpSocket,
    delay: f32,
    loss: f32,
    rng: Rng,
    /// Packets held back, each until a time.
    late: Vec<(Duration, SocketAddr, Vec<u8>)>,
}

impl Line {
    fn send(&mut self, now: Duration, to: SocketAddr, packet: &[u8]) {
        if self.rng.unit() < self.loss {
            return;
        }
        if self.delay > 0.0 {
            let delay = Duration::from_secs_f32(self.delay * self.rng.range(0.5, 1.5));
            self.late.push((now + delay, to, packet.to_vec()));
            return;
        }
        // A packet the system does not take is one more lost on the way.
        let _ = self.socket.send_to(packet, to);
    }

    fn release(&mut self, now: Duration) {
        self.late.retain(|(due, to, packet)| {
            let wait = *due > now;
            if !wait {
                let _ = self.socket.send_to(packet, *to);
            }
            wait
        });
    }
}

enum End {
    Host { server: Box<NetcodeServer>, guests: Vec<Link>, last: u32 },
    Guest { client: Box<NetcodeClient>, host: SocketAddr, link: Box<Link> },
}

/// One end of the connection. Each frame: `update`, read `next` until it is empty, `send`, `flush`. Dropping it tells the
/// others.
///
/// Nothing runs beside the game: if it stands still for ten seconds, the others give it up.
pub struct Net {
    line: Line,
    end: End,
    events: VecDeque<Event>,
    /// Time gone by for the protocol, from 0, so that no one's clock need be right.
    now: Duration,
    updated: Instant,
}

impl Net {
    /// Waits for up to `guests` others on a UDP port, 0 for any that is free. Only games that give the same `version`
    /// meet. Guests from outside the local network need the port forwarded on the host's router.
    pub fn host(port: u16, key: &Key, version: u64, guests: usize) -> io::Result<Self> {
        if !(1..=MOST_GUESTS).contains(&guests) {
            return Err(io::Error::new(ErrorKind::InvalidInput, "a host takes 1 to 1024 guests"));
        }
        let server = NetcodeServer::new(ServerConfig {
            current_time: Duration::ZERO,
            max_clients: guests,
            protocol_id: PROTOCOL ^ version,
            public_addresses: vec![NOWHERE],
            authentication: ServerAuthentication::Secure { private_key: key.0 },
        });
        Self::open(port, End::Host { server: Box::new(server), guests: Vec::new(), last: HOST })
    }

    /// Asks the host at `address` ("192.168.1.5:7777", or a name in place of the number) to be let in. `hello` is what
    /// the host hears with it, such as a name, at most `MOST_HELLO` bytes. Looking up a name can take seconds.
    pub fn join(address: &str, key: &Key, version: u64, hello: &[u8]) -> io::Result<Self> {
        let invalid = |why| io::Error::new(ErrorKind::InvalidInput, why);
        if hello.len() > MOST_HELLO {
            return Err(invalid("a greeting has at most 255 bytes"));
        }
        let host = address.to_socket_addrs()?.find(|a| a.is_ipv4()).ok_or_else(|| invalid("no IPv4 address"))?;
        let mut greeting = [0; 256];
        greeting[0] = hello.len() as u8;
        greeting[1..=hello.len()].copy_from_slice(hello);
        let id = u64::from_le_bytes(generate_random_bytes());
        // It never expires: by whose clock would it?
        let forever = u32::MAX as u64;
        let connect_token = ConnectToken::generate(
            Duration::ZERO,
            PROTOCOL ^ version,
            forever,
            id,
            PATIENCE,
            vec![NOWHERE],
            Some(&greeting),
            &key.0,
        )
        .map_err(io::Error::other)?;
        let client = NetcodeClient::new(Duration::ZERO, ClientAuthentication::Secure { connect_token })
            .map_err(io::Error::other)?;
        Self::open(0, End::Guest { client: Box::new(client), host, link: Box::new(Link::new(HOST, id)) })
    }

    fn open(port: u16, end: End) -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port))?;
        socket.set_nonblocking(true)?;
        let seed = u32::from_le_bytes(generate_random_bytes());
        let line = Line { socket, delay: 0.0, loss: 0.0, rng: Rng::new(seed), late: Vec::new() };
        Ok(Self { line, end, events: VecDeque::new(), now: Duration::ZERO, updated: Instant::now() })
    }

    /// The UDP port this end uses.
    pub fn port(&self) -> u16 {
        self.line.socket.local_addr().map_or(0, |a| a.port())
    }

    /// Takes in what has arrived. Call it once a frame, then read `next`.
    pub fn update(&mut self) {
        let passed = self.updated.elapsed();
        self.updated += passed;
        self.advance(passed);
    }

    fn advance(&mut self, passed: Duration) {
        // While this end stood still, as when it loads, it could not hear the others: that is no silence of theirs.
        let passed = passed.min(Duration::from_secs(1));
        self.now += passed;
        self.line.release(self.now);
        match &mut self.end {
            End::Host { server, guests, .. } => {
                server.update(passed);
                guests.iter_mut().for_each(|g| g.packets.update(passed));
            }
            End::Guest { client, host, link } => {
                link.packets.update(passed);
                let was = client.is_disconnected();
                if let Some((packet, _)) = client.update(passed) {
                    self.line.send(self.now, *host, packet);
                }
                if !was && let Some(why) = gone(client) {
                    self.events.push_back(Event::Left { peer: HOST, why });
                }
            }
        }
        // One more than the longest that is right, to tell one that was cut off.
        let mut buffer = [0; 1401];
        for _ in 0..FLOOD {
            match self.line.socket.recv_from(&mut buffer) {
                Ok((n, from)) if n < buffer.len() && sound(&buffer[..n]) => self.receive(from, &mut buffer[..n]),
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                // Windows tells here that an earlier packet reached no one.
                Err(_) => {}
            }
        }
        let End::Host { server, guests, .. } = &mut self.end else { return };
        for i in (0..guests.len()).rev() {
            match server.update_client(guests[i].id) {
                ServerResult::PacketToSend { addr, payload } => self.line.send(self.now, addr, payload),
                ServerResult::ClientDisconnected { addr, payload, .. } => {
                    if let Some(packet) = payload {
                        self.line.send(self.now, addr, packet);
                    }
                    self.events.push_back(Event::Left { peer: guests.remove(i).peer, why: Why::Silent });
                }
                _ => {}
            }
        }
    }

    fn receive(&mut self, from: SocketAddr, packet: &mut [u8]) {
        match &mut self.end {
            End::Host { server, guests, last } => match server.process_packet(from, packet) {
                ServerResult::PacketToSend { addr, payload } => self.line.send(self.now, addr, payload),
                ServerResult::ClientConnected { client_id, addr, user_data, payload } => {
                    self.line.send(self.now, addr, payload);
                    *last += 1;
                    guests.push(Link::new(*last, client_id));
                    let hello = user_data[1..=user_data[0] as usize].to_vec();
                    self.events.push_back(Event::Joined { peer: *last, hello });
                }
                ServerResult::ClientDisconnected { client_id, .. } => {
                    guests.retain(|g| {
                        if g.id == client_id {
                            self.events.push_back(Event::Left { peer: g.peer, why: Why::Closed });
                        }
                        g.id != client_id
                    });
                }
                ServerResult::Payload { client_id, payload } => {
                    let Some(guest) = guests.iter_mut().find(|g| g.id == client_id) else { return };
                    if !guest.receive(payload, &mut self.events) {
                        let peer = guest.peer;
                        self.close(peer);
                        self.events.push_back(Event::Left { peer, why: Why::Broken });
                    }
                }
                ServerResult::None => {}
            },
            End::Guest { client, host, link } => {
                if from != *host || client.is_disconnected() {
                    return;
                }
                let was = client.is_connected();
                let sane = client.process_packet(packet).is_none_or(|p| link.receive(p, &mut self.events));
                if !was && client.is_connected() {
                    self.events.push_back(Event::Joined { peer: HOST, hello: Vec::new() });
                }
                if let Some(why) = gone(client) {
                    self.events.push_back(Event::Left { peer: HOST, why });
                } else if !sane {
                    self.close(HOST);
                    self.events.push_back(Event::Left { peer: HOST, why: Why::Broken });
                }
            }
        }
    }

    /// What happened, oldest first. Read them all each frame.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    /// Puts a message in line for a peer. False if it is not there, the message is too long, or too much is still
    /// waiting for it. A guest can send once it has `Joined`.
    pub fn send(&mut self, peer: u32, bytes: &[u8], how: Send) -> bool {
        match &mut self.end {
            End::Host { guests, .. } => guests.iter_mut().find(|g| g.peer == peer),
            End::Guest { client, link, .. } => (client.is_connected() && peer == HOST).then_some(&mut **link),
        }
        .is_some_and(|link| link.send(bytes, how))
    }

    /// Sends what is in line, up to 8000 bytes to a peer. What was sent `Once` beyond that is lost, the rest waits for
    /// the next call. Call it once a frame, after the last `send`.
    pub fn flush(&mut self) {
        match &mut self.end {
            End::Host { server, guests, .. } => {
                for guest in guests {
                    for packet in guest.packets.get_packets_to_send() {
                        if let Ok((addr, packet)) = server.generate_payload_packet(guest.id, &packet) {
                            self.line.send(self.now, addr, packet);
                        }
                    }
                }
            }
            End::Guest { client, host, link } => {
                if !client.is_connected() {
                    return;
                }
                for packet in link.packets.get_packets_to_send() {
                    if let Ok((_, packet)) = client.generate_payload_packet(&packet) {
                        self.line.send(self.now, *host, packet);
                    }
                }
            }
        }
    }

    /// Puts a guest out, or leaves the host. No `Left` follows here, and nothing more comes from it. What was not yet
    /// flushed is lost.
    pub fn remove(&mut self, peer: u32) -> bool {
        self.events.retain(|e| match e {
            Event::Joined { peer: p, .. } | Event::Left { peer: p, .. } | Event::Message { peer: p, .. } => *p != peer,
        });
        self.close(peer)
    }

    fn close(&mut self, peer: u32) -> bool {
        // More than once, as nobody confirms it. Without it the other side waits ten seconds.
        const TIMES: usize = 5;
        match &mut self.end {
            End::Host { server, guests, .. } => {
                let Some(i) = guests.iter().position(|g| g.peer == peer) else { return false };
                let guest = guests.remove(i);
                if let ServerResult::ClientDisconnected { addr, payload: Some(packet), .. } =
                    server.disconnect(guest.id)
                {
                    (0..TIMES).for_each(|_| self.line.send(self.now, addr, packet));
                }
            }
            End::Guest { client, host, .. } => {
                if peer != HOST || client.is_disconnected() {
                    return false;
                }
                if let Ok((_, packet)) = client.disconnect() {
                    (0..TIMES).for_each(|_| self.line.send(self.now, *host, packet));
                }
            }
        }
        true
    }

    /// Makes the line worse than it is, to try a game out: what this end sends arrives `delay` seconds later, give or
    /// take half of that, and the share `loss` of it (0 to 1) never.
    pub fn worsen(&mut self, delay: f32, loss: f32) {
        // Also turns what is not a number into 0.
        self.line.delay = delay.max(0.0).min(PATIENCE as f32);
        self.line.loss = loss.max(0.0);
    }
}

impl Drop for Net {
    fn drop(&mut self) {
        self.flush();
        // There is no later for what `worsen` holds back.
        self.line.release(Duration::MAX);
        self.worsen(0.0, 0.0);
        let peers = match &self.end {
            End::Host { guests, .. } => guests.iter().map(|g| g.peer).collect(),
            End::Guest { .. } => vec![HOST],
        };
        for peer in peers {
            self.close(peer);
        }
    }
}

fn gone(client: &NetcodeClient) -> Option<Why> {
    Some(match client.disconnect_reason()? {
        DisconnectReason::ConnectionDenied => Why::Full,
        DisconnectReason::ConnectionTimedOut => Why::Silent,
        DisconnectReason::DisconnectedByServer | DisconnectReason::DisconnectedByClient => Why::Closed,
        _ => Why::NoAnswer,
    })
}

/// Smooths what someone else moves: news of it comes unevenly and is missed, so it is drawn a little in the past,
/// between the two places known on either side.
#[derive(Clone)]
pub struct Track {
    /// Seconds in the past. More than twice the time between two messages rides out the loss of one.
    pub delay: f32,
    /// Places by the sender's clock, oldest first.
    places: VecDeque<(f64, Vec3, Quat)>,
    /// The moment drawn, by the same clock.
    shown: f64,
}

impl Default for Track {
    fn default() -> Self {
        Self { delay: 0.1, places: VecDeque::new(), shown: 0.0 }
    }
}

impl Track {
    /// Where it was at `time` seconds on the sender's clock. News older than what is known, and what is not finite, is
    /// left out.
    pub fn push(&mut self, time: f64, position: Vec3, rotation: Quat) {
        let newer = self.places.back().is_none_or(|last| time > last.0);
        if !newer || !time.is_finite() || !position.is_finite() || !rotation.is_finite() {
            return;
        }
        if self.places.is_empty() {
            self.shown = time;
        }
        self.places.push_back((time, position, rotation));
        // Two seconds at 60 a second, for a caller who pushes and never steps.
        if self.places.len() > 120 {
            self.places.pop_front();
        }
    }

    /// Lets `dt` seconds pass and tells where to draw it: it stays at the last place known when no more comes. None
    /// before the first.
    pub fn step(&mut self, dt: f32) -> Option<(Vec3, Quat)> {
        let last = self.places.back()?.0;
        let aim = last - self.delay as f64;
        let behind = aim - (self.shown + dt as f64);
        self.shown = if behind.abs() > 0.5 {
            // Too far off to catch up with unseen: after a stall.
            aim
        } else {
            // News is a sudden step of `last`: a little faster or slower keeps the pace even.
            self.shown + dt as f64 * (1.0 + behind.clamp(-0.1, 0.1))
        };
        self.shown = self.shown.min(last);
        while self.places.len() > 1 && self.places[1].0 <= self.shown {
            self.places.pop_front();
        }
        let (start, from, turned) = self.places[0];
        let Some(&(end, to, turn)) = self.places.get(1) else { return Some((from, turned)) };
        let way = ((self.shown - start) / (end - start)).clamp(0.0, 1.0) as f32;
        Some((from.lerp(to, way), turned.slerp(turn, way)))
    }
}

/// What a guest did and the host has not yet confirmed, numbered from 1. The guest moves its own figure at once; when
/// word comes from the host it takes the place given, confirms, and does what is left again.
#[derive(Clone, Default)]
pub struct Inputs<T> {
    confirmed: u32,
    waiting: VecDeque<T>,
}

impl<T> Inputs<T> {
    /// Adds one and gives its number.
    pub fn push(&mut self, input: T) -> u32 {
        self.waiting.push_back(input);
        self.confirmed + self.waiting.len() as u32
    }

    /// The host has done all up to `number`. Older news and numbers never given are ignored.
    pub fn confirm(&mut self, number: u32) {
        let done = number.saturating_sub(self.confirmed) as usize;
        if done <= self.waiting.len() {
            self.waiting.drain(..done);
            self.confirmed += done as u32;
        }
    }

    /// Those not yet confirmed with their numbers, oldest first.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (u32, &T)> {
        self.waiting.iter().enumerate().map(|(i, input)| (self.confirmed + 1 + i as u32, input))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: Duration = Duration::from_millis(16);

    fn pair(version: u64, guests: usize) -> (Net, Key, String) {
        let key = Key::random();
        let host = Net::host(0, &key, version, guests).unwrap();
        let address = format!("127.0.0.1:{}", host.port());
        (host, key, address)
    }

    /// Lets both run for a while, by a clock that is faster than the real one, and gives what happened to each.
    fn run(host: &mut Net, guest: &mut Net, ticks: usize) -> [Vec<Event>; 2] {
        let mut events = [Vec::new(), Vec::new()];
        for _ in 0..ticks {
            for (net, events) in [&mut *host, &mut *guest].into_iter().zip(&mut events) {
                net.advance(TICK);
                events.extend(std::iter::from_fn(|| net.next()));
                net.flush();
            }
            // Loopback is quick but not instant everywhere.
            std::thread::sleep(Duration::from_micros(200));
        }
        events
    }

    #[test]
    fn friends_meet_talk_and_part() {
        let (mut host, key, address) = pair(7, 7);
        let key: Key = key.to_string().parse().unwrap();
        let mut guest = Net::join(&address, &key, 7, b"Ann").unwrap();
        assert!(!guest.send(HOST, b"too soon", Send::Surely));
        let [came, met] = run(&mut host, &mut guest, 60);
        assert_eq!(came, [Event::Joined { peer: 1, hello: b"Ann".to_vec() }]);
        assert_eq!(met, [Event::Joined { peer: HOST, hello: vec![] }]);

        // A minute's stall is not held against the other side.
        guest.advance(Duration::from_secs(60));
        assert_eq!(guest.next(), None);
        assert!(guest.send(HOST, b"hi", Send::Once) && host.send(1, b"", Send::Surely));
        assert!(!host.send(2, b"nobody", Send::Once) && !host.send(1, &[0; MOST_ONCE + 1], Send::Once));
        assert!(host.send(1, &[9; MOST_ONCE], Send::Once) && !host.send(1, &vec![0; MOST_SURELY + 1], Send::Surely));
        let [heard, told] = run(&mut host, &mut guest, 10);
        assert_eq!(heard, [Event::Message { peer: 1, bytes: b"hi".to_vec() }]);
        assert_eq!(told.len(), 2);
        assert!(told.contains(&Event::Message { peer: HOST, bytes: vec![] }));
        assert!(told.contains(&Event::Message { peer: HOST, bytes: vec![9; MOST_ONCE] }));

        drop(guest);
        std::thread::sleep(TICK);
        host.advance(TICK);
        assert_eq!(host.next(), Some(Event::Left { peer: 1, why: Why::Closed }));
        let mut again = Net::join(&address, &key, 7, b"").unwrap();
        assert_eq!(run(&mut host, &mut again, 60)[0], [Event::Joined { peer: 2, hello: vec![] }]);
        drop(host);
        std::thread::sleep(TICK);
        again.advance(TICK);
        assert_eq!(again.next(), Some(Event::Left { peer: HOST, why: Why::Closed }));
    }

    #[test]
    fn a_bad_line_loses_nothing_that_is_sent_surely() {
        let (mut host, key, address) = pair(1, 1);
        let mut guest = Net::join(&address, &key, 1, b"").unwrap();
        host.worsen(0.1, 0.2);
        guest.worsen(0.1, 0.2);
        run(&mut host, &mut guest, 400);
        let world: Vec<u8> = (0..300_000u32).map(|i| (i / 7) as u8).collect();
        assert!(host.send(1, &world, Send::Surely) && host.send(1, b"after", Send::Surely));
        let [_, told] = run(&mut host, &mut guest, 1500);
        let messages = [world, b"after".to_vec()].map(|bytes| Event::Message { peer: HOST, bytes });
        assert!(told == messages, "{} events", told.len());
    }

    #[test]
    fn those_who_do_not_belong_stay_out() {
        let (mut host, key, address) = pair(1, 1);
        for (key, version) in [(&Key::random(), 1), (&key, 2)] {
            let mut stranger = Net::join(&address, key, version, b"").unwrap();
            let [came, met] = run(&mut host, &mut stranger, 700);
            assert!(came.is_empty());
            assert_eq!(met, [Event::Left { peer: HOST, why: Why::NoAnswer }]);
        }
        let mut guest = Net::join(&address, &key, 1, b"").unwrap();
        run(&mut host, &mut guest, 60);
        let mut late = Net::join(&address, &key, 1, b"").unwrap();
        assert_eq!(run(&mut host, &mut late, 60), [vec![], vec![Event::Left { peer: HOST, why: Why::Full }]]);
        // The guest stands still, and is given up.
        let mut gone = Vec::new();
        for _ in 0..700 {
            host.advance(TICK);
            gone.extend(host.next());
        }
        assert_eq!(gone, [Event::Left { peer: 1, why: Why::Silent }]);

        assert!(Net::host(0, &key, 1, 0).is_err() && Net::host(0, &key, 1, MOST_GUESTS + 1).is_err());
        assert!(Net::join("nowhere", &key, 1, b"").is_err() && Net::join(&address, &key, 1, &[0; 256]).is_err());
        assert!("12".parse::<Key>().is_err() && "é".repeat(32).parse::<Key>().is_err());
    }

    /// Each of these made the crates below panic.
    #[test]
    fn no_packet_brings_the_game_down() {
        let (mut host, key, address) = pair(1, 2);
        let mut guest = Net::join(&address, &key, 1, b"").unwrap();
        run(&mut host, &mut guest, 60);
        // From the guest's own address, as a forger would make it seem.
        let mut rng = Rng::new(5);
        for first in 0..=255u8 {
            for length in 0..40 {
                let mut packet: Vec<u8> =
                    (0..length).map(|_| if first % 2 == 0 { 255 } else { rng.index(256) as u8 }).collect();
                if let Some(b) = packet.first_mut() {
                    *b = first;
                }
                guest.line.socket.send_to(&packet, &address).unwrap();
            }
            host.advance(Duration::ZERO);
        }
        run(&mut host, &mut guest, 30);
        assert!(host.send(1, b"still there", Send::Once));

        // One who holds the key: a slice past the last of a message, as renet would write it.
        let End::Guest { client, host: to, .. } = &mut guest.end else { unreachable!() };
        // Number 9 of 1, and 1200 bytes long, or renet refuses it before it gets that far.
        let mut slice = vec![2, 9, SURELY, 0, 9, 1, 0x44, 0xB0];
        slice.extend([7; 1200]);
        let (_, packet) = client.generate_payload_packet(&slice).unwrap();
        guest.line.socket.send_to(packet, *to).unwrap();
        assert_eq!(run(&mut host, &mut guest, 5)[0], [Event::Left { peer: 1, why: Why::Broken }]);
    }

    #[test]
    fn a_track_is_even_though_its_news_is_not() {
        let mut track = Track::default();
        assert!(track.step(0.1).is_none());
        track.push(f64::NAN, Vec3::ZERO, Quat::IDENTITY);
        track.push(1.0, Vec3::NAN, Quat::IDENTITY);
        assert!(track.step(0.1).is_none());
        // One unit a second, told 20 times a second, never two lost in a row, and some of it late.
        let mut rng = Rng::new(2);
        let (mut last, mut lost, mut post) = (0.0, false, Vec::new());
        for frame in 0..600 {
            let now = frame as f64 / 60.0;
            if frame % 3 == 0 {
                lost = !lost && rng.unit() < 0.2;
            }
            if frame % 3 == 0 && !lost {
                post.push((now + rng.range(0.0, 0.03) as f64, now));
            }
            post.retain(|&(due, sent)| {
                if due <= now {
                    track.push(sent, Vec3::X * sent as f32, Quat::IDENTITY);
                }
                due > now
            });
            let Some((at, _)) = track.step(1.0 / 60.0) else { continue };
            if frame > 60 {
                let speed = (at.x - last) * 60.0;
                assert!((0.8..1.2).contains(&speed), "{speed} at frame {frame}");
                assert!((0.05..0.25).contains(&(now as f32 - at.x)), "{} behind", now as f32 - at.x);
            }
            last = at.x;
        }
        // Then silence: it stays at the last place known.
        let still = [(); 100].map(|_| track.step(0.1).unwrap().0.x)[99];
        assert_eq!(still, track.places.back().unwrap().1.x);
    }

    #[test]
    fn inputs_wait_until_they_are_confirmed() {
        let mut inputs = Inputs::default();
        assert_eq!([inputs.push('a'), inputs.push('b'), inputs.push('c')], [1, 2, 3]);
        inputs.confirm(2);
        inputs.confirm(1);
        inputs.confirm(9);
        assert_eq!(inputs.iter().collect::<Vec<_>>(), [(3, &'c')]);
        assert_eq!(inputs.push('d'), 4);
    }
}
