//! Simulation state shared by the UI, the renderer and the overlays.

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use hydro_core::{
    BodyModel, BodyState, CurvePoint, CycleOptions, CycleReport, DragReport, DragSolver, FlowParams, Pose,
    SEGMENT_COUNT, Scenario, Stroke, analyze_cycle, motion_at, solve_frame, stroke_presets,
};

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        let mut sim = Sim::new(initial_scenario());
        if let Some(stroke) = initial_stroke() {
            sim.stroke.stroke = stroke;
            sim.stroke.playing = true;
            sim.mode = Mode::Stroke;
        }
        app.insert_resource(sim)
            .init_resource::<ViewOptions>()
            .add_systems(PreUpdate, (advance_playback, recompute, cycle_tasks).chain());
    }
}

/// Default scenario, or `--preset "<name>"` from the command line.
fn initial_scenario() -> Scenario {
    let mut sc = Scenario::default();
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--preset") {
        if let Some(p) = args.get(i + 1).and_then(|n| hydro_core::presets().into_iter().find(|p| &p.name == n)) {
            sc.name = p.name.to_string();
            sc.pose = p.pose;
            sc.attitude = p.attitude;
        }
    }
    sc
}

/// `--stroke "<name>"` from the command line starts in stroke mode.
fn initial_stroke() -> Option<Stroke> {
    let args: Vec<String> = std::env::args().collect();
    let i = args.iter().position(|a| a == "--stroke")?;
    let name = args.get(i + 1)?;
    stroke_presets().into_iter().find(|s| s.name.eq_ignore_ascii_case(name))
}

/// Speeds for the drag-vs-speed curve (m/s).
pub fn curve_speeds() -> Vec<f32> {
    (1..=15).map(|i| i as f32 * 0.2).collect()
}

#[derive(Clone)]
pub struct Reference {
    pub name: String,
    pub drag_n: f32,
    pub speed_mps: f32,
    pub segment_drag: [f32; SEGMENT_COUNT],
    pub curve: Vec<CurvePoint>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// v1: one static pose.
    Pose,
    /// Animated stroke cycle with a timeline.
    Stroke,
}

/// A cycle pinned for comparison.
#[derive(Clone)]
pub struct StrokeReference {
    pub name: String,
    pub cycle: CycleReport,
}

/// Stroke playback, editing and the background cycle analysis.
pub struct StrokeSim {
    pub stroke: Stroke,
    /// Playhead, 0..1.
    pub phase: f32,
    pub playing: bool,
    /// Playback speed: 1, 0.5 or 0.25.
    pub slow_motion: f32,
    pub looping: bool,
    pub options: CycleOptions,
    /// Bumped on every edit of the stroke or its options.
    pub revision: u64,
    pub cycle: Option<CycleReport>,
    /// `(stroke revision, body revision)` the current cycle was computed for.
    cycle_key: (u64, u64),
    task: Option<(Task<CycleReport>, (u64, u64))>,
    pub reference: Option<StrokeReference>,
    /// The playhead's pose as joint angles (for the sliders), cached per frame key.
    pub pose_cache: Option<((u64, u32), Pose, hydro_core::Attitude)>,
}

impl Default for StrokeSim {
    fn default() -> Self {
        Self {
            stroke: stroke_presets().remove(0),
            phase: 0.0,
            playing: false,
            slow_motion: 1.0,
            looping: true,
            options: CycleOptions::default(),
            revision: 1,
            cycle: None,
            cycle_key: (0, 0),
            task: None,
            reference: None,
            pose_cache: None,
        }
    }
}

impl StrokeSim {
    /// Mark the stroke edited: the cycle chart will be recomputed.
    pub fn touch(&mut self) {
        self.revision += 1;
        self.pose_cache = None;
    }

    pub fn is_computing(&self) -> bool {
        self.task.is_some() || self.cycle.is_none()
    }

    /// Swimming speed at the playhead (varies through the cycle in free-speed mode).
    pub fn speed_at_playhead(&self) -> f32 {
        if self.options.free_speed {
            if let Some(p) = self.cycle.as_ref().and_then(|c| c.at(self.phase)) {
                return p.speed_mps;
            }
        }
        self.stroke.speed_mps
    }

    /// Joint angles and attitude at the playhead (exact keyframe values on a keyframe).
    pub fn pose_at_playhead(&mut self) -> (Pose, hydro_core::Attitude) {
        let key = (self.revision, self.phase.to_bits());
        if let Some((k, p, a)) = &self.pose_cache {
            if *k == key {
                return (p.clone(), *a);
            }
        }
        let (p, a) = match self.stroke.keyframe_at(self.phase, 1e-4) {
            Some(i) => (self.stroke.keyframes[i].pose.clone(), self.stroke.keyframes[i].attitude),
            None => self.stroke.pose_at(self.phase),
        };
        self.pose_cache = Some((key, p.clone(), a));
        (p, a)
    }
}

#[derive(Resource)]
pub struct Sim {
    pub mode: Mode,
    pub stroke: StrokeSim,
    pub scenario: Scenario,
    pub model: BodyModel,
    pub state: BodyState,
    pub report: DragReport,
    pub curve: Vec<CurvePoint>,
    pub reference: Option<Reference>,
    solver: DragSolver,
    /// Set by the UI: pose / speed / attitude changed.
    pub dirty: bool,
    /// Set by the UI: body dimensions changed (meshes must be rebuilt).
    pub body_dirty: bool,
    /// Bumped after every recompute; renderers compare against it.
    pub revision: u64,
    /// Bumped whenever the body model (mesh shape) is rebuilt.
    pub body_revision: u64,
}

