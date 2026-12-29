//! One gamepad, sampled each frame. Linux reads evdev, Windows XInput (so only pads that speak it, as Xbox's do) and
//! macOS Apple's GameController; elsewhere there is never a pad.
use glam::Vec2;

/// Buttons are held states, named by where they sit on the pad.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct PadState {
    /// Left stick or D-pad, y up.
    pub stick: Vec2,
    pub south: bool,
    pub east: bool,
    pub west: bool,
    pub north: bool,
    pub right_shoulder: bool,
    pub start: bool,
}

/// A stick within a circle, y up, with a radial dead zone. Any direction on the D-pad goes before it.
#[cfg(any(target_os = "linux", target_os = "macos", windows, test))]
fn steer(dpad: Vec2, stick: Vec2) -> Vec2 {
    const DEAD: f32 = 0.2;
    let len = stick.length();
    if dpad != Vec2::ZERO {
        dpad.normalize()
    } else if len <= DEAD {
        Vec2::ZERO
    } else {
        stick / len * ((len - DEAD) / (1.0 - DEAD)).min(1.0)
    }
}

/// Turns raw axis values (y down, as evdev reports them) into a stick.
#[cfg(any(target_os = "linux", test))]
fn normalise(raw: [i32; 2], range: [(i32, i32); 2]) -> Vec2 {
    let axis = |i: usize| {
        let (min, max) = range[i];
        let half = (max as f32 - min as f32) * 0.5;
        if half > 0.0 { ((raw[i] as f32 - min as f32) / half - 1.0).clamp(-1.0, 1.0) } else { 0.0 }
    };
    Vec2::new(axis(0), -axis(1))
}

#[cfg(target_os = "linux")]
mod os {
    use super::{PadState, normalise, steer};
    use evdev::{AbsoluteAxisCode as Abs, Device, KeyCode as Key};
    use glam::Vec2;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{Receiver, channel};
    use std::time::Duration;

    const RESCAN: Duration = Duration::from_secs(2);

    fn find() -> Option<Device> {
        evdev::enumerate().map(|(_, d)| d).find(|d| {
            d.supported_keys().is_some_and(|k| k.contains(Key::BTN_SOUTH))
                && d.supported_absolute_axes().is_some_and(|a| a.contains(Abs::ABS_X))
        })
    }

    fn read(d: &Device) -> std::io::Result<PadState> {
        let keys = d.get_key_state()?;
        let abs = d.get_abs_state()?;
        let has = |a: Abs| d.supported_absolute_axes().is_some_and(|set| set.contains(a));
        let value = |a: Abs| if has(a) { abs[a.0 as usize].value } else { 0 };
        let range = |a: Abs| (abs[a.0 as usize].minimum, abs[a.0 as usize].maximum);
        let hat = Vec2::new(value(Abs::ABS_HAT0X) as f32, -value(Abs::ABS_HAT0Y) as f32);
        let stick = if has(Abs::ABS_Y) {
            normalise([value(Abs::ABS_X), value(Abs::ABS_Y)], [range(Abs::ABS_X), range(Abs::ABS_Y)])
        } else {
            Vec2::ZERO
        };
        // Sony and Nintendo drivers name these by position. The Xbox convention, which nearly
        // everything else follows, sends BTN_X (= BTN_NORTH) from the left button.
        let positional = matches!(d.input_id().vendor(), 0x054c | 0x057e);
        let (west, north) = if positional { (Key::BTN_WEST, Key::BTN_NORTH) } else { (Key::BTN_NORTH, Key::BTN_WEST) };
        Ok(PadState {
            stick: steer(hat, stick),
            south: keys.contains(Key::BTN_SOUTH),
            east: keys.contains(Key::BTN_EAST),
            west: keys.contains(west),
            north: keys.contains(north),
            right_shoulder: keys.contains(Key::BTN_TR),
            start: keys.contains(Key::BTN_START),
        })
    }

    pub struct Gamepad {
        pad: Option<Device>,
        found: Receiver<Device>,
        /// Tells the scanning thread to rest.
        open: Arc<AtomicBool>,
    }

    impl Gamepad {
        /// Looking for pads opens and closes every input device, which takes many milliseconds,
        /// so it happens on its own thread.
        pub fn new() -> Self {
            let (send, found) = channel();
            let open = Arc::new(AtomicBool::new(false));
            let busy = open.clone();
            std::thread::spawn(move || {
                loop {
                    if !busy.load(Ordering::Relaxed)
                        && let Some(pad) = find()
                    {
                        busy.store(true, Ordering::Relaxed);
                        if send.send(pad).is_err() {
                            return;
                        }
                    }
                    std::thread::sleep(RESCAN);
                }
            });
            Self { pad: None, found, open }
        }

        pub fn poll(&mut self) -> PadState {
            if self.pad.is_none() {
                self.pad = self.found.try_recv().ok();
            }
            match self.pad.as_ref().map(read) {
                Some(Ok(state)) => state,
                // Unplugged: everything is released.
                Some(Err(_)) => {
                    self.pad = None;
                    self.open.store(false, Ordering::Relaxed);
                    PadState::default()
                }
                None => PadState::default(),
            }
        }
    }
}

#[cfg(windows)]
mod os {
    use super::{PadState, steer};
    use glam::{Vec2, vec2};
    use std::time::{Duration, Instant};

    /// `XINPUT_STATE`.
    #[repr(C)]
    #[derive(Default)]
    struct State {
        packet: u32,
        buttons: u16,
        triggers: [u8; 2],
        left: [i16; 2],
        right: [i16; 2],
    }

    #[link(name = "xinput1_4", kind = "raw-dylib")]
    unsafe extern "system" {
        fn XInputGetState(user: u32, state: *mut State) -> u32;
    }

