//! Cameras, lights, water surface and pool floor.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraOutputMode, Viewport};
use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy::window::PrimaryWindow;
use bevy_egui::{EguiGlobalSettings, PrimaryEguiContext};

use crate::camera::OrbitCamera;
use crate::sim::ViewOptions;

pub const WATER_COLOR: Color = Color::srgb(0.03, 0.16, 0.24);
pub const POOL_DEPTH: f32 = 2.0;

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(WATER_COLOR))
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb(0.75, 0.88, 1.0),
                brightness: 1400.0,
                affects_lightmapped_meshes: true,
            })
            .init_resource::<UiMargins>()
            .add_systems(Startup, setup)
            .add_systems(Update, (apply_viewport, toggle_water));
    }
}

/// Screen space taken by the egui side panels, in logical pixels.
#[derive(Resource, Default)]
pub struct UiMargins {
    pub left: f32,
    pub right: f32,
    /// Timeline panel under the 3D view (stroke mode).
    pub bottom: f32,
}

impl UiMargins {
    /// Is a window position (logical pixels) over the 3D view, not a panel?
    pub fn view_contains(&self, pos: Vec2, window: Vec2) -> bool {
        pos.x >= self.left && pos.x < window.x - self.right && pos.y >= 0.0 && pos.y < window.y - self.bottom
    }
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
struct WaterSurface;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut egui_settings: ResMut<EguiGlobalSettings>,
) {
    // The egui context lives on its own camera (spawned below), not the 3D one.
    egui_settings.auto_create_primary_context = false;
    let orbit = OrbitCamera::default();
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        orbit.transform(),
        orbit,
        DistanceFog {
            color: WATER_COLOR,
            falloff: FogFalloff::Linear { start: 6.0, end: 18.0 },
            ..default()
        },
    ));

    // Separate camera for egui so the 3D viewport can be shrunk between the panels.
    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
    ));

    commands.spawn((
        DirectionalLight { illuminance: 12000.0, shadow_maps_enabled: true, ..default() },
        // One cascade covering the pool is plenty and is cheap on integrated GPUs.
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 0.1,
            maximum_distance: 12.0,
            first_cascade_far_bound: 12.0,
            overlap_proportion: 0.0,
        }
        .build(),
        Transform::from_xyz(1.5, 6.0, 2.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 1800.0, color: Color::srgb(0.6, 0.8, 1.0), ..default() },
        Transform::from_xyz(-2.0, -3.0, -1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Water surface (seen from above and below).
    commands.spawn((
        WaterSurface,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(14.0, 8.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.45, 0.75, 0.95, 0.18),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.08,
            reflectance: 0.6,
            double_sided: true,
            cull_mode: None,
            ..default()
        })),
        Transform::IDENTITY,
    ));

    // Pool floor.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(14.0, 8.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.25, 0.55, 0.68),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -POOL_DEPTH, 0.0),
    ));
    // Lane line on the floor.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(14.0, 0.25))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.05, 0.08, 0.15),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -POOL_DEPTH + 0.002, 0.0),
    ));
}

fn toggle_water(view: Res<ViewOptions>, mut q: Query<&mut Visibility, With<WaterSurface>>) {
    if !view.is_changed() {
        return;
    }
    for mut v in &mut q {
        *v = if view.show_water { Visibility::Visible } else { Visibility::Hidden };
    }
}

fn apply_viewport(
    margins: Res<UiMargins>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera, With<MainCamera>>,
) {
    let scale = window.scale_factor();
    let (w, h) = (window.physical_width(), window.physical_height());
    let left = ((margins.left * scale) as u32).min(w.saturating_sub(64));
    let right = ((margins.right * scale) as u32).min(w.saturating_sub(left + 64));
    let bottom = ((margins.bottom * scale) as u32).min(h.saturating_sub(64));
    let size = UVec2::new(w.saturating_sub(left + right).max(1), h.saturating_sub(bottom).max(1));
    let vp = Viewport { physical_position: UVec2::new(left, 0), physical_size: size, ..default() };
    if camera.viewport.as_ref().map(|v| (v.physical_position, v.physical_size))
        != Some((vp.physical_position, vp.physical_size))
    {
        camera.viewport = Some(vp);
    }
}
