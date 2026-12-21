//! Segment meshes, posed from the kinematics and coloured by the drag heatmap.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use hydro_core::body::{SAMPLES_PER_SEGMENT, SurfaceTemplate};
use hydro_core::SEGMENT_COUNT;

use crate::sim::{ColorMode, Sim, ViewOptions};

pub struct BodyRenderPlugin;

impl Plugin for BodyRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_body)
            .add_systems(Update, (rebuild_meshes, update_body).chain());
    }
}

#[derive(Component)]
pub struct SegmentMesh(pub usize);

#[derive(Resource)]
struct BodyMeshes {
    meshes: Vec<Handle<Mesh>>,
    body_revision: u64,
}

fn build_mesh(t: &SurfaceTemplate) -> Mesh {
    let positions: Vec<[f32; 3]> = t.positions.iter().map(|p| p.to_array()).collect();
    let normals: Vec<[f32; 3]> = t.normals.iter().map(|n| n.to_array()).collect();
    let colors = vec![[1.0f32; 4]; positions.len()];
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(t.indices.clone()));
    mesh
}

fn spawn_body(
    mut commands: Commands,
    sim: Res<Sim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.55,
        reflectance: 0.3,
        ..default()
    });
    let mut handles = Vec::with_capacity(SEGMENT_COUNT);
    for (i, t) in sim.model.surfaces.iter().enumerate() {
        let h = meshes.add(build_mesh(t));
        handles.push(h.clone());
        commands.spawn((
            SegmentMesh(i),
            Mesh3d(h),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(sim.state.seg_pos[i]).with_rotation(sim.state.seg_rot[i]),
        ));
    }
    commands.insert_resource(BodyMeshes { meshes: handles, body_revision: sim.body_revision });
}

fn rebuild_meshes(sim: Res<Sim>, mut body: ResMut<BodyMeshes>, mut meshes: ResMut<Assets<Mesh>>) {
    if body.body_revision == sim.body_revision {
        return;
    }
    for (i, h) in body.meshes.iter().enumerate() {
        if let Some(mut m) = meshes.get_mut(h) {
            *m = build_mesh(&sim.model.surfaces[i]);
        }
    }
    body.body_revision = sim.body_revision;
}

/// Blue → cyan → green → yellow → orange → red, input in [0, 1], output linear RGBA.
pub fn heat_color(t: f32) -> [f32; 4] {
    const STOPS: [(f32, [f32; 3]); 6] = [
        (0.0, [0.16, 0.34, 0.80]),
        (0.2, [0.10, 0.55, 0.85]),
        (0.4, [0.20, 0.78, 0.60]),
        (0.6, [0.85, 0.85, 0.25]),
        (0.8, [0.98, 0.55, 0.12]),
        (1.0, [0.88, 0.12, 0.10]),
    ];
    let t = t.clamp(0.0, 1.0);
    let mut c = STOPS[STOPS.len() - 1].1;
    for w in STOPS.windows(2) {
        let (t0, c0) = w[0];
        let (t1, c1) = w[1];
        if t <= t1 {
            let f = (t - t0) / (t1 - t0);
            c = [c0[0] + (c1[0] - c0[0]) * f, c0[1] + (c1[1] - c0[1]) * f, c0[2] + (c1[2] - c0[2]) * f];
            break;
        }
    }
    Color::srgb(c[0], c[1], c[2]).to_linear().to_f32_array()
}

pub fn heat_color32(t: f32) -> bevy_egui::egui::Color32 {
    to_color32(heat_color(t))
}

/// Propulsion scale: from the same low-end blue to violet and bright magenta,
/// so thrust never reads as drag. Input in [0, 1], output linear RGBA.
pub fn thrust_color(t: f32) -> [f32; 4] {
    const STOPS: [(f32, [f32; 3]); 3] = [(0.0, [0.16, 0.34, 0.80]), (0.5, [0.55, 0.30, 0.92]), (1.0, [0.98, 0.42, 0.95])];
    let t = t.clamp(0.0, 1.0);
    let (a, b, f) = if t < 0.5 { (STOPS[0].1, STOPS[1].1, t / 0.5) } else { (STOPS[1].1, STOPS[2].1, (t - 0.5) / 0.5) };
    let c = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f];
    Color::srgb(c[0], c[1], c[2]).to_linear().to_f32_array()
}

pub fn thrust_color32(t: f32) -> bevy_egui::egui::Color32 {
    to_color32(thrust_color(t))
}

fn to_color32(linear: [f32; 4]) -> bevy_egui::egui::Color32 {
    let c = Color::LinearRgba(LinearRgba::from_f32_array(linear)).to_srgba();
    bevy_egui::egui::Color32::from_rgb((c.red * 255.0) as u8, (c.green * 255.0) as u8, (c.blue * 255.0) as u8)
}

const DRY: [f32; 4] = [0.55, 0.55, 0.58, 1.0];
const SKIN: [f32; 3] = [0.86, 0.68, 0.55];

fn update_body(
    sim: Res<Sim>,
    view: Res<ViewOptions>,
    body: Res<BodyMeshes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut q: Query<(&SegmentMesh, &mut Transform)>,
    mut last: Local<(u64, u64, Option<usize>, Option<ColorMode>, f32)>,
) {
    let key = (sim.revision, sim.body_revision, view.highlight, Some(view.color_mode), view.heat_max);
    if *last == key {
        return;
    }
    *last = key;

    for (s, mut t) in &mut q {
        t.translation = sim.state.seg_pos[s.0];
        t.rotation = sim.state.seg_rot[s.0];
    }

    let report = &sim.report;
    let max_seg = report.segments.iter().map(|f| f.drag().abs()).fold(1e-6, f32::max);
    let skin = Color::srgb(SKIN[0], SKIN[1], SKIN[2]).to_linear().to_f32_array();
    for (i, h) in body.meshes.iter().enumerate() {
        let Some(mut mesh) = meshes.get_mut(h) else { continue };
        let heat = report.sample_heat.get(i * SAMPLES_PER_SEGMENT..(i + 1) * SAMPLES_PER_SEGMENT);
        let dim = view.highlight.is_some_and(|hl| hl != i);
        let seg_drag = report.segments[i].drag();
        let seg_color =
            if seg_drag < 0.0 { thrust_color(-seg_drag / max_seg) } else { heat_color(seg_drag / max_seg) };
        let colors: Vec<[f32; 4]> = (0..SAMPLES_PER_SEGMENT)
            .map(|k| {
                let h = heat.map_or(0.0, |h| h[k]);
                let mut c = if h.is_nan() {
                    DRY
                } else {
                    match view.color_mode {
                        ColorMode::Surface if h < 0.0 => thrust_color((-h / view.heat_max).sqrt()),
                        ColorMode::Surface => heat_color((h / view.heat_max).sqrt()),
                        ColorMode::Segment => seg_color,
                        ColorMode::Plain => skin,
                    }
                };
                if dim {
                    for ch in &mut c[..3] {
                        *ch *= 0.25;
                    }
                }
                c
            })
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    }
}
