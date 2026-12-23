//! egui panels: controls on the left, drag analysis on the right.

use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, RichText, Ui};
use bevy_egui::{EguiContexts, EguiPrimaryContextPass};
use hydro_core::skeleton::Side;
use hydro_core::{SEGMENT_COUNT, SEGMENTS, Scenario, presets};

use crate::body_render::heat_color32;
use crate::camera::OrbitCamera;
use crate::flow_viz::segment_anchor;
use crate::scene::{MainCamera, UiMargins};
use crate::sim::{ColorMode, Mode, Sim, ViewOptions, curve_speeds};
use crate::storage;
use crate::timeline::{self, StrokeUi};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiState>().add_systems(EguiPrimaryContextPass, ui_system);
    }
}

#[derive(Resource)]
struct UiState {
    symmetric: bool,
    save_name: String,
    saved: Vec<String>,
    status: Option<(String, f64)>,
    styled: bool,
    fps: f32,
    /// Joint sliders edit both sides at once while editing a stroke keyframe.
    stroke_symmetric: bool,
    stroke: StrokeUi,
    show_left: bool,
    show_right: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            symmetric: true,
            save_name: "my pose".into(),
            saved: storage::list(),
            status: None,
            styled: false,
            fps: 60.0,
            stroke_symmetric: false,
            stroke: StrokeUi::default(),
            show_left: true,
            show_right: true,
        }
    }
}

pub(crate) const PRESSURE_C: Color32 = Color32::from_rgb(235, 125, 55);
const WAVE_C: Color32 = Color32::from_rgb(80, 205, 195);
const FRICTION_C: Color32 = Color32::from_rgb(125, 160, 215);
pub(crate) const ACCENT: Color32 = Color32::from_rgb(90, 200, 250);