    const USERS: u32 = 4;
    /// Asking after a pad that is not there takes long, so one place is asked this often, each in turn.
    const RESCAN: Duration = Duration::from_millis(500);

    fn read(user: u32) -> Option<PadState> {
        let mut state = State::default();
        // SAFETY: `State` is laid out as Windows declares it, and lives through the call.
        (unsafe { XInputGetState(user, &mut state) } == 0).then(|| pad(&state))
    }

    fn pad(state: &State) -> PadState {
        let held = |bit: u16| state.buttons & bit != 0;
        let way = |plus, minus| held(plus) as i8 as f32 - held(minus) as i8 as f32;
        PadState {
            stick: steer(vec2(way(8, 4), way(1, 2)), Vec2::from(state.left.map(|v| v as f32 / 32767.0))),
            south: held(0x1000),
            east: held(0x2000),
            west: held(0x4000),
            north: held(0x8000),
            right_shoulder: held(0x200),
            start: held(0x10),
        }
    }

    pub struct Gamepad {
        user: u32,
        /// When to ask the next place. None while there is a pad at `user`.
        next: Option<Instant>,
    }

    impl Gamepad {
        pub fn new() -> Self {
            Self { user: 0, next: Some(Instant::now()) }
        }

        pub fn poll(&mut self) -> PadState {
            let now = Instant::now();
            if self.next.is_some_and(|next| now < next) {
                return PadState::default();
            }
            let state = read(self.user);
            self.next = None;
            if state.is_none() {
                self.user = (self.user + 1) % USERS;
                self.next = Some(now + RESCAN);
            }
            state.unwrap_or_default()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn xinput_is_there_and_its_bits_are_read_right() {
            assert_eq!(size_of::<State>(), 16);
            for _ in 0..USERS {
                Gamepad::new().poll();
            }
            let state = State { buttons: 0x1000 | 1, left: [32767, 0], ..Default::default() };
            assert_eq!(pad(&state), PadState { stick: Vec2::Y, south: true, ..Default::default() });
            let state = State { buttons: 0x10, left: [0, -32768], ..Default::default() };
            assert_eq!(pad(&state), PadState { stick: Vec2::NEG_Y, start: true, ..Default::default() });
        }
    }
}

#[cfg(target_os = "macos")]
mod os {
    use super::{PadState, steer};
    use glam::vec2;
    use miniquad::native::apple::frameworks::ObjcId;
    use objc::rc::autoreleasepool;
    use objc::runtime::{BOOL, NO};
    use objc::{class, msg_send, sel, sel_impl};

    #[link(name = "GameController", kind = "framework")]
    unsafe extern "C" {}

    pub struct Gamepad;

    impl Gamepad {
        pub fn new() -> Self {
            Self
        }

        /// The first controller that has sticks. Apple names the buttons as they lie on an Xbox pad.
        pub fn poll(&mut self) -> PadState {
            // SAFETY: the selectors are GameController's own since macOS 10.15, which Metal here needs too, with the
            // types it declares; a message to nil gives 0.
            autoreleasepool(|| unsafe {
                let pads: ObjcId = msg_send![class!(GCController), controllers];
                let count: usize = msg_send![pads, count];
                let found = (0..count).find_map(|i| {
                    let controller: ObjcId = msg_send![pads, objectAtIndex: i];
                    let pad: ObjcId = msg_send![controller, extendedGamepad];
                    (!pad.is_null()).then_some(pad)
                });
                let Some(pad) = found else { return PadState::default() };
                let stick = |stick: ObjcId| {
                    let (x, y): (ObjcId, ObjcId) = (msg_send![stick, xAxis], msg_send![stick, yAxis]);
                    let (x, y): (f32, f32) = (msg_send![x, value], msg_send![y, value]);
                    vec2(x, y)
                };
                let held = |button: ObjcId| {
                    let held: BOOL = msg_send![button, isPressed];
                    held != NO
                };
                PadState {
                    stick: steer(stick(msg_send![pad, dpad]), stick(msg_send![pad, leftThumbstick])),
                    south: held(msg_send![pad, buttonA]),
                    east: held(msg_send![pad, buttonB]),
                    west: held(msg_send![pad, buttonX]),
                    north: held(msg_send![pad, buttonY]),
                    right_shoulder: held(msg_send![pad, rightShoulder]),
                    start: held(msg_send![pad, buttonMenu]),
                }
            })
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn the_framework_answers() {
            super::Gamepad::new().poll();
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod os {
    use super::PadState;

    pub struct Gamepad;

    impl Gamepad {
        pub fn new() -> Self {
            Self
        }

        pub fn poll(&mut self) -> PadState {
            PadState::default()
        }
    }
}

pub use os::Gamepad;

impl Default for Gamepad {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticks_have_a_round_dead_zone_and_point_up() {
        let range = [(-32768, 32767), (0, 255)];
        let stick = |raw| steer(Vec2::ZERO, normalise(raw, range));
        assert_eq!(stick([0, 128]), Vec2::ZERO);
        assert_eq!(stick([4000, 110]), Vec2::ZERO);
        assert!((stick([32767, 128]) - Vec2::X).length() < 0.01);
        assert!((stick([0, 0]) - Vec2::Y).length() < 0.01);
        assert!((stick([32767, 0]).length() - 1.0).abs() < 1e-3);
        assert_eq!(normalise([5, 5], [(0, 0), (0, 0)]), Vec2::ZERO);
        assert!((steer(Vec2::ONE, Vec2::NEG_X) - Vec2::splat(0.5f32.sqrt())).length() < 1e-6);
    }
}
