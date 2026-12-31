//! A small mono-sample mixer on a maudio playback device. Silent, never fatal, when there is no device.
use maudio::audio::sample_rate::SampleRate;
use maudio::device::Device;
use maudio::device::device_builder::{DeviceBuilder, DeviceBuilderOps};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

pub const RATE: u32 = 44100;
/// One-shots that can sound at once; further ones are dropped.
const SHOTS: usize = 32;
/// Time constant of every gain change, so nothing clicks.
const GLIDE_SECONDS: f32 = 0.05;

enum Msg {
    Play(Arc<[f32]>, f32, f32),
    Loop(usize, f32, f32),
    Master(f32),
}

/// Equal-power left and right gains for `pan` in -1..1.
fn sides(gain: f32, pan: f32) -> [f32; 2] {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    [gain * angle.cos(), gain * angle.sin()]
}

struct Voice {
    samples: Arc<[f32]>,
    next: usize,
    gain: [f32; 2],
}

pub struct Mixer {
    shots: Vec<Voice>,
    /// Each with the gain it is gliding toward. One that has fallen silent waits at its first sample.
    loops: Vec<(Voice, [f32; 2])>,
    master: f32,
    master_to: f32,
}

impl Mixer {
    pub fn new(loops: Vec<Arc<[f32]>>) -> Self {
        Self {
            shots: Vec::with_capacity(SHOTS),
            loops: loops.into_iter().map(|samples| (Voice { samples, next: 0, gain: [0.0; 2] }, [0.0; 2])).collect(),
            master: 1.0,
            master_to: 1.0,
        }
    }

    pub fn play(&mut self, samples: Arc<[f32]>, gain: f32, pan: f32) {
        if self.shots.len() < SHOTS && !samples.is_empty() {
            self.shots.push(Voice { samples, next: 0, gain: sides(gain, pan) });
        }
    }

    pub fn set_loop(&mut self, slot: usize, gain: f32, pan: f32) {
        // One that is no number would never leave the gain it glides from.
        if let Some((_, to)) = self.loops.get_mut(slot).filter(|_| gain.is_finite() && pan.is_finite()) {
            *to = sides(gain, pan);
        }
    }

    pub fn set_master(&mut self, gain: f32) {
        if gain.is_finite() {
            self.master_to = gain;
        }
    }

    /// Writes interleaved stereo over the whole of `out`.
    pub fn fill(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let glide = 1.0 - (-1.0 / (GLIDE_SECONDS * RATE as f32)).exp();
        for frame in out.as_chunks_mut::<2>().0 {
            let mut sum = [0.0f32; 2];
            for (voice, to) in &mut self.loops {
                if voice.samples.is_empty() {
                    continue;
                }
                // Rewound while unheard, so that it always begins at its beginning when raised.
                if *to == [0.0; 2] && voice.gain.iter().all(|g| g.abs() < 1e-4) {
                    (voice.next, voice.gain) = (0, [0.0; 2]);
                    continue;
                }
                let s = voice.samples[voice.next];
                voice.next = (voice.next + 1) % voice.samples.len();
                for side in 0..2 {
                    voice.gain[side] += (to[side] - voice.gain[side]) * glide;
                    sum[side] += s * voice.gain[side];
                }
            }
            self.shots.retain_mut(|v| {
                let s = v.samples[v.next];
                v.next += 1;
                sum[0] += s * v.gain[0];
                sum[1] += s * v.gain[1];
                v.next < v.samples.len()
            });
            self.master += (self.master_to - self.master) * glide;
            frame[0] = (sum[0] * self.master).tanh();
            frame[1] = (sum[1] * self.master).tanh();
        }
    }

    fn receive(&mut self, inbox: &Receiver<Msg>) {
        while let Ok(msg) = inbox.try_recv() {
            match msg {
                Msg::Play(samples, gain, pan) => self.play(samples, gain, pan),
                Msg::Loop(slot, gain, pan) => self.set_loop(slot, gain, pan),
                Msg::Master(gain) => self.set_master(gain),
            }
        }
    }
}