#[allow(clippy::too_many_arguments)]
fn ui_system(
    mut contexts: EguiContexts,
    mut sim: ResMut<Sim>,
    mut view: ResMut<ViewOptions>,
    mut st: ResMut<UiState>,
    mut margins: ResMut<UiMargins>,
    mut orbit: Query<&mut OrbitCamera>,
    camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    time: Res<Time>,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    if !st.styled {
        ctx.all_styles_mut(|style| {
            style.spacing.slider_width = 150.0;
            style.spacing.item_spacing = egui::vec2(6.0, 5.0);
        });
        st.styled = true;
    }
    let now = time.elapsed_secs_f64();
    let dt = time.delta_secs();
    if dt > 0.0 {
        st.fps = st.fps * 0.95 + 0.05 / dt;
    }
    let mut root = Ui::new(
        ctx.clone(),
        "root".into(),
        egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()),
    );

    let stroke_mode = sim.mode == Mode::Stroke;
    let mut scenario = sim.scenario.clone();
    // In stroke mode the pose and attitude sliders show (and edit) the stroke at the playhead.
    let keyframe = if stroke_mode {
        let (p, a) = sim.stroke.pose_at_playhead();
        scenario.pose = p.clone();
        scenario.attitude = a;
        scenario.speed_mps = sim.stroke.stroke.speed_mps;
        Some((p, a))
    } else {
        None
    };
    let mut hover: Option<usize> = None;
    let mut status: Option<String> = None;
    // Space plays / pauses, arrows step through the cycle.
    if stroke_mode && !ctx.egui_wants_keyboard_input() {
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) {
                sim.stroke.playing = !sim.stroke.playing;
            }
            let step = if i.modifiers.shift { 0.1 } else { 1.0 / 96.0 };
            if i.key_pressed(egui::Key::ArrowRight) {
                sim.stroke.phase = (sim.stroke.phase + step).rem_euclid(1.0);
                sim.stroke.playing = false;
                sim.dirty = true;
            }
            if i.key_pressed(egui::Key::ArrowLeft) {
                sim.stroke.phase = (sim.stroke.phase - step).rem_euclid(1.0);
                sim.stroke.playing = false;
                sim.dirty = true;
            }
        });
    }

    // H hides both side panels, or brings them back.
    if !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::H)) {
        let show = !(st.show_left || st.show_right);
        st.show_left = show;
        st.show_right = show;
    }

    // ---------------- Left: controls ----------------
    let left = if !st.show_left { 0.0 } else { egui::Panel::left("controls")
        .resizable(true)
        .default_size(330.0)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                ui.label(RichText::new("HYDRODRAG").size(22.0).strong().color(ACCENT));
                ui.label(RichText::new("Swimmer drag visualizer").weak());
                ui.separator();

                mode_switch(ui, &mut sim);
                if stroke_mode {
                    timeline::stroke_section(ui, &mut sim);
                    keyframe_attitude_section(ui, &mut scenario, &sim);
                    let mut sym = st.stroke_symmetric;
                    joints_section(ui, &mut scenario, &mut sym, &mut hover, &mut view, true);
                    st.stroke_symmetric = sym;
                    body_section(ui, &mut scenario);
                    let ctx2 = ctx.clone();
                    status = timeline::stroke_storage_section(ui, &mut sim, &mut st.stroke, &ctx2);
                } else {
                    scenario_section(ui, &mut scenario, &mut sim);
                    swim_section(ui, &mut scenario);
                    let mut sym = st.symmetric;
                    joints_section(ui, &mut scenario, &mut sym, &mut hover, &mut view, false);
                    st.symmetric = sym;
                    body_section(ui, &mut scenario);
                    storage_section(ui, &mut scenario, &mut st, now, &ctx);
                }
                ui.add_space(20.0);
            });
        })
        .response
        .rect
        .width() };

    // ---------------- Right: analysis ----------------
    let right = if !st.show_right { 0.0 } else { egui::Panel::right("analysis")
        .resizable(true)
        .default_size(360.0)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                if stroke_mode {
                    timeline::stroke_totals(ui, &sim);
                    ui.separator();
                    timeline::stroke_segments(ui, &sim, &mut st.stroke, &mut hover);
                    ui.separator();
                } else {
                    totals_section(ui, &mut sim);
                    ui.separator();
                    segments_section(ui, &sim, &mut hover, &mut view);
                    ui.separator();
                    curve_section(ui, &sim);
                    ui.separator();
                }
                view_section(ui, &mut view, &mut orbit);
                ui.add_space(20.0);
            });
        })
        .response
        .rect
        .width() };

    // ---------------- Bottom: stroke timeline ----------------
    let bottom = if stroke_mode {
        egui::Panel::bottom("timeline")
            .resizable(true)
            .default_size(200.0)
            .show(&mut root, |ui| timeline::timeline_panel(ui, &mut sim, &mut st.stroke))
            .response
            .rect
            .height()
    } else {
        0.0
    };

    margins.left = left;
    margins.right = right;
    margins.bottom = bottom;
    if let Some(msg) = status {
        st.status = Some((msg, now));
    }
    if view.highlight != hover {
        view.highlight = hover;
    }

    // Apply edits.
    if let Some((kpose, katt)) = keyframe {
        // A changed slider writes the playhead's keyframe (adding one if needed).
        if scenario.pose != kpose || scenario.attitude != katt {
            let phase = sim.stroke.phase;
            let mut pose = scenario.pose.clone();
            pose.clamp();
            sim.stroke.stroke.set_keyframe(phase, pose, scenario.attitude);
            sim.stroke.playing = false;
            sim.stroke.touch();
            sim.dirty = true;
        }
        if scenario.speed_mps != sim.stroke.stroke.speed_mps {
            sim.stroke.stroke.speed_mps = scenario.speed_mps;
            sim.stroke.touch();
            sim.dirty = true;
        }
        // The pose-mode scenario keeps its own pose; only the body is shared.
        scenario.pose = sim.scenario.pose.clone();
        scenario.attitude = sim.scenario.attitude;
        scenario.speed_mps = sim.scenario.speed_mps;
        if scenario.body != sim.scenario.body {
            sim.stroke.touch();
        }
    }
    if scenario != sim.scenario {
        if scenario.body != sim.scenario.body {
            sim.body_dirty = true;
        }
        sim.scenario = scenario;
        sim.dirty = true;
    }

    overlay(&ctx, &sim, &view, &camera, left, right, bottom);
    let screen = ctx.viewport_rect();
    panel_toggle(&ctx, "toggle_left", egui::pos2(left + 6.0, 6.0), egui::Align2::LEFT_TOP, true, &mut st.show_left);
    panel_toggle(
        &ctx,
        "toggle_right",
        egui::pos2(screen.right() - right - 6.0, 6.0),
        egui::Align2::RIGHT_TOP,
        false,
        &mut st.show_right,
    );
    ctx.layer_painter(egui::LayerId::new(egui::Order::Background, "fps".into())).text(
        egui::pos2(left + 40.0, 10.0),
        egui::Align2::LEFT_TOP,
        format!("{:.0} fps", st.fps),
        egui::FontId::monospace(11.0),
        Color32::from_white_alpha(110),
    );
    if let Some((msg, t)) = &st.status {
        if now - t > 4.0 {
            st.status = None;
        } else {
            let msg = msg.clone();
            egui::Area::new("status".into())
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2((left - right) * 0.5, -40.0 - bottom))
                .show(&ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(msg));
                });
        }
    }
    Ok(())
}

