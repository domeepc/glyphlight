//! One frame's tracing, done on a thread of its own while the main one waits for the screen and
//! readies the next frame. All that is traced goes over to the thread and comes back with the
//! results, so that only one of the two ever holds it.
use super::fog;
use super::glow;
use super::mesh::Instance;
use super::profile::{COUNT, Stage};
use super::rays::{Bvh, Tri};
use super::renderer::{Heights, Lamp, Weather};
use super::shade::Puff;
use super::trace::{self, Light};
use super::weather::Drops;
use glam::{IVec2, UVec2, Vec2, Vec3};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::Instant;

/// Figures further from the camera's target than this throw no moon shadows: they are off screen.
const SHADOW_REACH: f32 = 16.0;
/// A lantern or camera that moved further than this in a frame has jumped.
const JUMP: f32 = 1.0;
/// How long after a frame, in seconds, the next ones do without the light traced for it before they wait. Just under a
/// sixtieth, so that at 60 frames a second and below each has its own, and a run of evenly timed ones comes out the same
/// every time.
pub const LATE: f32 = 0.016;

/// What a frame's light is traced for. The shaders must be told this lamp and centre, not later ones.
#[derive(Clone, Copy, Default)]
pub struct Frame {
    /// Lantern position and radius. Radius 0 is out.
    pub lamp: (Vec3, f32),
    pub colour: Vec3,
    /// What the camera looks at: the probes stand round it.
    pub centre: Vec2,
    pub time: f32,
    /// `Scene::cut`.
    pub cut: u32,
    /// `Camera::turn`: the mist is summed along the view.
    pub turn: f32,
    /// Where the great light is wished, as held. `Light::toward` is where the map has it.
    pub toward: Vec3,
    pub weather: Weather,
    /// Half the window in world units, across the screen and up it.
    pub view: Vec2,
    /// `Look::shadows`, and the height of what the camera looks at.
    pub shadows: bool,
    pub height: f32,
    /// The player's height with `Look::heights`, else 0: what mist is measured from.
    pub ground: f32,
    /// `Look::glow_light`.
    pub glow: f32,
    /// `Look::glow_shadows`.
    pub glow_shadows: bool,
    /// `Look::deep`: the colour of what comes straight from the great light, to be bounced.
    pub sun: Option<Vec3>,
}

impl Frame {
    /// Whether light traced for this frame still does for `next`, one frame late.
    pub fn fits(&self, next: &Frame) -> bool {
        next.cut == self.cut
            && next.time >= self.time
            && next.lamp.0.distance(self.lamp.0) < JUMP
            && next.centre.distance(self.centre) < JUMP
            && (next.turn - self.turn).abs() < 0.5
    }
}

type Rect = (UVec2, UVec2);

#[derive(Default)]
pub struct Work {
    pub light: Light,
    pub mist: fog::Fog,
    /// The frame last traced, or about to be. `None` until a wood has been.
    pub frame: Option<Frame>,
    pub figures: Vec<Tri>,
    /// Figures to be bent here, with whether they throw shadows: they join `figures`, and what of them glows
    /// `Light::movers`.
    pub posed: Vec<(Instance, bool)>,
    pub smoke: Vec<Puff>,
    pub lamps: Vec<Lamp>,
    /// Parts of the moon's map to upload, in this order.
    pub patches: Vec<(Rect, Vec<u8>)>,
    /// Where on the moon's map figures were last drawn, in world texels.
    shaded: Option<(IVec2, UVec2)>,
    /// The moon's map is a new one and wants uploading whole, before the patches.
    pub redrawn: bool,
    /// Set by `forget`: the next map must not lag behind.
    at_once: bool,
    /// The figures' tree of the last trace, and of its mist what `fog::begin` gave; `None` with the lantern out.
    pub stood: Option<Bvh>,
    /// `stood` as the GPU reads it, see `Bvh::texels`, packed here to spare the main thread. Kept, as memory this large
    /// takes long to come by.
    pub packed: Vec<[f32; 4]>,
    pub misted: Option<(IVec2, Vec2, f32)>,
    /// Rectangles of the moon's map the GPU redraws in place of `patches`: where figures stood, from the world alone,
    /// and where they stand now. Set on the CPU too, where `patches` covers them.
    pub rects: [Option<(IVec2, UVec2)>; 2],
    /// A trace the GPU has yet to draw the light of.
    pub unlit: bool,
    pub drops: Drops,
    /// Milliseconds the last trace spent on each stage, until taken.
    pub times: Option<[f32; COUNT]>,
}