/// The open device and the way to talk to its mixer.
pub struct Audio {
    live: Option<(Device<f32>, SyncSender<Msg>)>,
}

impl Audio {
    /// `loops` are silent until `set_loop` raises them, and each then plays from its beginning.
    pub fn open(loops: Vec<Arc<[f32]>>) -> Self {
        let (outbox, inbox) = sync_channel(256);
        let mut mixer = Mixer::new(loops);
        let device = DeviceBuilder::playback()
            .f32()
            .playback_channels(2)
            .sample_rate(SampleRate::Sr44100)
            .with_callback(move |_, out| {
                mixer.receive(&inbox);
                mixer.fill(out);
            })
            .and_then(|mut device| device.device_start().map(|()| device));
        let live = match device {
            Ok(device) => Some((device, outbox)),
            Err(e) => {
                eprintln!("no sound: {e}");
                None
            }
        };
        Self { live }
    }

    fn send(&self, msg: Msg) {
        if let Some((_, outbox)) = &self.live {
            // Full only if the device has stopped asking; dropping is right then.
            let _ = outbox.try_send(msg);
        }
    }

    pub fn play(&self, samples: Arc<[f32]>, gain: f32, pan: f32) {
        self.send(Msg::Play(samples, gain, pan));
    }

    pub fn set_loop(&self, slot: usize, gain: f32, pan: f32) {
        self.send(Msg::Loop(slot, gain, pan));
    }

    pub fn set_master(&self, gain: f32) {
        self.send(Msg::Master(gain));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mixer_fills_everything_and_glides() {
        let mut mixer = Mixer::new(vec![vec![0.5; 64].into()]);
        mixer.set_loop(0, 1.0, -1.0);
        let mut out = vec![f32::NAN; 2 * RATE as usize];
        mixer.fill(&mut out);
        assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        // Starts near silence, arrives at the soft-clipped target, all of it on the left.
        assert!(out[0] < 0.01);
        assert!(out.chunks(2).map(|f| f[0]).collect::<Vec<_>>().windows(2).all(|w| w[1] >= w[0]));
        let last = &out[out.len() - 2..];
        assert!((last[0] - 0.5f32.tanh()).abs() < 1e-3 && last[1].abs() < 1e-3);

        // What is no number changes nothing.
        mixer.set_loop(0, f32::NAN, 0.0);
        mixer.set_loop(0, 1.0, f32::INFINITY);
        mixer.set_master(f32::NAN);
        let mut after = vec![f32::NAN; 16];
        mixer.fill(&mut after);
        assert!((after[14] - 0.5f32.tanh()).abs() < 1e-3 && after[15].abs() < 1e-3);

        // A one-shot ends and leaves silence behind it.
        let mut mixer = Mixer::new(vec![]);
        mixer.play(vec![1.0; 3].into(), 1.0, 0.0);
        let mut out = vec![f32::NAN; 16];
        mixer.fill(&mut out);
        assert!(out[..6].iter().all(|s| *s > 0.0) && out[6..].iter().all(|s| *s == 0.0));
    }

    #[test]
    fn a_silent_loop_waits_at_its_beginning() {
        let ramp: Vec<f32> = (0..RATE).map(|i| i as f32 / RATE as f32).collect();
        let mut mixer = Mixer::new(vec![ramp.into()]);
        let mut out = vec![0.0; 2 * RATE as usize / 2];
        for _ in 0..2 {
            mixer.fill(&mut out);
            assert_eq!(mixer.loops[0].0.next, 0);
            mixer.set_loop(0, 1.0, 0.0);
            mixer.fill(&mut out);
            assert_eq!(mixer.loops[0].0.next, out.len() / 2);
            // A second is ample to die away in.
            mixer.set_loop(0, 0.0, 0.0);
            mixer.fill(&mut out);
            mixer.fill(&mut out);
        }
    }
}