/// Small arrow button at a side panel's inner edge that hides or shows the panel.
fn panel_toggle(ctx: &egui::Context, id: &'static str, pos: egui::Pos2, pivot: egui::Align2, is_left: bool, shown: &mut bool) {
    let arrow = if *shown == is_left { "◀" } else { "▶" };
    let tip = if *shown { "Hide this panel (H: both)" } else { "Show this panel (H: both)" };
    egui::Area::new(id.into()).fixed_pos(pos).pivot(pivot).show(ctx, |ui| {
        if ui.button(arrow).on_hover_text(tip).clicked() {
            *shown = !*shown;
        }
    });
}

pub(crate) fn section<R>(ui: &mut Ui, title: &str, open: bool, add: impl FnOnce(&mut Ui) -> R) {
    egui::CollapsingHeader::new(RichText::new(title).strong()).default_open(open).show(ui, add);
}

fn scenario_section(ui: &mut Ui, sc: &mut Scenario, sim: &mut Sim) {
    section(ui, "Preset", true, |ui| {
        let list = presets();
        egui::ComboBox::from_id_salt("preset")
            .width(260.0)
            .selected_text(sc.name.clone())
            .show_ui(ui, |ui| {
                for p in &list {
                    if ui.selectable_label(sc.name == p.name, p.name).on_hover_text(p.description).clicked() {
                        sc.name = p.name.to_string();
                        sc.pose = p.pose.clone();
                        sc.attitude = p.attitude;
                    }
                }
            });
        if let Some(p) = list.iter().find(|p| p.name == sc.name) {
            ui.label(RichText::new(p.description).weak().small());
        }
        ui.horizontal(|ui| {
            if ui.button("📌 Pin as reference").on_hover_text("Compare every change against this drag").clicked() {
                sim.pin_reference();
            }
            if sim.reference.is_some() && ui.button("Clear").clicked() {
                sim.reference = None;
            }
        });
    });
}

fn pace_text(speed: f32) -> String {
    if speed < 0.05 {
        return "—".into();
    }
    let secs = 100.0 / speed;
    format!("{}:{:04.1} /100 m", (secs / 60.0) as u32, secs % 60.0)
}

fn swim_section(ui: &mut Ui, sc: &mut Scenario) {
    section(ui, "Swim", true, |ui| {
        ui.add(egui::Slider::new(&mut sc.speed_mps, 0.0..=3.0).text("speed").suffix(" m/s").fixed_decimals(2));
        ui.label(RichText::new(format!("pace ≈ {}", pace_text(sc.speed_mps))).weak().small());
        ui.add(
            egui::Slider::new(&mut sc.attitude.depth_m, 0.0..=1.5)
                .text("depth")
                .suffix(" m")
                .fixed_decimals(2),
        )
        .on_hover_text("Depth of the body's centre below the surface");
        ui.add(egui::Slider::new(&mut sc.attitude.pitch_deg, -30.0..=30.0).text("pitch (head up +)").suffix("°"));
        ui.add(egui::Slider::new(&mut sc.attitude.roll_deg, -90.0..=90.0).text("roll (left up +)").suffix("°"));
        ui.add(egui::Slider::new(&mut sc.attitude.yaw_deg, -30.0..=30.0).text("yaw").suffix("°"));
    });
}

fn joints_section(
    ui: &mut Ui,
    sc: &mut Scenario,
    symmetric: &mut bool,
    hover: &mut Option<usize>,
    view: &mut ViewOptions,
    keyframe: bool,
) {
    let title = if keyframe { "Joints (keyframe at the playhead)" } else { "Joints" };
    section(ui, title, true, |ui| {
        let mut changed = false;
        ui.horizontal(|ui| {
            let sym = ui.checkbox(symmetric, "Symmetric");
            if keyframe {
                sym.on_hover_text("Edit left and right together. Leave off for freestyle and backstroke.");
            }
            if !keyframe && ui.button("Reset pose").clicked() {
                sc.pose = Default::default();
                sc.name = "Custom".into();
            }
        });
        if keyframe {
            ui.label(RichText::new("Moving a slider sets a keyframe at the playhead.").small().weak());
        }
        let st_symmetric = *symmetric;
        for (i, d) in SEGMENTS.iter().enumerate() {
            if d.dofs.is_empty() || (st_symmetric && d.side == Side::Right) {
                continue;
            }
            let name = if st_symmetric { d.joint.trim_end_matches(" L").to_string() } else { d.joint.to_string() };
            let resp = egui::CollapsingHeader::new(name)
                .id_salt(("joint", i))
                .default_open(false)
                .show(ui, |ui| {
                    for (k, dof) in d.dofs.iter().enumerate() {
                        let before = sc.pose.angles[i][k];
                        let r = ui.add(
                            egui::Slider::new(&mut sc.pose.angles[i][k], dof.min..=dof.max)
                                .suffix("°")
                                .fixed_decimals(0),
                        );
                        ui.label(RichText::new(dof.label).small().weak());
                        if r.hovered() || r.dragged() {
                            *hover = Some(i);
                        }
                        if sc.pose.angles[i][k] != before {
                            if !keyframe {
                                sc.name = "Custom".into();
                            }
                            view.selected = Some(i);
                            changed = true;
                        }
                    }
                });
            if resp.header_response.hovered() {
                *hover = Some(i);
            }
        }
        // Pose mode keeps the pose mirrored; a keyframe is mirrored only when edited,
        // so asymmetric strokes are left alone until you change them.
        if st_symmetric && (!keyframe || changed) {
            sc.pose.mirror_from(true);
        }
    });
}

