//! Where a frame's time goes, stage by stage, on the main thread, the tracing thread and the GPU, and what each
//! switch of `Look` costs, found by switching it off and on again.
use crate::renderer::{Look, Weather};
#[cfg(not(target_os = "macos"))]
use miniquad::gl::*;
use std::ffi::CStr;
use std::time::Instant;

/// `Main` and `Gpu` stages are timed per frame, `Trace` stages per trace: above 60 frames a second some frames have
/// none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Main,
    Trace,
    Gpu,
}

/// A new stage is one variant, its row in `STAGES` and, on the GPU, one `gpu` call where its passes begin.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// From one frame to the next.
    Frame,
    /// The game's own function.
    Game,
    /// For the tracing thread to finish.
    Wait,
    Upload,
    /// The rest of the renderer's work.
    Draw,
    World,
    Weather,
    Figures,
    Lantern,
    Mist,
    Lamps,
    Probes,
    Shade,
    Grids,
    Scene,
    Glyphs,
    Bloom,
    Window,
    /// The light drawn by the graphics card, see `gpu`: the lantern's and lamps' maps, the mist, the probes.
    LightMaps,
    LightMist,
    LightProbes,
    /// The great light's map, and the figures' shadows from it.
    LightSky,
    LightShade,
    /// What glows lighting the probes.
    LightGlow,
}

/// In the order of `Stage`.
pub const STAGES: &[(Stage, &CStr, Part)] = &[
    (Stage::Frame, c"frame", Part::Main),
    (Stage::Game, c"game", Part::Main),
    (Stage::Wait, c"wait", Part::Main),
    (Stage::Upload, c"upload", Part::Main),
    (Stage::Draw, c"draw", Part::Main),
    (Stage::World, c"world", Part::Trace),
    (Stage::Weather, c"weather", Part::Trace),
    (Stage::Figures, c"figures", Part::Trace),
    (Stage::Lantern, c"lantern", Part::Trace),
    (Stage::Mist, c"mist", Part::Trace),
    (Stage::Lamps, c"lamps", Part::Trace),
    (Stage::Probes, c"probes", Part::Trace),
    (Stage::Shade, c"shade", Part::Trace),
    (Stage::Grids, c"grids", Part::Gpu),
    (Stage::Scene, c"scene", Part::Gpu),
    (Stage::Glyphs, c"glyphs", Part::Gpu),
    (Stage::Bloom, c"bloom", Part::Gpu),
    (Stage::Window, c"window", Part::Gpu),
    (Stage::LightMaps, c"light maps", Part::Gpu),
    (Stage::LightMist, c"light mist", Part::Gpu),
    (Stage::LightProbes, c"light probes", Part::Gpu),
    (Stage::LightSky, c"light sky", Part::Gpu),
    (Stage::LightShade, c"light shade", Part::Gpu),
    (Stage::LightGlow, c"light glow", Part::Gpu),
];
pub(crate) const COUNT: usize = STAGES.len();

struct Switch {
    name: &'static CStr,
    is_on: fn(&Look) -> bool,
    off: fn(&mut Look),
}

const SWITCHES: &[Switch] = &[
    Switch { name: c"antialias", is_on: |l| l.antialias, off: |l| l.antialias = false },
    Switch { name: c"bloom", is_on: |l| l.bloom > 0.0, off: |l| l.bloom = 0.0 },
    Switch { name: c"fog", is_on: |l| l.fog > 0.0, off: |l| l.fog = 0.0 },
    Switch { name: c"boughs", is_on: |l| l.boughs, off: |l| l.boughs = false },
    Switch { name: c"shadows", is_on: |l| l.shadows, off: |l| l.shadows = false },
    Switch { name: c"deep", is_on: |l| l.deep, off: |l| l.deep = false },
    Switch { name: c"shafts", is_on: |l| l.shafts > 0.0, off: |l| l.shafts = 0.0 },
    Switch { name: c"glow light", is_on: |l| l.glow_light > 0.0, off: |l| l.glow_light = 0.0 },
    Switch { name: c"glow shadows", is_on: |l| l.glow_shadows, off: |l| l.glow_shadows = false },
    Switch { name: c"plants", is_on: |l| l.plants, off: |l| l.plants = false },
    Switch { name: c"weather", is_on: |l| l.weather != Weather::default(), off: |l| l.weather = Weather::default() },
    Switch { name: c"clouds", is_on: |l| l.sky.clouds > 0.0, off: |l| l.sky.clouds = 0.0 },
];

/// Frames of each phase of a comparison: first to settle, then measured.
const SETTLE: u32 = 30;
const MEASURE: u32 = 60;