impl Sim {
    pub fn new(scenario: Scenario) -> Self {
        let model = BodyModel::new(scenario.body);
        let state = hydro_core::solve(&model, &scenario.pose, &scenario.attitude);
        let mut s = Self {
            mode: Mode::Pose,
            stroke: StrokeSim::default(),
            scenario,
            model,
            state,
            report: DragReport::default(),
            curve: Vec::new(),
            reference: None,
            solver: DragSolver::new(),
            dirty: true,
            body_dirty: false,
            revision: 0,
            body_revision: 0,
        };
        s.recompute_now();
        s
    }

    pub fn flow(&self) -> FlowParams {
        FlowParams::with_speed(self.scenario.speed_mps)
    }

    pub fn recompute_now(&mut self) {
        if self.body_dirty {
            self.model = BodyModel::new(self.scenario.body);
            self.body_dirty = false;
            self.body_revision += 1;
        }
        if self.mode == Mode::Stroke {
            self.recompute_stroke_frame();
            return;
        }
        self.scenario.pose.clamp();
        self.state = hydro_core::solve(&self.model, &self.scenario.pose, &self.scenario.attitude);
        let flow = self.flow();
        self.curve = self.solver.drag_curve(&self.model, &self.state, &flow, &curve_speeds());
        // `drag_curve` leaves the geometry prepared: only the force pass remains.
        self.report = self.solver.forces(&flow, None);
        self.dirty = false;
        self.revision += 1;
    }

    /// Solve the animated frame at the playhead.
    fn recompute_stroke_frame(&mut self) {
        let speed = self.stroke.speed_at_playhead();
        let flow = FlowParams::with_speed(speed);
        let motion = motion_at(&self.model, &self.stroke.stroke, self.stroke.phase);
        self.report = solve_frame(&mut self.solver, &self.model, &motion, &flow, &self.stroke.options.dynamics);
        self.state = motion.state;
        self.dirty = false;
        self.revision += 1;
    }

    pub fn pin_stroke_reference(&mut self) {
        if let Some(cycle) = &self.stroke.cycle {
            self.stroke.reference = Some(StrokeReference { name: self.stroke.stroke.name.clone(), cycle: cycle.clone() });
        }
    }

    pub fn pin_reference(&mut self) {
        self.reference = Some(Reference {
            name: self.scenario.name.clone(),
            drag_n: self.report.drag_n,
            speed_mps: self.scenario.speed_mps,
            segment_drag: std::array::from_fn(|i| self.report.segments[i].drag()),
            curve: self.curve.clone(),
        });
    }
}

fn recompute(mut sim: ResMut<Sim>) {
    if sim.dirty || sim.body_dirty {
        sim.recompute_now();
    }
}

/// Move the playhead while playing.
fn advance_playback(mut sim: ResMut<Sim>, time: Res<Time>) {
    if sim.mode != Mode::Stroke || !sim.stroke.playing {
        return;
    }
    let st = &mut sim.stroke;
    let mut phase = st.phase + time.delta_secs() * st.slow_motion / st.stroke.period_s();
    if phase >= 1.0 {
        if st.looping {
            phase = phase.fract();
        } else {
            phase = 0.0;
            st.playing = false;
        }
    }
    st.phase = phase;
    sim.dirty = true;
}

/// Start the cycle analysis in the background whenever the stroke, its options
/// or the body change, and collect the result when it is ready.
fn cycle_tasks(mut sim: ResMut<Sim>) {
    if sim.mode != Mode::Stroke && sim.stroke.task.is_none() {
        return;
    }
    let key = (sim.stroke.revision, sim.body_revision);
    if let Some((task, k)) = &mut sim.stroke.task {
        if let Some(result) = block_on(poll_once(task)) {
            let k = *k;
            sim.stroke.task = None;
            sim.stroke.cycle = Some(result);
            sim.stroke.cycle_key = k;
            // Free speed changes the frame's speed: redraw with the new curve.
            sim.dirty = true;
        } else {
            return;
        }
    }
    if sim.stroke.cycle_key != key || sim.stroke.cycle.is_none() {
        if sim.mode != Mode::Stroke {
            return;
        }
        let model = sim.model.clone();
        let stroke = sim.stroke.stroke.clone();
        let opts = sim.stroke.options;
        let flow = FlowParams::with_speed(stroke.speed_mps);
        let task = AsyncComputeTaskPool::get().spawn(async move { analyze_cycle(&model, &stroke, &flow, &opts) });
        sim.stroke.task = Some((task, key));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorMode {
    /// Local drag per unit area on the surface.
    Surface,
    /// Each segment coloured by its share of the total drag.
    Segment,
    Plain,
}

#[derive(Resource)]
pub struct ViewOptions {
    pub color_mode: ColorMode,
    /// Local drag coefficient mapped to the top of the colour scale.
    pub heat_max: f32,
    pub show_forces: bool,
    /// Arrow length per Newton (m/N).
    pub force_scale: f32,
    pub show_flow: bool,
    pub show_water: bool,
    pub show_joints: bool,
    pub show_ruler: bool,
    /// Segment highlighted from the UI (hover / selection).
    pub highlight: Option<usize>,
    pub selected: Option<usize>,
}

impl Default for ViewOptions {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::Surface,
            heat_max: 0.35,
            show_forces: true,
            force_scale: 0.012,
            show_flow: true,
            show_water: true,
            show_joints: true,
            show_ruler: true,
            highlight: None,
            selected: None,
        }
    }
}