fn mode_switch(ui: &mut Ui, sim: &mut Sim) {
    ui.horizontal(|ui| {
        let before = sim.mode;
        ui.selectable_value(&mut sim.mode, Mode::Pose, RichText::new("  Pose  ").strong())
            .on_hover_text("One static pose: where does its drag come from?");
        ui.selectable_value(&mut sim.mode, Mode::Stroke, RichText::new("  Stroke  ").strong())
            .on_hover_text("A whole stroke cycle: drag and propulsion moment by moment");
        if sim.mode != before {
            sim.dirty = true;
            sim.stroke.pose_cache = None;
        }
    });
    ui.separator();
}

/// Depth and body angles of the keyframe at the playhead.
fn keyframe_attitude_section(ui: &mut Ui, sc: &mut Scenario, sim: &Sim) {
    section(ui, "Body position (keyframe)", false, |ui| {
        ui.add(egui::Slider::new(&mut sc.attitude.depth_m, 0.0..=1.5).text("depth").suffix(" m").fixed_decimals(2))
            .on_hover_text("Depth of the body's centre below the surface");
        ui.add(egui::Slider::new(&mut sc.attitude.pitch_deg, -30.0..=30.0).text("pitch (head up +)").suffix("°"));
        let roll_label = if sim.stroke.stroke.supine { "roll (on the back)" } else { "roll (left up +)" };
        ui.add(egui::Slider::new(&mut sc.attitude.roll_deg, -90.0..=90.0).text(roll_label).suffix("°"));
        ui.add(egui::Slider::new(&mut sc.attitude.yaw_deg, -30.0..=30.0).text("yaw").suffix("°"));
    });
}

fn body_section(ui: &mut Ui, sc: &mut Scenario) {
    section(ui, "Body", false, |ui| {
        let b = &mut sc.body;
        let mut cm = b.height_m * 100.0;
        if ui.add(egui::Slider::new(&mut cm, 140.0..=220.0).text("height").suffix(" cm").fixed_decimals(0)).changed() {
            b.height_m = cm / 100.0;
        }
        ui.add(egui::Slider::new(&mut b.mass_kg, 40.0..=130.0).text("mass").suffix(" kg").fixed_decimals(0));
        ui.label(RichText::new("Segment length multipliers").small().weak());
        ui.add(egui::Slider::new(&mut b.arm_scale, 0.85..=1.2).text("arms").fixed_decimals(2));
        ui.add(egui::Slider::new(&mut b.leg_scale, 0.85..=1.2).text("legs").fixed_decimals(2));
        ui.add(egui::Slider::new(&mut b.torso_scale, 0.85..=1.2).text("torso").fixed_decimals(2));
        ui.add(egui::Slider::new(&mut b.shoulder_scale, 0.85..=1.25).text("shoulder width").fixed_decimals(2));
        if ui.button("Reset body").clicked() {
            *b = Default::default();
        }
    });
}

