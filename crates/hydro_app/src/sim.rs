//! Simulation state shared by the UI, the renderer and the overlays.

use bevy::prelude::*;
use hydro_core::{
    BodyModel, BodyState, CurvePoint, DragReport, DragSolver, FlowParams, SEGMENT_COUNT, Scenario,
};

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Sim::new(initial_scenario()))
            .init_resource::<ViewOptions>()
            .add_systems(PreUpdate, recompute);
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

#[derive(Resource)]
pub struct Sim {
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
        self.scenario.pose.clamp();
        self.state = hydro_core::solve(&self.model, &self.scenario.pose, &self.scenario.attitude);
        let flow = self.flow();
        self.curve = self.solver.drag_curve(&self.model, &self.state, &flow, &curve_speeds());
        // `drag_curve` leaves the geometry prepared: only the force pass remains.
        self.report = self.solver.forces(&flow, None);
        self.dirty = false;
        self.revision += 1;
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
