//! Orbit camera: left-drag to orbit, right/middle-drag to pan, scroll to zoom.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::input::EguiWantsInput;

use crate::scene::UiMargins;

pub struct OrbitCameraPlugin;

impl Plugin for OrbitCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, orbit);
    }
}

#[derive(Component, Clone, Copy)]
pub struct OrbitCamera {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub radius: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self { target: Vec3::new(0.0, -0.6, 0.0), yaw: 0.6, pitch: 0.12, radius: 3.4 }
    }
}

impl OrbitCamera {
    pub fn transform(&self) -> Transform {
        let rot = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch);
        let pos = self.target + rot * Vec3::new(0.0, 0.0, self.radius);
        Transform::from_translation(pos).looking_at(self.target, Vec3::Y)
    }

    /// Named views for the toolbar.
    pub fn preset(name: &str) -> Self {
        let d = Self::default();
        match name {
            "Side" => Self { yaw: 0.0, pitch: 0.0, radius: 3.6, ..d },
            "Front" => Self { yaw: std::f32::consts::FRAC_PI_2, pitch: 0.05, radius: 2.6, ..d },
            "Top" => Self { yaw: 0.0, pitch: 1.45, radius: 3.6, ..d },
            "Below" => Self { yaw: 0.3, pitch: -0.9, ..d },
            _ => d,
        }
    }
}

fn orbit(
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    egui_input: Res<EguiWantsInput>,
    margins: Res<UiMargins>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut dragging: Local<bool>,
    mut q: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    let Ok((mut cam, mut t)) = q.single_mut() else { return };
    let before = (cam.target, cam.yaw, cam.pitch, cam.radius);

    // The panels sit on egui's background layer, which egui does not report as
    // "pointer over UI", so check the panel margins too. `is_pointer_over_area`
    // covers popups and buttons floating over the 3D view.
    let size = Vec2::new(window.width(), window.height());
    let over_view = window.cursor_position().is_some_and(|p| margins.view_contains(p, size))
        && !egui_input.is_pointer_over_area();

    // A drag belongs to wherever it started, even if it later crosses a panel edge.
    const BUTTONS: [MouseButton; 3] = [MouseButton::Left, MouseButton::Right, MouseButton::Middle];
    if buttons.any_just_pressed(BUTTONS) {
        *dragging = over_view;
    } else if !buttons.any_pressed(BUTTONS) {
        *dragging = false;
    }

    if *dragging && !egui_input.wants_pointer_input() {
        let d = motion.delta;
        if buttons.pressed(MouseButton::Left) {
            cam.yaw -= d.x * 0.006;
            cam.pitch = (cam.pitch + d.y * 0.006).clamp(-1.5, 1.5);
        } else if buttons.pressed(MouseButton::Right) || buttons.pressed(MouseButton::Middle) {
            let rot = t.rotation;
            let k = cam.radius * 0.0015;
            cam.target += rot * Vec3::new(-d.x * k, d.y * k, 0.0);
        }
    }
    if over_view {
        let s = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
        };
        if s != 0.0 {
            cam.radius = (cam.radius * (1.0 - s * 0.1)).clamp(0.8, 15.0);
        }
    }

    if before != (cam.target, cam.yaw, cam.pitch, cam.radius) || cam.is_changed() {
        *t = cam.transform();
    }
}