fn storage_section(ui: &mut Ui, sc: &mut Scenario, st: &mut UiState, now: f64, ctx: &egui::Context) {
    section(ui, "Save / load", false, |ui| {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut st.save_name).desired_width(170.0));
            if ui.button("💾 Save").clicked() {
                let mut to_save = sc.clone();
                to_save.name = st.save_name.trim().to_string();
                st.status = Some((
                    match storage::save(&to_save) {
                        Ok(path) => format!("Saved {}", path.display()),
                        Err(e) => format!("Could not save: {e}"),
                    },
                    now,
                ));
                st.saved = storage::list();
            }
        });
        let mut load = None;
        let mut delete = None;
        for name in &st.saved {
            ui.horizontal(|ui| {
                if ui.button("Load").clicked() {
                    load = Some(name.clone());
                }
                if ui.small_button("🗑").on_hover_text("Delete").clicked() {
                    delete = Some(name.clone());
                }
                ui.label(name);
            });
        }
        if let Some(name) = load {
            match storage::load(&name) {
                Ok(loaded) => *sc = loaded,
                Err(e) => st.status = Some((format!("Could not load: {e}"), now)),
            }
        }
        if let Some(name) = delete {
            storage::delete(&name);
            st.saved = storage::list();
        }
        ui.horizontal(|ui| {
            if ui.button("Copy as JSON").clicked() {
                ctx.copy_text(sc.to_json());
                st.status = Some(("Scenario copied to clipboard".into(), now));
            }
            if ui.button("Open folder").clicked() {
                let dir = storage::dir();
                let _ = std::fs::create_dir_all(&dir);
                storage::open_in_file_manager(&dir);
            }
        });
    });
}

fn totals_section(ui: &mut Ui, sim: &mut Sim) {
    let r = &sim.report;
    ui.label(RichText::new("TOTAL DRAG").small().strong().color(Color32::GRAY));
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{:.1} N", r.drag_n)).size(34.0).strong().color(Color32::WHITE));
        ui.vertical(|ui| {
            ui.label(format!("at {:.2} m/s", r.speed_mps));
            ui.label(RichText::new(format!("{:.0} W to overcome", r.power_w)).weak());
        });
    });
    if let Some(reference) = &sim.reference {
        let same_speed = (reference.speed_mps - r.speed_mps).abs() < 1e-3;
        let base = if same_speed {
            reference.drag_n
        } else {
            interpolate_curve(&reference.curve, r.speed_mps).unwrap_or(reference.drag_n)
        };
        let delta = r.drag_n - base;
        let pct = if base > 0.0 { delta / base * 100.0 } else { 0.0 };
        let color = if delta > 0.05 {
            Color32::from_rgb(255, 120, 100)
        } else if delta < -0.05 {
            Color32::from_rgb(120, 230, 140)
        } else {
            Color32::GRAY
        };
        ui.label(
            RichText::new(format!("{delta:+.1} N ({pct:+.1}%) vs \"{}\"", reference.name))
                .color(color)
                .strong(),
        );
    }
    ui.add_space(4.0);
    let total = r.drag_n.max(1e-6);
    let bar_w = ui.available_width().min(330.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(bar_w, 14.0), egui::Sense::hover());
    let p = ui.painter();
    let mut x = rect.left();
    for (v, c) in [(r.pressure_n, PRESSURE_C), (r.wave_n, WAVE_C), (r.friction_n, FRICTION_C)] {
        let w = (v.max(0.0) / total) * rect.width();
        p.rect_filled(egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(w, rect.height())), 2.0, c);
        x += w;
    }
    egui::Grid::new("totals").num_columns(2).spacing([16.0, 2.0]).show(ui, |ui| {
        let row = |ui: &mut Ui, c: Color32, name: &str, v: String, tip: &str| {
            ui.label(RichText::new(format!("■ {name}")).color(c)).on_hover_text(tip);
            ui.label(v);
            ui.end_row();
        };
        row(ui, PRESSURE_C, "Form (pressure)", format!("{:.1} N", r.pressure_n), "Water piling up in front of exposed surfaces and the low-pressure wake behind them");
        row(ui, WAVE_C, "Wave", format!("{:.1} N", r.wave_n), "Energy spent making surface waves; fades out below ~0.6 m depth");
        row(ui, FRICTION_C, "Skin friction", format!("{:.1} N", r.friction_n), "Water dragging along the skin (and suit)");
        let gray = Color32::GRAY;
        row(ui, gray, "Frontal area", format!("{:.3} m²", r.frontal_area_m2), "Area the water hits head-on");
        row(ui, gray, "Drag area CdA", format!("{:.3} m²", r.drag_area_m2()), "Drag / dynamic pressure: lower is more streamlined");
        row(ui, gray, "Vertical force", format!("{:+.1} N", r.lift_n), "Hydrodynamic lift (+ up)");
        row(
            ui,
            gray,
            "Pitch moment",
            format!("{:+.1} N·m", r.pitch_moment_nm),
            "+ lifts the head / sinks the legs, − pushes the head down",
        );
        row(ui, gray, "Reynolds / Froude", format!("{:.1e} / {:.2}", r.reynolds, r.froude), "Flow regime numbers based on body length");
    });
}