impl Work {
    /// Forgets the last wood.
    pub fn load(&mut self, light: Light) {
        (self.light, self.frame, self.shaded, self.redrawn) = (light, None, None, false);
        self.patches.clear();
        self.rects = [None; 2];
        self.drops.clear();
    }

    /// Makes the map a window, and drops what was traced of the old one.
    pub fn stream(&mut self) {
        self.light.stream();
        (self.frame, self.shaded, self.redrawn) = (None, None, false);
        self.patches.clear();
        self.rects = [None; 2];
    }

    /// Takes `Look::heights`, and drops what was traced without them.
    pub fn set_range(&mut self, range: Option<Heights>) {
        self.light.set_range(range);
        (self.frame, self.shaded, self.redrawn) = (None, None, false);
        self.patches.clear();
        self.rects = [None; 2];
        self.mist.forget();
    }

    /// Lets go of the light so far, or after a cut the last picture's would fade out over the new one.
    pub fn forget(&mut self) {
        self.light.forget();
        self.mist.forget();
        self.drops.clear();
        self.at_once = true;
    }

    /// Traces `frame`: all round the lantern, the mist, the probes and the figures' shadows from the moon.
    pub fn run(&mut self) {
        let Some(frame @ Frame { lamp: (from, radius), colour, centre, time, turn, toward, .. }) = self.frame else {
            return;
        };
        let (mut times, mut at) = ([0.0; COUNT], Instant::now());
        let mut lap = |stage: Stage| {
            times[stage as usize] += at.elapsed().as_secs_f32() * 1000.0;
            at = Instant::now();
        };
        self.light.glow_light = frame.glow;
        self.light.ground = frame.ground;
        self.light.aim_height(frame.height);
        // Before the figures, whose shadows lie on whichever map this leaves.
        let at_once = std::mem::take(&mut self.at_once);
        self.redrawn |= self.light.fit_span();
        let mut touched = self.light.follow(centre);
        self.redrawn |= self.light.turn_to(toward, at_once);
        touched.extend(self.light.trace_tiles(centre, at_once));
        self.patches.clear();
        // Past this many tiles one upload of the whole map is the cheaper; the GPU would have to redraw all of it.
        if touched.len() > if self.light.gpu { 256 } else { 64 } {
            self.redrawn = true;
        } else {
            self.patches.extend(touched.into_iter().flat_map(|slot| self.light.tile(slot)));
        }
        lap(Stage::World);
        self.drops.fall(&self.light, &frame);
        lap(Stage::Weather);
        let mut glowing = Vec::new();
        for [solid, glows] in trace::bend(&std::mem::take(&mut self.posed)) {
            self.figures.extend(solid);
            glowing.extend(glows);
        }
        if frame.glow > 0.0 {
            self.light.movers.extend(glow::emitters(&glowing));
        }
        let mut figures = Bvh::new(std::mem::take(&mut self.figures));
        if !self.light.gpu {
            figures = figures.ready();
        }
        lap(Stage::Figures);
        self.light.lamps.fine = frame.shadows;
        self.misted = None;
        if radius > 0.0 {
            if self.light.gpu {
                self.misted = Some(fog::begin(from.truncate(), &mut self.mist, time, turn));
            } else {
                self.light.trace_lantern(from, radius, &figures);
                lap(Stage::Lantern);
                fog::fill(&self.light, (from, radius), &mut self.mist, time, turn);
            }
            lap(Stage::Mist);
        }
        self.light.trace_lamps(&self.lamps, &figures, centre.extend(frame.height), time);
        lap(Stage::Lamps);
        let shading = shading(&frame, &figures);
        self.light.trace_blocks((centre, frame.height), (from, radius, colour), time, frame.sun, shading);
        lap(Stage::Probes);
        // Put back the wood where figures stood, then shade where they stand now, unless they have a map of their own.
        let now = self.light.shadowed(&figures, centre, SHADOW_REACH).filter(|_| !frame.shadows);
        if frame.shadows {
            self.light.trace_shade(&figures, &self.smoke, centre.extend(frame.height), (from, radius), at_once);
            lap(Stage::Shade);
        }
        self.rects = [self.shaded, now];
        if !self.light.gpu {
            for (rect, figures) in [(self.shaded, None), (now, Some(&figures))] {
                let Some(rect) = rect else { continue };
                self.patches.extend(self.light.patches(rect, figures));
            }
        }
        self.shaded = now;
        if self.light.gpu {
            self.packed.resize(figures.texel_count(), [0.0; 4]);
            figures.pack(&mut self.packed);
        }
        self.figures = self.stood.replace(figures).map_or_else(Vec::new, Bvh::emptied);
        self.unlit = true;
        lap(Stage::Figures);
        self.times = Some(times);
    }
}