/// What one switch costs, in milliseconds. Below 0 is noise, or a switch that saves time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cost {
    pub name: &'static CStr,
    /// `Upload` and `Draw`.
    pub main: f32,
    pub trace: f32,
    pub gpu: f32,
}

#[derive(Default)]
struct Compare {
    /// The switches that were on at the first frame.
    tested: Option<Vec<&'static Switch>>,
    frame: u32,
    /// Per finished phase: main, trace, GPU. On, first off, on, second off, ... on.
    phases: Vec<[f32; 3]>,
}

/// Frames the GPU may be behind before a time is dropped.
#[cfg(not(target_os = "macos"))]
const RING: usize = 4;

#[cfg(not(target_os = "macos"))]
#[derive(Default)]
struct Queries {
    ids: [[GLuint; COUNT]; RING],
    issued: [[bool; COUNT]; RING],
    slot: usize,
    running: bool,
}

#[derive(Default)]
pub struct Profile {
    /// Shows the table over the picture and times the GPU. The clocks of the CPU always run.
    pub on: bool,
    ms: [Option<f32>; COUNT],
    sum: [f32; COUNT],
    n: [u32; COUNT],
    /// The main thread's laps of the frame being drawn.
    pending: [f32; COUNT],
    run: Option<Compare>,
    costs: Vec<Cost>,
    #[cfg(not(target_os = "macos"))]
    queries: Queries,
}

impl Profile {
    /// Smoothed milliseconds. `None` if never measured, as GPU stages are until `on`, and always on macOS.
    pub fn get(&self, stage: Stage) -> Option<f32> {
        self.ms[stage as usize]
    }

    /// Measures what each switch now on costs: each is off for a while in turn, 90 frames a phase. The switches
    /// the game holds are not changed. Starts anew if one is running.
    pub fn compare(&mut self) {
        self.run = Some(Compare::default());
        self.costs.clear();
    }

    pub fn comparing(&self) -> bool {
        self.run.is_some()
    }

    /// The last comparison's finding, empty until one is done.
    pub fn costs(&self) -> &[Cost] {
        &self.costs
    }