fn interpolate_curve(curve: &[hydro_core::CurvePoint], v: f32) -> Option<f32> {
    let w = curve.windows(2).find(|w| v >= w[0].speed_mps && v <= w[1].speed_mps)?;
    let f = (v - w[0].speed_mps) / (w[1].speed_mps - w[0].speed_mps);
    Some(w[0].drag_n + (w[1].drag_n - w[0].drag_n) * f)
}

fn segments_section(ui: &mut Ui, sim: &Sim, hover: &mut Option<usize>, view: &mut ViewOptions) {
    ui.label(RichText::new("WHERE THE DRAG COMES FROM").small().strong().color(Color32::GRAY));
    let r = &sim.report;
    let mut order: Vec<usize> = (0..SEGMENT_COUNT).collect();
    order.sort_by(|&a, &b| r.segments[b].drag().total_cmp(&r.segments[a].drag()));
    let max = r.segments.iter().map(|s| s.drag()).fold(1e-6, f32::max);
    let total = r.drag_n.max(1e-6);
    let width = ui.available_width().min(340.0);
    for i in order {
        let s = &r.segments[i];
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 18.0), egui::Sense::click());
        let p = ui.painter_at(rect);
        let hl = resp.hovered() || view.selected == Some(i);
        if hl {
            p.rect_filled(rect, 3.0, Color32::from_white_alpha(18));
        }
        let label_w = 92.0;
        let num_w = 92.0;
        p.text(
            rect.left_center() + egui::vec2(4.0, 0.0),
            egui::Align2::LEFT_CENTER,
            SEGMENTS[i].label,
            egui::FontId::proportional(12.5),
            Color32::LIGHT_GRAY,
        );
        let bar = egui::Rect::from_min_max(
            egui::pos2(rect.left() + label_w, rect.top() + 3.0),
            egui::pos2(rect.right() - num_w, rect.bottom() - 3.0),
        );
        let mut x = bar.left();
        for (v, c) in [(-s.pressure.x, PRESSURE_C), (-s.wave.x, WAVE_C), (-s.friction.x, FRICTION_C)] {
            let w = (v.max(0.0) / max) * bar.width();
            p.rect_filled(egui::Rect::from_min_size(egui::pos2(x, bar.top()), egui::vec2(w, bar.height())), 1.5, c);
            x += w;
        }
        let mut txt = format!("{:5.1} N {:3.0}%", s.drag(), s.drag() / total * 100.0);
        if let Some(reference) = &sim.reference {
            let d = s.drag() - reference.segment_drag[i];
            if d.abs() >= 0.5 {
                txt = format!("{:5.1} N {:+.0}", s.drag(), d);
            }
        }
        p.text(
            rect.right_center() - egui::vec2(4.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            txt,
            egui::FontId::monospace(11.5),
            Color32::WHITE,
        );
        if resp.hovered() {
            *hover = Some(i);
        }
        if resp.clicked() {
            view.selected = if view.selected == Some(i) { None } else { Some(i) };
        }
    }
    ui.label(RichText::new("Hover a row to highlight that body part.").small().weak());
}