/// The figures that shade the light of what glows, all but their own that does.
fn shading<'a>(frame: &Frame, figures: &'a Bvh) -> Option<&'a Bvh> {
    frame.glow_shadows.then_some(figures).filter(|t| !t.is_empty())
}

impl Work {
    /// `shading` of the last trace, for the GPU.
    pub(super) fn glow_figures(&self) -> Option<&Bvh> {
        shading(self.frame.as_ref()?, self.stood.as_ref()?)
    }
}

/// The thread, started once: starting threads every frame stalls the NVIDIA driver on Windows.
pub struct Tracer {
    /// `None` while the thread has it.
    work: Option<Work>,
    to: Sender<Work>,
    back: Receiver<Work>,
}

impl Tracer {
    pub fn new() -> Self {
        let (to, jobs) = channel::<Work>();
        let (done, back) = channel();
        // A panic in `run` drops `done`, so that whoever waits panics too instead of hanging.
        std::thread::spawn(move || {
            for mut work in jobs {
                work.run();
                if done.send(work).is_err() {
                    break;
                }
            }
        });
        Self { work: Some(Work::default()), to, back }
    }

    /// The work, waited for if the thread still has it.
    pub fn work(&mut self) -> &mut Work {
        self.work.get_or_insert_with(|| self.back.recv().expect("the tracing thread panicked"))
    }

    /// Whether the work is here, or can be had without waiting.
    pub fn done(&mut self) -> bool {
        if self.work.is_none() {
            match self.back.try_recv() {
                Ok(work) => self.work = Some(work),
                Err(TryRecvError::Empty) => return false,
                // `work` panics.
                Err(TryRecvError::Disconnected) => {}
            }
        }
        true
    }