    /// The table as `on` shows it.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let parts =
            [(Part::Main, "main thread, ms"), (Part::Trace, "tracing, ms a trace"), (Part::Gpu, "graphics card, ms")];
        for (part, title) in parts {
            lines.push(title.to_string());
            for &(stage, name, _) in STAGES.iter().filter(|row| row.2 == part) {
                let ms = self.get(stage).map_or("-".into(), |ms| format!("{ms:.2}"));
                lines.push(format!("  {:<12}{ms:>7}", name.to_string_lossy()));
            }
        }
        if self.comparing() {
            lines.push("comparing...".into());
        } else if !self.costs.is_empty() {
            lines.push(format!("{:<10}{:>7}{:>7}{:>7}", "cost, ms", "main", "trace", "gpu"));
            for c in &self.costs {
                let name = c.name.to_string_lossy();
                lines.push(format!("{name:<10}{:>7.2}{:>7.2}{:>7.2}", c.main, c.trace, c.gpu));
            }
        }
        lines
    }

    pub(crate) fn record(&mut self, stage: Stage, ms: f32) {
        let i = stage as usize;
        self.ms[i] = Some(self.ms[i].map_or(ms, |old| old + (ms - old) * 0.1));
        self.sum[i] += ms;
        self.n[i] += 1;
    }

    /// Adds the time since `since` to a main thread stage of the frame being drawn.
    pub(crate) fn lap(&mut self, stage: Stage, since: Instant) {
        self.pending[stage as usize] += since.elapsed().as_secs_f32() * 1000.0;
    }

    /// Records the main thread's stages of a frame whose drawing began at `began`.
    pub(crate) fn drawn(&mut self, began: Instant) {
        let [wait, upload] = [Stage::Wait, Stage::Upload].map(|s| std::mem::take(&mut self.pending[s as usize]));
        self.record(Stage::Wait, wait);
        self.record(Stage::Upload, upload);
        self.record(Stage::Draw, (began.elapsed().as_secs_f32() * 1000.0 - wait - upload).max(0.0));
    }

    /// Moves a comparison on by a frame, switching off in `look` what this phase does without.
    pub(crate) fn step(&mut self, look: &mut Look) {
        let Some(run) = &mut self.run else { return };
        let tested = run.tested.get_or_insert_with(|| SWITCHES.iter().filter(|s| (s.is_on)(look)).collect());
        if run.frame == SETTLE + MEASURE {
            let mut total = [0.0; 3];
            for &(stage, _, part) in STAGES {
                // The game's time and the wait for the tracer are not the renderer's work.
                let i = stage as usize;
                if !matches!(stage, Stage::Frame | Stage::Game | Stage::Wait) && self.n[i] > 0 {
                    total[part as usize] += self.sum[i] / self.n[i] as f32;
                }
            }
            run.phases.push(total);
            run.frame = 0;
            if run.phases.len() == 2 * tested.len() + 1 {
                self.costs = tested
                    .iter()
                    .zip(run.phases.windows(3).step_by(2))
                    .map(|(switch, p)| {
                        let [main, trace, gpu] = std::array::from_fn(|i| (p[0][i] + p[2][i]) * 0.5 - p[1][i]);
                        Cost { name: switch.name, main, trace, gpu }
                    })
                    .collect();
                self.run = None;
                return;
            }
        }
        if run.frame == SETTLE {
            (self.sum, self.n) = ([0.0; COUNT], [0; COUNT]);
        }
        if run.phases.len() % 2 == 1 {
            (tested[run.phases.len() / 2].off)(look);
        }
        run.frame += 1;
    }

    /// Ends the GPU's running stage and begins `stage`, at most once a frame each: these timers cannot nest.
    pub(crate) fn gpu(&mut self, stage: Stage) {
        #[cfg(target_os = "macos")]
        let _ = stage;
        #[cfg(not(target_os = "macos"))]
        {
            if !self.on && !self.comparing() {
                return;
            }
            if self.queries.running {
                unsafe { glEndQuery(GL_TIME_ELAPSED) };
            } else {
                self.next_frame();
            }
            let q = &mut self.queries;
            unsafe { glBeginQuery(GL_TIME_ELAPSED, q.ids[q.slot][stage as usize]) };
            q.issued[q.slot][stage as usize] = true;
            q.running = true;
        }
    }

    pub(crate) fn gpu_end(&mut self) {
        #[cfg(not(target_os = "macos"))]
        if std::mem::take(&mut self.queries.running) {
            unsafe { glEndQuery(GL_TIME_ELAPSED) };
        }
    }

    /// Takes the next slot of the ring, reading what it holds from `RING` frames ago if the GPU is through with it.
    #[cfg(not(target_os = "macos"))]
    fn next_frame(&mut self) {
        let q = &mut self.queries;
        if q.ids[0][0] == 0 {
            unsafe { glGenQueries((RING * COUNT) as GLsizei, q.ids.as_mut_ptr().cast()) };
        }
        q.slot = (q.slot + 1) % RING;
        let (ids, issued) = (q.ids[q.slot], std::mem::take(&mut q.issued[q.slot]));
        for &(stage, ..) in STAGES.iter().filter(|row| issued[row.0 as usize]) {
            let (mut ready, mut ns) = (0, 0);
            unsafe {
                glGetQueryObjectiv(ids[stage as usize], GL_QUERY_RESULT_AVAILABLE, &mut ready);
                if ready != 0 {
                    glGetQueryObjectui64v(ids[stage as usize], GL_QUERY_RESULT, &mut ns);
                }
            }
            if ready != 0 {
                self.record(stage, ns as f32 * 1e-6);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_has_its_row() {
        assert_eq!(STAGES.len(), Stage::LightGlow as usize + 1);
        assert!(STAGES.iter().enumerate().all(|(i, row)| row.0 as usize == i));
    }

    #[test]
    fn a_comparison_finds_each_cost_under_a_steady_drift() {
        let held = Look { fog: 1.0, bloom: 1.0, boughs: false, glow_light: 0.0, ..Default::default() };
        let mut profile = Profile::default();
        profile.compare();
        for frame in 0.. {
            let mut look = held;
            profile.step(&mut look);
            if !profile.comparing() {
                assert!(look.fog == held.fog && look.bloom == held.bloom, "nothing is switched off once it is done");
                break;
            }
            // The machine slows down evenly all the while.
            let cost = 10.0 + frame as f32 * 0.01 + 2.0 * (look.fog > 0.0) as u8 as f32 + look.bloom;
            profile.record(Stage::Draw, cost);
            profile.record(Stage::Game, frame as f32);
        }
        let found: Vec<_> = profile.costs().iter().map(|c| (c.name, c.main)).collect();
        assert_eq!(found.len(), 2);
        for ((name, cost), (wanted, ms)) in found.into_iter().zip([(c"bloom", 1.0), (c"fog", 2.0)]) {
            assert_eq!(name, wanted);
            assert!((cost - ms).abs() < 0.01, "{name:?} {cost}");
        }
    }
}