fn curve_section(ui: &mut Ui, sim: &Sim) {
    ui.label(RichText::new("DRAG VS SPEED (THIS POSE)").small().strong().color(Color32::GRAY));
    let width = ui.available_width().min(340.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 170.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let plot = egui::Rect::from_min_max(rect.min + egui::vec2(38.0, 6.0), rect.max - egui::vec2(8.0, 20.0));
    p.rect_filled(plot, 4.0, Color32::from_black_alpha(60));

    let speeds = curve_speeds();
    let vmax = *speeds.last().unwrap_or(&3.0);
    let mut fmax = sim.curve.iter().map(|c| c.drag_n).fold(10.0, f32::max);
    if let Some(r) = &sim.reference {
        fmax = r.curve.iter().map(|c| c.drag_n).fold(fmax, f32::max);
    }
    let step = nice_step(fmax * 1.02 / 5.0);
    let fmax = step * (fmax * 1.02 / step).ceil().max(1.0);
    let to_screen = |v: f32, f: f32| {
        egui::pos2(plot.left() + v / vmax * plot.width(), plot.bottom() - f / fmax * plot.height())
    };
    let grid = Color32::from_white_alpha(25);
    let ticks = (fmax / step).round() as i32;
    for k in 0..=ticks {
        let f = step * k as f32;
        let y = to_screen(0.0, f).y;
        p.line_segment([egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)], (1.0, grid));
        p.text(egui::pos2(plot.left() - 4.0, y), egui::Align2::RIGHT_CENTER, format!("{f:.0}"), egui::FontId::proportional(10.0), Color32::GRAY);
    }
    for v in [0.5f32, 1.0, 1.5, 2.0, 2.5, 3.0] {
        let x = to_screen(v, 0.0).x;
        p.line_segment([egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())], (1.0, grid));
        p.text(egui::pos2(x, plot.bottom() + 3.0), egui::Align2::CENTER_TOP, format!("{v}"), egui::FontId::proportional(10.0), Color32::GRAY);
    }
    p.text(rect.left_top() + egui::vec2(0.0, 0.0), egui::Align2::LEFT_TOP, "N", egui::FontId::proportional(10.0), Color32::GRAY);
    p.text(rect.right_bottom(), egui::Align2::RIGHT_BOTTOM, "m/s", egui::FontId::proportional(10.0), Color32::GRAY);

    let line = |pts: Vec<egui::Pos2>, c: Color32, w: f32| {
        if pts.len() > 1 {
            p.line(pts, egui::Stroke::new(w, c));
        }
    };
    let origin = std::iter::once(to_screen(0.0, 0.0));
    if let Some(r) = &sim.reference {
        line(
            origin.clone().chain(r.curve.iter().map(|c| to_screen(c.speed_mps, c.drag_n))).collect(),
            Color32::from_white_alpha(110),
            1.5,
        );
    }
    line(
        origin.clone().chain(sim.curve.iter().map(|c| to_screen(c.speed_mps, c.wave_n))).collect(),
        WAVE_C,
        1.2,
    );
    line(
        origin.clone().chain(sim.curve.iter().map(|c| to_screen(c.speed_mps, c.friction_n))).collect(),
        FRICTION_C,
        1.2,
    );
    line(origin.chain(sim.curve.iter().map(|c| to_screen(c.speed_mps, c.drag_n))).collect(), ACCENT, 2.5);

    let cur = to_screen(sim.report.speed_mps, sim.report.drag_n);
    p.circle_filled(cur, 4.5, Color32::WHITE);
    if let Some(pos) = resp.hover_pos() {
        let v = ((pos.x - plot.left()) / plot.width() * vmax).clamp(0.0, vmax);
        if let Some(f) = interpolate_curve(&sim.curve, v) {
            let pt = to_screen(v, f);
            p.circle_stroke(pt, 4.0, (1.5, ACCENT));
            p.text(pt + egui::vec2(6.0, -6.0), egui::Align2::LEFT_BOTTOM, format!("{v:.2} m/s → {f:.0} N"), egui::FontId::proportional(11.0), Color32::WHITE);
        }
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new("— total").color(ACCENT).small());
        ui.label(RichText::new("— friction").color(FRICTION_C).small());
        ui.label(RichText::new("— wave").color(WAVE_C).small());
        if sim.reference.is_some() {
            ui.label(RichText::new("— reference").color(Color32::GRAY).small());
        }
    });
}

/// Smallest of 1, 2, 2.5, 5 × 10ⁿ that is ≥ x.
pub(crate) fn nice_step(x: f32) -> f32 {
    let x = x.max(1e-3);
    let mag = 10f32.powf(x.log10().floor());
    for m in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if m * mag >= x {
            return m * mag;
        }
    }
    10.0 * mag
}

fn view_section(ui: &mut Ui, view: &mut ViewOptions, orbit: &mut Query<&mut OrbitCamera>) {
    section(ui, "View", true, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut view.color_mode, ColorMode::Surface, "Heatmap");
            ui.selectable_value(&mut view.color_mode, ColorMode::Segment, "By segment");
            ui.selectable_value(&mut view.color_mode, ColorMode::Plain, "Plain");
        });
        if view.color_mode == ColorMode::Surface {
            ui.add(egui::Slider::new(&mut view.heat_max, 0.1..=1.5).text("heat scale").fixed_decimals(2))
                .on_hover_text("Local drag per area ÷ ½ρV² shown as full red");
        }
        legend(ui, view);
        ui.checkbox(&mut view.show_forces, "Force arrows");
        if view.show_forces {
            let mut mm = view.force_scale * 1000.0;
            if ui.add(egui::Slider::new(&mut mm, 1.0..=30.0).text("mm per N").fixed_decimals(0)).changed() {
                view.force_scale = mm / 1000.0;
            }
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut view.show_flow, "Flow");
            ui.checkbox(&mut view.show_water, "Surface");
            ui.checkbox(&mut view.show_joints, "Joints");
            ui.checkbox(&mut view.show_ruler, "Ruler");
        });
        ui.horizontal(|ui| {
            ui.label("Camera:");
            for name in ["3/4", "Side", "Front", "Top", "Below"] {
                if ui.small_button(name).clicked() {
                    if let Ok(mut cam) = orbit.single_mut() {
                        *cam = OrbitCamera::preset(name);
                    }
                }
            }
        });
        ui.label(RichText::new("Left-drag: orbit · Right-drag: pan · Wheel: zoom · H: panels").small().weak());
    });
}