    /// Runs the work on the thread.
    pub fn start(&mut self) {
        self.work();
        if let Some(work) = self.work.take() {
            self.to.send(work).expect("the tracing thread panicked");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Batch, Material};
    use crate::trace::solids;
    use glam::{vec2, vec3};

    #[test]
    fn the_thread_traces_what_tracing_here_does() {
        let mut wood = Batch::default();
        wood.sheet(Vec2::ZERO, 8.0, 4, Material::Ground, |_| (0.0, Vec3::ONE));
        wood.block(vec3(5.0, 4.0, 1.0), Vec3::splat(0.5), 0.0, Vec3::ONE, Material::Wood);
        let wood = [(Vec2::ZERO, wood)];
        let (mut here, mut there) = (Work::default(), Tracer::new());
        here.load(Light::new(&wood));
        there.work().load(Light::new(&wood));
        // A figure walking, so that the second frame has a patch to put back.
        for (i, x) in [2.0, 3.0].into_iter().enumerate() {
            let mut figure = Batch::default();
            figure.block(vec3(x, 3.0, 1.0), Vec3::splat(0.3), 0.0, Vec3::ONE, Material::Wood);
            let frame = Frame {
                lamp: (vec3(4.0, 4.0, 1.0), 8.0),
                colour: Vec3::ONE,
                centre: vec2(4.0, 4.0),
                time: i as f32,
                toward: crate::trace::MOON,
                ..Default::default()
            };
            (here.frame, here.figures) = (Some(frame), solids(&figure));
            here.run();
            let work = there.work();
            (work.frame, work.figures) = (Some(frame), solids(&figure));
            there.start();
            let back = there.work();
            assert_eq!(back.patches.len(), i + 1);
            assert!(back.patches == here.patches);
            assert!(back.light.lantern == here.light.lantern);
            assert!(back.light.probe_texels() == here.light.probe_texels());
            assert!(back.mist.texels == here.mist.texels);
        }
        let old = here.frame.unwrap();
        assert!(old.fits(&Frame { time: old.time + 0.1, centre: old.centre + 0.5, ..old }));
        assert!(!old.fits(&Frame { lamp: (old.lamp.0 + 2.0, old.lamp.1), ..old }));
        assert!(!old.fits(&Frame { centre: old.centre + 2.0, ..old }));
        assert!(!old.fits(&Frame { time: old.time - 0.1, ..old }));
        assert!(!old.fits(&Frame { cut: 1, ..old }));
    }

    #[test]
    fn a_chunk_taken_away_takes_the_light_it_gave() {
        let mut b = Batch::default();
        b.block(vec3(4.0, 4.0, 0.5), Vec3::splat(0.25), 0.0, Vec3::X, Material::Glow);
        let mut work = Work::default();
        work.load(Light::new(&[(Vec2::ZERO, b)]));
        let lit = |work: &mut Work, time: f32, glow: f32| {
            let centre = vec2(4.0, 4.0);
            work.frame = Some(Frame { centre, time, glow, toward: crate::trace::MOON, ..Default::default() });
            work.run();
            work.light.probe_texels().chunks(4).map(|t| t[0] as u32).sum::<u32>()
        };
        assert_eq!(lit(&mut work, 0.0, 0.0), 0);
        let first = lit(&mut work, 0.1, 1.0);
        assert!(first > 0);
        work.light.put(0, None);
        // It eases out.
        let after = (0..80).map(|i| lit(&mut work, 0.2 + i as f32 / 60.0, 1.0)).collect::<Vec<_>>();
        assert!(after[1] > 0 && after[1] < first && after[79] == 0, "{first} {after:?}");
    }

    #[test]
    fn work_can_be_asked_for_without_waiting() {
        let mut tracer = Tracer::new();
        assert!(tracer.done(), "at home before it is sent");
        tracer.start();
        while !tracer.done() {
            std::thread::yield_now();
        }
        assert!(tracer.work.is_some());
    }

    #[test]
    fn after_a_cut_nothing_is_left_of_the_old_light() {
        let mut wood = Batch::default();
        wood.block(vec3(5.0, 4.0, 1.0), Vec3::splat(0.5), 0.0, Vec3::ONE, Material::Wood);
        let wood = [(Vec2::ZERO, wood)];
        let frame = |x: f32, time| Frame {
            lamp: (vec3(x, 4.0, 1.0), 8.0),
            colour: Vec3::ONE,
            centre: vec2(4.0, 4.0),
            time,
            toward: crate::trace::MOON,
            ..Default::default()
        };
        let lit = |frames: &[Frame], forget: bool| {
            let mut work = Work::default();
            work.load(Light::new(&wood));
            for (i, &frame) in frames.iter().enumerate() {
                if i > 0 && forget {
                    work.forget();
                }
                work.frame = Some(frame);
                work.run();
            }
            (work.light.probe_texels().to_vec(), work.mist.texels)
        };
        // The lamp a little way on, as in a cut to the same place, a sixtieth of a second later.
        let (before, after) = (frame(3.0, 1.0), frame(2.5, 1.0 + 1.0 / 60.0));
        let alone = lit(&[after], false);
        let (kept, cut) = (lit(&[before, after], false), lit(&[before, after], true));
        assert!(kept.0 != alone.0 && kept.1 != alone.1, "light eases while nothing is cut");
        assert!(cut.0 == alone.0, "bounced light");
        assert!(cut.1 == alone.1, "mist");
    }
}
