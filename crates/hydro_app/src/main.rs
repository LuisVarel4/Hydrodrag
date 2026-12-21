// Release builds on Windows run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod body_render;
mod camera;
mod flow_viz;
mod scene;
mod sim;
mod storage;
mod stroke_storage;
mod timeline;
mod ui;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_egui::EguiPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Hydrodrag: swimmer drag visualizer".into(),
                // Created at scale factor 1, so on high-DPI screens (Retina,
                // 4K) this is a logical size; the window is maximized anyway.
                resolution: WindowResolution::new(1360, 800),
                // Wayland app_id / X11 WM_CLASS: must match hydrodrag.desktop
                // so the dock and taskbar show the app's name and icon.
                name: cfg!(all(unix, not(target_os = "macos"))).then(|| "hydrodrag".into()),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .add_plugins((
            sim::SimPlugin,
            scene::ScenePlugin,
            body_render::BodyRenderPlugin,
            camera::OrbitCameraPlugin,
            flow_viz::FlowVizPlugin,
            ui::UiPlugin,
        ))
        .add_systems(Startup, maximize)
        .add_systems(Update, set_window_icon)
        .run();
}

fn maximize(mut window: Single<&mut Window, With<bevy::window::PrimaryWindow>>) {
    window.set_maximized(true);
}

/// Gives the window (title bar, taskbar, Alt+Tab) the app icon. The winit window
/// only exists after the first frames, so retry until it is there.
fn set_window_icon(
    mut done: Local<bool>,
    window: Query<Entity, With<bevy::window::PrimaryWindow>>,
    _main_thread: bevy::ecs::system::NonSendMarker,
) {
    if *done {
        return;
    }
    let Ok(entity) = window.single() else { return };
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let Some(win) = windows.get_window(entity) else { return };
        const RGBA: &[u8] = include_bytes!("../assets/icon64.rgba");
        if let Ok(icon) = winit::window::Icon::from_rgba(RGBA.to_vec(), 64, 64) {
            win.set_window_icon(Some(icon));
        }
        *done = true;
    });
}