fn legend(ui: &mut Ui, view: &ViewOptions) {
    let width = ui.available_width().min(300.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let bar = egui::Rect::from_min_size(rect.min, egui::vec2(width, 10.0));
    let n = 48;
    for k in 0..n {
        let t0 = k as f32 / n as f32;
        let x0 = bar.left() + t0 * bar.width();
        let x1 = bar.left() + (k + 1) as f32 / n as f32 * bar.width();
        p.rect_filled(
            egui::Rect::from_min_max(egui::pos2(x0, bar.top()), egui::pos2(x1 + 0.5, bar.bottom())),
            0.0,
            heat_color32(t0),
        );
    }
    let (lo, hi) = match view.color_mode {
        ColorMode::Surface => ("low local drag".to_string(), format!("high (≥ {:.2}·½ρV²)", view.heat_max)),
        ColorMode::Segment => ("small share".to_string(), "largest segment".to_string()),
        ColorMode::Plain => (String::new(), String::new()),
    };
    let font = egui::FontId::proportional(10.0);
    p.text(egui::pos2(bar.left(), bar.bottom() + 2.0), egui::Align2::LEFT_TOP, lo, font.clone(), Color32::GRAY);
    p.text(egui::pos2(bar.right(), bar.bottom() + 2.0), egui::Align2::RIGHT_TOP, hi, font, Color32::GRAY);
}

/// Labels drawn over the 3D view: depth ruler and the biggest drag sources.
fn overlay(
    ctx: &egui::Context,
    sim: &Sim,
    view: &ViewOptions,
    camera: &Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    left: f32,
    right: f32,
    bottom: f32,
) {
    let Ok((cam, gt)) = camera.single() else { return };
    // Clip to the 3D view so labels never cover the panels.
    let mut view_rect = ctx.viewport_rect();
    view_rect.min.x += left;
    view_rect.max.x -= right;
    view_rect.max.y -= bottom;
    let painter = ctx
        .layer_painter(egui::LayerId::new(egui::Order::Background, "overlay".into()))
        .with_clip_rect(view_rect);
    let project = |p: Vec3| cam.world_to_viewport(gt, p).ok().map(|v| egui::pos2(v.x, v.y));
    let font = egui::FontId::proportional(12.0);

    if view.show_ruler {
        let x = sim.state.center.x - 1.9;
        for (d, txt) in [(0.0, "surface"), (0.5, "0.5 m"), (1.0, "1.0 m"), (1.5, "1.5 m")] {
            if let Some(p) = project(Vec3::new(x, -d, 0.0)) {
                painter.text(p + egui::vec2(-6.0, 0.0), egui::Align2::RIGHT_CENTER, txt, font.clone(), Color32::from_white_alpha(170));
            }
        }
    }

    // Top three drag sources.
    let r = &sim.report;
    let mut order: Vec<usize> = (0..SEGMENT_COUNT).collect();
    order.sort_by(|&a, &b| r.segments[b].drag().total_cmp(&r.segments[a].drag()));
    for (rank, &i) in order.iter().take(3).enumerate() {
        let d = r.segments[i].drag();
        if d < 0.5 {
            continue;
        }
        if let Some(p) = project(segment_anchor(sim, i)) {
            let text = format!("#{} {} {:.0} N", rank + 1, SEGMENTS[i].label, d);
            let galley = painter.layout_no_wrap(text, font.clone(), Color32::WHITE);
            let pos = p + egui::vec2(12.0, -24.0 - rank as f32 * 2.0);
            let bg = egui::Rect::from_min_size(pos, galley.size()).expand(4.0);
            painter.line_segment([p, bg.left_bottom()], (1.0, Color32::from_white_alpha(120)));
            painter.rect_filled(bg, 4.0, Color32::from_black_alpha(150));
            painter.galley(pos, galley, Color32::WHITE);
        }
    }

    let screen = ctx.viewport_rect();
    let hint_pos = egui::pos2(left + (screen.width() - left - right) * 0.5, screen.bottom() - bottom - 14.0);
    painter.text(
        hint_pos,
        egui::Align2::CENTER_BOTTOM,
        "Estimate from a real-time engineering model (not CFD) · calibrated to published passive-drag data",
        egui::FontId::proportional(11.0),
        Color32::from_white_alpha(90),
    );
}
