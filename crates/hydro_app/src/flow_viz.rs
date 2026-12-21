//! Gizmo overlays: force arrows, joints, flow streaks and the depth ruler.

use bevy::prelude::*;
use hydro_core::{SEGMENTS, SEGMENT_COUNT};

use crate::sim::{Sim, ViewOptions};

pub struct FlowVizPlugin;

impl Plugin for FlowVizPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, configure_gizmos)
            .add_systems(Update, (draw_forces, draw_joints, draw_flow, draw_ruler));
    }
}

fn configure_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    // Draw overlays on top of the body so arrows inside it stay visible.
    config.depth_bias = -1.0;
    config.line.width = 2.5;
}

/// World position where a segment's force arrow starts (its volume centre).
pub fn segment_anchor(sim: &Sim, i: usize) -> Vec3 {
    sim.state.to_world(i, sim.model.centroids[i])
}

fn draw_forces(sim: Res<Sim>, view: Res<ViewOptions>, mut gizmos: Gizmos) {
    if !view.show_forces {
        return;
    }
    // Mid-stroke the net drag can be near zero while limbs carry big forces:
    // judge "matters" against all the drag, and draw stroke forces shorter.
    let total = sim.report.drag_n.abs().max(sim.report.resistive_n).max(1.0);
    let scale = if sim.mode == crate::sim::Mode::Stroke { view.force_scale * 0.4 } else { view.force_scale };
    for i in 0..SEGMENT_COUNT {
        let f = sim.report.segments[i].total();
        let len = f.length() * scale;
        let hl = view.highlight == Some(i) || view.selected == Some(i);
        // Only the forces that matter (≥ 6 % of the total), unless highlighted.
        if len < 0.01 || (f.length() < 0.06 * total && !hl) {
            continue;
        }
        let start = segment_anchor(&sim, i);
        let color = if hl { Color::srgb(1.0, 1.0, 0.3) } else { Color::srgb(1.0, 0.45, 0.15) };
        gizmos.arrow(start, start + f * scale, color).with_tip_length(len.clamp(0.02, 0.07));
    }
}

fn draw_joints(sim: Res<Sim>, view: Res<ViewOptions>, mut gizmos: Gizmos) {
    if !view.show_joints {
        return;
    }
    for (i, d) in SEGMENTS.iter().enumerate() {
        if d.dofs.is_empty() {
            continue;
        }
        let p = sim.state.joint(i);
        let selected = view.selected == Some(i) || view.highlight == Some(i);
        let (r, c) = if selected {
            (0.03, Color::srgb(1.0, 1.0, 0.3))
        } else {
            (0.012, Color::srgba(1.0, 1.0, 1.0, 0.35))
        };
        gizmos.sphere(Isometry3d::from_translation(p), r, c);
    }
}

/// Streaks drifting past the swimmer at a speed proportional to the swim speed.
fn draw_flow(sim: Res<Sim>, view: Res<ViewOptions>, time: Res<Time>, mut gizmos: Gizmos) {
    // The solved speed: the stroke's (possibly varying) speed in stroke mode.
    let speed = sim.report.speed_mps;
    if !view.show_flow || speed <= 0.01 {
        return;
    }
    let (x0, x1) = (-3.5f32, 3.5f32);
    let span = x1 - x0;
    let shift = time.elapsed_secs() * speed * 0.6;
    let len = 0.06 + 0.06 * speed;
    let color = Color::srgba(0.75, 0.92, 1.0, 0.22);
    for iy in 0..7 {
        for iz in 0..9 {
            let y = -0.05 - iy as f32 * 0.22;
            let z = -1.0 + iz as f32 * 0.25;
            // Deterministic per-streak phase so they do not move in lockstep.
            let phase = ((iy * 7 + iz * 13) as f32 * 0.6180339).fract() * span;
            let x = x1 - (shift + phase).rem_euclid(span);
            gizmos.line(Vec3::new(x, y, z), Vec3::new(x - len, y, z), color);
        }
    }
}

fn draw_ruler(sim: Res<Sim>, view: Res<ViewOptions>, mut gizmos: Gizmos) {
    if !view.show_ruler {
        return;
    }
    let x = sim.state.center.x - 1.9;
    let z = 0.0;
    let c = Color::srgba(1.0, 1.0, 1.0, 0.5);
    gizmos.line(Vec3::new(x, 0.0, z), Vec3::new(x, -1.5, z), c);
    for i in 0..=15 {
        let y = -(i as f32) * 0.1;
        let w = if i % 5 == 0 { 0.08 } else { 0.04 };
        gizmos.line(Vec3::new(x, y, z), Vec3::new(x + w, y, z), c);
    }
    // Surface line across the scene.
    gizmos.line(Vec3::new(-7.0, 0.0, 0.0), Vec3::new(7.0, 0.0, 0.0), Color::srgba(0.8, 0.95, 1.0, 0.35));
    // Depth of the body centre.
    let cy = sim.state.center.y;
    gizmos.line(
        Vec3::new(x, cy, z),
        Vec3::new(x + 0.15, cy, z),
        Color::srgb(1.0, 0.85, 0.2),
    );
}
