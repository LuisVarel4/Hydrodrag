//! Stroke mode UI: the stroke panel, the timeline with the drag and
//! propulsion through the cycle, and the cycle readouts.

use bevy_egui::egui::{self, Color32, RichText, Ui};
use hydro_core::stroke::{RATE_RANGE, SPEED_RANGE};
use hydro_core::{CycleReport, SEGMENT_COUNT, SEGMENTS, Stroke, stroke_presets};

use crate::body_render::{heat_color32, thrust_color32};
use crate::sim::Sim;
use crate::stroke_storage;
use crate::ui::{ACCENT, PRESSURE_C, nice_step, section};

pub const THRUST_C: Color32 = Color32::from_rgb(200, 120, 245);
pub const RESIST_C: Color32 = PRESSURE_C;
pub const SPEED_C: Color32 = Color32::from_rgb(120, 225, 150);

/// UI-only state for stroke mode.
pub struct StrokeUi {
    pub save_name: String,
    pub saved: Vec<String>,
    pub import_text: String,
    pub show_import: bool,
    /// Keyframe being dragged on the timeline.
    pub dragging: Option<usize>,
    /// Per-segment list shows the cycle average instead of the playhead.
    pub segments_cycle_mean: bool,
}

impl Default for StrokeUi {
    fn default() -> Self {
        Self {
            save_name: "my stroke".into(),
            saved: stroke_storage::list(),
            import_text: String::new(),
            show_import: false,
            dragging: None,
            segments_cycle_mean: true,
        }
    }
}

/// Status line to show after an action: `(message)`.
pub type Status = Option<String>;

fn load_stroke(sim: &mut Sim, stroke: Stroke) {
    sim.stroke.stroke = stroke;
    sim.stroke.phase = sim.stroke.phase.min(0.999);
    sim.stroke.touch();
    sim.dirty = true;
}

/// Left panel: stroke preset, rate, speed and model options.
pub fn stroke_section(ui: &mut Ui, sim: &mut Sim) {
    section(ui, "Stroke", true, |ui| {
        let list = stroke_presets();
        let current = sim.stroke.stroke.name.clone();
        let mut chosen = None;
        egui::ComboBox::from_id_salt("stroke_preset")
            .width(260.0)
            .selected_text(current.clone())
            .show_ui(ui, |ui| {
                for p in &list {
                    if ui.selectable_label(current == p.name, &p.name).on_hover_text(&p.description).clicked() {
                        chosen = Some(p.clone());
                    }
                }
            });
        if let Some(p) = chosen {
            load_stroke(sim, p);
            sim.stroke.phase = 0.0;
        }
        let desc = sim.stroke.stroke.description.clone();
        if !desc.is_empty() {
            ui.label(RichText::new(desc).weak().small());
        }

        let st = &mut sim.stroke;
        let mut rate = st.stroke.rate_cpm;
        let mut speed = st.stroke.speed_mps;
        let mut changed = false;
        changed |= ui
            .add(egui::Slider::new(&mut rate, RATE_RANGE.0..=RATE_RANGE.1).text("stroke rate").suffix(" /min").fixed_decimals(0))
            .on_hover_text("Cycles per minute. One cycle is both arms in freestyle and backstroke.")
            .changed();
        let speed_label = if st.options.free_speed { "start speed" } else { "swim speed" };
        changed |= ui
            .add(egui::Slider::new(&mut speed, SPEED_RANGE.0..=SPEED_RANGE.1).text(speed_label).suffix(" m/s").fixed_decimals(2))
            .changed();
        ui.label(RichText::new(format!("{:.2} s per cycle", 60.0 / rate.max(1.0))).weak().small());
        if changed {
            st.stroke.rate_cpm = rate;
            st.stroke.speed_mps = speed;
            st.touch();
            sim.dirty = true;
        }

        let st = &mut sim.stroke;
        let before = st.options;
        ui.checkbox(&mut st.options.dynamics.hand_lift, "Hand lift (sculling)")
            .on_hover_text("Flat-plate lift on the hands by angle of attack, on top of the pressure model");
        ui.checkbox(&mut st.options.dynamics.added_mass, "Added mass")
            .on_hover_text("Force needed to accelerate the water around a moving limb. Averages to zero over a cycle but shapes the peaks.");
        ui.checkbox(&mut st.options.free_speed, "Free speed")
            .on_hover_text("Let the net force speed the swimmer up and slow them down through the cycle, instead of holding the speed");
        if st.options != before {
            st.touch();
            sim.dirty = true;
        }

        ui.horizontal(|ui| {
            let can_pin = sim.stroke.cycle.is_some();
            if ui
                .add_enabled(can_pin, egui::Button::new("📌 Pin as reference"))
                .on_hover_text("Overlay this cycle's curve to compare another stroke or an edit")
                .clicked()
            {
                sim.pin_stroke_reference();
            }
            if sim.stroke.reference.is_some() && ui.button("Clear").clicked() {
                sim.stroke.reference = None;
            }
        });
    });
}

/// Left panel: save, load and share strokes.
pub fn stroke_storage_section(ui: &mut Ui, sim: &mut Sim, sui: &mut StrokeUi, ctx: &egui::Context) -> Status {
    let mut status = None;
    section(ui, "Save / load strokes", false, |ui| {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut sui.save_name).desired_width(170.0));
            if ui.button("💾 Save").clicked() {
                let mut to_save = sim.stroke.stroke.clone();
                to_save.name = sui.save_name.trim().to_string();
                status = Some(match stroke_storage::save(&to_save) {
                    Ok(path) => {
                        sim.stroke.stroke.name = to_save.name;
                        format!("Saved {}", path.display())
                    }
                    Err(e) => format!("Could not save: {e}"),
                });
                sui.saved = stroke_storage::list();
            }
        });
        let mut load = None;
        let mut delete = None;
        for name in &sui.saved {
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
            match stroke_storage::load(&name) {
                Ok(st) => load_stroke(sim, st),
                Err(e) => status = Some(format!("Could not load: {e}")),
            }
        }
        if let Some(name) = delete {
            stroke_storage::delete(&name);
            sui.saved = stroke_storage::list();
        }
        ui.horizontal(|ui| {
            if ui.button("Copy as JSON").clicked() {
                ctx.copy_text(sim.stroke.stroke.to_json());
                status = Some("Stroke copied to clipboard".into());
            }
            if ui.button("Paste JSON…").clicked() {
                sui.show_import = !sui.show_import;
            }
            if ui.button("Open folder").clicked() {
                let dir = stroke_storage::dir();
                let _ = std::fs::create_dir_all(&dir);
                crate::storage::open_in_file_manager(&dir);
            }
        });
        if sui.show_import {
            ui.label(RichText::new("Paste a stroke's JSON here:").small().weak());
            ui.add(egui::TextEdit::multiline(&mut sui.import_text).desired_rows(4).desired_width(f32::INFINITY));
            if ui.button("Load pasted stroke").clicked() {
                match Stroke::from_json(&sui.import_text) {
                    Ok(st) => {
                        load_stroke(sim, st);
                        sui.import_text.clear();
                        sui.show_import = false;
                        status = Some("Stroke loaded".into());
                    }
                    Err(e) => status = Some(format!("Not a stroke: {e}")),
                }
            }
        }
    });
    status
}

/// Bottom panel: transport, keyframes and the cycle chart.
pub fn timeline_panel(ui: &mut Ui, sim: &mut Sim, sui: &mut StrokeUi) {
    let period = sim.stroke.stroke.period_s();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let st = &mut sim.stroke;
        let label = if st.playing { "⏸ Pause" } else { "▶ Play" };
        if ui.button(label).on_hover_text("Space").clicked() {
            st.playing = !st.playing;
        }
        if ui.button("⏮").on_hover_text("Back to the start of the cycle").clicked() {
            st.phase = 0.0;
            sim.dirty = true;
        }
        let st = &mut sim.stroke;
        for (v, name) in [(1.0, "1×"), (0.5, "0.5×"), (0.25, "0.25×")] {
            if ui.selectable_label(st.slow_motion == v, name).clicked() {
                st.slow_motion = v;
            }
        }
        ui.checkbox(&mut st.looping, "Loop");
        ui.separator();
        ui.label(
            RichText::new(format!("{:>3.0}% · {:.2} s of {:.2} s", st.phase * 100.0, st.phase * period, period))
                .monospace(),
        );
        ui.separator();

        // Keyframe controls.
        let on_key = st.stroke.keyframe_at(st.phase, 1e-4);
        let n = st.stroke.keyframes.len();
        if ui.small_button("< Key").on_hover_text("Previous keyframe").clicked() {
            let prev = st.stroke.keyframes.iter().rev().find(|k| k.phase < st.phase - 1e-4).or(st.stroke.keyframes.last());
            if let Some(k) = prev {
                st.phase = k.phase;
                st.playing = false;
                sim.dirty = true;
            }
        }
        let st = &mut sim.stroke;
        if ui.small_button("Key >").on_hover_text("Next keyframe").clicked() {
            let next = st.stroke.keyframes.iter().find(|k| k.phase > st.phase + 1e-4).or(st.stroke.keyframes.first());
            if let Some(k) = next {
                st.phase = k.phase;
                st.playing = false;
                sim.dirty = true;
            }
        }
        let st = &mut sim.stroke;
        match on_key {
            Some(i) => {
                ui.label(RichText::new(format!("Keyframe {}/{n}", i + 1)).color(ACCENT));
                if ui
                    .add_enabled(n > 1, egui::Button::new("Delete").small())
                    .on_hover_text("Remove this keyframe; the motion blends past it")
                    .clicked()
                {
                    st.stroke.remove_keyframe(i);
                    st.touch();
                    sim.dirty = true;
                }
            }
            None => {
                if ui
                    .small_button("+ Add keyframe here")
                    .on_hover_text("Freeze the pose at the playhead as a keyframe. Moving a joint slider here does the same.")
                    .clicked()
                {
                    let (p, a) = st.pose_at_playhead();
                    st.stroke.set_keyframe(st.phase, p, a);
                    st.playing = false;
                    st.touch();
                    sim.dirty = true;
                }
            }
        }
        if sim.stroke.is_computing() {
            ui.separator();
            ui.add(egui::Spinner::new().size(12.0));
            ui.label(RichText::new("computing cycle…").weak().small());
        }
    });

    cycle_chart(ui, sim, sui);
}

/// Drag and propulsion through the cycle, with keyframe markers and the playhead.
fn cycle_chart(ui: &mut Ui, sim: &mut Sim, sui: &mut StrokeUi) {
    let width = ui.available_width();
    let height = (ui.available_height() - 4.0).max(80.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click_and_drag());
    let keys_h = 16.0;
    let plot = egui::Rect::from_min_max(
        rect.min + egui::vec2(44.0, 6.0),
        rect.max - egui::vec2(if sim.stroke.options.free_speed { 44.0 } else { 10.0 }, keys_h + 14.0),
    );
    let p = ui.painter_at(rect);
    p.rect_filled(plot, 4.0, Color32::from_black_alpha(60));

    let st = &sim.stroke;
    let cycle = st.cycle.as_ref();
    let reference = st.reference.as_ref();
    let mut fmax: f32 = 20.0;
    for c in cycle.into_iter().chain(reference.map(|r| &r.cycle)) {
        for pt in &c.points {
            fmax = fmax.max(pt.resistive_n).max(pt.propulsion_n);
        }
    }
    let mut fmin: f32 = 0.0;
    for c in cycle.into_iter().chain(reference.map(|r| &r.cycle)) {
        for pt in &c.points {
            fmin = fmin.min(pt.net_drag_n);
        }
    }
    let step = nice_step((fmax - fmin) * 1.05 / 4.0);
    let fmax = step * (fmax * 1.05 / step).ceil().max(1.0);
    let fmin = if fmin < 0.0 { -step * (-fmin * 1.05 / step).ceil() } else { 0.0 };
    let x_of = |ph: f32| plot.left() + ph * plot.width();
    let y_of = |f: f32| plot.bottom() - (f - fmin) / (fmax - fmin) * plot.height();
    let grid = Color32::from_white_alpha(22);
    let small = egui::FontId::proportional(10.0);
    let mut f = fmin;
    while f <= fmax + 1e-3 {
        let y = y_of(f);
        p.line_segment([egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)], (if f == 0.0 { 1.5 } else { 1.0 }, grid));
        p.text(egui::pos2(plot.left() - 4.0, y), egui::Align2::RIGHT_CENTER, format!("{f:.0}"), small.clone(), Color32::GRAY);
        f += step;
    }
    for k in 0..=4 {
        let ph = k as f32 / 4.0;
        let x = x_of(ph);
        p.line_segment([egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())], (1.0, grid));
        p.text(egui::pos2(x, plot.bottom() + 2.0), egui::Align2::CENTER_TOP, format!("{:.0}%", ph * 100.0), small.clone(), Color32::GRAY);
    }
    p.text(rect.left_top() + egui::vec2(2.0, 2.0), egui::Align2::LEFT_TOP, "N", small.clone(), Color32::GRAY);

    let closed = |c: &CycleReport, val: &dyn Fn(&hydro_core::CyclePoint) -> f32| -> Vec<egui::Pos2> {
        let mut v: Vec<egui::Pos2> = c.points.iter().map(|pt| egui::pos2(x_of(pt.phase), y_of(val(pt)))).collect();
        if let Some(first) = c.points.first() {
            v.push(egui::pos2(x_of(1.0), y_of(val(first))));
        }
        v
    };
    if let Some(r) = reference {
        p.line(closed(&r.cycle, &|pt| pt.net_drag_n), egui::Stroke::new(1.5, Color32::from_white_alpha(120)));
    }
    if let Some(c) = cycle {
        p.line(closed(c, &|pt| pt.resistive_n), egui::Stroke::new(1.4, RESIST_C));
        p.line(closed(c, &|pt| pt.propulsion_n), egui::Stroke::new(1.4, THRUST_C));
        p.line(closed(c, &|pt| pt.net_drag_n), egui::Stroke::new(2.4, ACCENT));
        // Free speed on its own axis at the right.
        if st.options.free_speed && c.max_speed_mps > 0.0 {
            let (vmin, vmax) = ((c.min_speed_mps - 0.05).max(0.0), c.max_speed_mps + 0.05);
            let yv = |v: f32| plot.bottom() - (v - vmin) / (vmax - vmin).max(1e-3) * plot.height();
            let mut pts: Vec<egui::Pos2> = c.points.iter().map(|pt| egui::pos2(x_of(pt.phase), yv(pt.speed_mps))).collect();
            if let Some(first) = c.points.first() {
                pts.push(egui::pos2(x_of(1.0), yv(first.speed_mps)));
            }
            p.line(pts, egui::Stroke::new(1.6, SPEED_C));
            for v in [vmin, vmax] {
                p.text(egui::pos2(plot.right() + 4.0, yv(v)), egui::Align2::LEFT_CENTER, format!("{v:.2}"), small.clone(), SPEED_C);
            }
            p.text(egui::pos2(rect.right() - 2.0, rect.top() + 2.0), egui::Align2::RIGHT_TOP, "m/s", small.clone(), SPEED_C);
        }
        // Peak drag marker.
        p.circle_stroke(egui::pos2(x_of(c.peak_resistive_phase), y_of(c.peak_resistive_n)), 4.0, (1.5, RESIST_C));
    }

    // Keyframe markers (click to select, drag to move).
    let keys_rect = egui::Rect::from_min_max(egui::pos2(plot.left(), plot.bottom() + 14.0), egui::pos2(plot.right(), plot.bottom() + 14.0 + keys_h));
    let phase_at = |x: f32| ((x - plot.left()) / plot.width()).clamp(0.0, 0.9999);
    let mut select: Option<f32> = None;
    let mut moved: Option<(usize, f32)> = None;
    let on_key = st.stroke.keyframe_at(st.phase, 1e-4);
    for (i, k) in st.stroke.keyframes.iter().enumerate() {
        let c = egui::pos2(x_of(k.phase), keys_rect.center().y);
        let hit = egui::Rect::from_center_size(c, egui::vec2(12.0, keys_h));
        let r = ui.interact(hit, ui.id().with(("kf", i)), egui::Sense::click_and_drag());
        let active = on_key == Some(i) || sui.dragging == Some(i);
        let size = if active || r.hovered() { 6.0 } else { 4.5 };
        let col = if active { Color32::from_rgb(255, 230, 90) } else { Color32::from_white_alpha(200) };
        let pts = vec![c + egui::vec2(0.0, -size), c + egui::vec2(size, 0.0), c + egui::vec2(0.0, size), c + egui::vec2(-size, 0.0)];
        p.add(egui::Shape::convex_polygon(pts, col, egui::Stroke::NONE));
        let r = r.on_hover_text(format!("Keyframe at {:.0}% · drag to move", k.phase * 100.0));
        if r.clicked() {
            select = Some(k.phase);
        }
        if r.drag_started() {
            sui.dragging = Some(i);
        }
        if r.dragged() {
            if let Some(pos) = r.interact_pointer_pos() {
                moved = Some((i, phase_at(pos.x)));
            }
        }
        if r.drag_stopped() {
            sui.dragging = None;
        }
    }

    // Playhead.
    let x = x_of(st.phase);
    p.line_segment([egui::pos2(x, plot.top()), egui::pos2(x, keys_rect.bottom())], (1.5, Color32::WHITE));
    if let Some(pt) = cycle.and_then(|c| c.at(st.phase)) {
        p.circle_filled(egui::pos2(x, y_of(pt.net_drag_n)), 3.5, ACCENT);
        p.circle_filled(egui::pos2(x, y_of(pt.resistive_n)), 3.0, RESIST_C);
        p.circle_filled(egui::pos2(x, y_of(pt.propulsion_n)), 3.0, THRUST_C);
    }

    // Legend.
    let lx = plot.right() - 150.0;
    let mut ly = plot.top() + 4.0;
    let mut legend: Vec<(String, Color32)> =
        vec![("net drag".into(), ACCENT), ("drag".into(), RESIST_C), ("propulsion".into(), THRUST_C)];
    if st.options.free_speed {
        legend.push(("speed".into(), SPEED_C));
    }
    if let Some(r) = reference {
        legend.push((format!("reference: {} (net)", r.name), Color32::from_white_alpha(150)));
    }
    for (name, c) in legend {
        p.text(egui::pos2(lx, ly), egui::Align2::LEFT_TOP, format!("— {name}"), small.clone(), c);
        ly += 12.0;
    }

    // Apply interactions.
    let st = &mut sim.stroke;
    if let Some((i, ph)) = moved {
        let j = st.stroke.move_keyframe(i, ph);
        sui.dragging = Some(j);
        st.phase = st.stroke.keyframes[j].phase;
        st.playing = false;
        st.touch();
        sim.dirty = true;
    } else if let Some(ph) = select {
        st.phase = ph;
        st.playing = false;
        sim.dirty = true;
    } else if sui.dragging.is_none() && (resp.dragged() || resp.clicked()) {
        if let Some(pos) = resp.interact_pointer_pos() {
            if pos.y < keys_rect.top() {
                // Scrub; snap to a keyframe when close.
                let mut ph = phase_at(pos.x);
                let snap = 5.0 / plot.width();
                if let Some(i) = st.stroke.keyframe_at(ph, snap) {
                    ph = st.stroke.keyframes[i].phase;
                }
                st.phase = ph;
                st.playing = false;
                sim.dirty = true;
            }
        }
    }
}

/// Right panel in stroke mode: forces at the playhead and through the cycle.
pub fn stroke_totals(ui: &mut Ui, sim: &Sim) {
    let r = &sim.report;
    ui.label(RichText::new("AT THE PLAYHEAD").small().strong().color(Color32::GRAY));
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{:.0} N", r.drag_n)).size(30.0).strong().color(Color32::WHITE))
            .on_hover_text("Net drag: drag minus propulsion. Negative means the swimmer is being pushed forward.");
        ui.vertical(|ui| {
            ui.label(format!("net drag at {:.2} m/s", r.speed_mps));
            ui.label(RichText::new(format!("{:.0} N drag · {:.0} N propulsion", r.resistive_n, r.propulsion_n)).weak());
        });
    });
    let total = (r.resistive_n + r.propulsion_n).max(1e-6);
    let bar_w = ui.available_width().min(330.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(bar_w, 12.0), egui::Sense::hover());
    let p = ui.painter();
    let wd = r.resistive_n / total * rect.width();
    p.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(wd, rect.height())), 2.0, RESIST_C);
    p.rect_filled(
        egui::Rect::from_min_size(rect.min + egui::vec2(wd, 0.0), egui::vec2(rect.width() - wd, rect.height())),
        2.0,
        THRUST_C,
    );

    ui.add_space(6.0);
    ui.label(RichText::new("THROUGH THE CYCLE").small().strong().color(Color32::GRAY));
    let Some(c) = &sim.stroke.cycle else {
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(12.0));
            ui.label(RichText::new("computing…").weak());
        });
        return;
    };
    let reference = sim.stroke.reference.as_ref().map(|r| &r.cycle);
    let delta = |v: f32, base: Option<f32>| -> String {
        base.map_or(String::new(), |b| {
            let d = v - b;
            if d.abs() < 0.05 { "  (same)".into() } else { format!("  ({d:+.1})") }
        })
    };
    egui::Grid::new("cycle_totals").num_columns(2).spacing([16.0, 2.0]).show(ui, |ui| {
        let row = |ui: &mut Ui, color: Color32, name: &str, v: String, tip: &str| {
            ui.label(RichText::new(name).color(color)).on_hover_text(tip);
            ui.label(v);
            ui.end_row();
        };
        let gray = Color32::GRAY;
        row(ui, RESIST_C, "■ Mean drag", format!("{:.1} N{}", c.mean_resistive_n, delta(c.mean_resistive_n, reference.map(|r| r.mean_resistive_n))), "Cycle average of every force that slows the swimmer (active drag)");
        row(ui, THRUST_C, "■ Mean propulsion", format!("{:.1} N{}", c.mean_propulsion_n, delta(c.mean_propulsion_n, reference.map(|r| r.mean_propulsion_n))), "Cycle average of every force that pushes the swimmer forward");
        let net = c.mean_net_forward_n;
        let verdict = if net.abs() < 0.1 * c.mean_resistive_n.max(1.0) {
            "balanced"
        } else if net > 0.0 {
            "speeding up"
        } else {
            "slowing down"
        };
        row(ui, ACCENT, "■ Net forward", format!("{net:+.1} N · {verdict}"), "Propulsion minus drag, averaged. At a steady speed this is about zero; free-speed mode finds the speed where it is.");
        row(ui, gray, "Peak drag", format!("{:.0} N at {:.0}%", c.peak_resistive_n, c.peak_resistive_phase * 100.0), "Largest drag in the cycle and where it happens (circled on the chart)");
        row(ui, gray, "Recovery + breathing", format!("{:.1} N", c.recovery_drag_n), "Average drag from arms while they are not pulling, plus the head");
        if sim.stroke.options.free_speed {
            row(ui, SPEED_C, "Mean speed", format!("{:.2} m/s{}", c.mean_speed_mps, delta(c.mean_speed_mps, reference.map(|r| r.mean_speed_mps))), "Average speed once the cycle repeats");
            row(ui, SPEED_C, "Speed range", format!("{:.2}–{:.2} m/s", c.min_speed_mps, c.max_speed_mps), "Slowest and fastest moment inside the cycle");
        }
        row(ui, gray, "Propulsive power", format!("{:.0} W", c.propulsive_power_w), "Average of propulsion × speed");
        row(ui, gray, "Side force (mean)", format!("{:+.1} N", c.mean_side_n), "Zero for symmetric strokes; breathing to one side makes some");
    });
    if let Some(r) = &sim.stroke.reference {
        ui.label(RichText::new(format!("(±) compared with \"{}\"", r.name)).small().weak());
    }
}

/// Right panel in stroke mode: per-segment net drag (positive) or propulsion (negative).
pub fn stroke_segments(ui: &mut Ui, sim: &Sim, sui: &mut StrokeUi, hover: &mut Option<usize>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("BODY PARTS").small().strong().color(Color32::GRAY));
        ui.selectable_value(&mut sui.segments_cycle_mean, true, "Cycle average");
        ui.selectable_value(&mut sui.segments_cycle_mean, false, "At playhead");
    });
    let values: [f32; SEGMENT_COUNT] = match (&sim.stroke.cycle, sui.segments_cycle_mean) {
        (Some(c), true) => c.segment_mean,
        _ => std::array::from_fn(|i| sim.report.segments[i].drag()),
    };
    let mut order: Vec<usize> = (0..SEGMENT_COUNT).collect();
    order.sort_by(|&a, &b| values[b].total_cmp(&values[a]));
    let max = values.iter().map(|v| v.abs()).fold(1e-6, f32::max);
    let width = ui.available_width().min(340.0);
    for i in order {
        let v = values[i];
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 18.0), egui::Sense::hover());
        let p = ui.painter_at(rect);
        if resp.hovered() {
            p.rect_filled(rect, 3.0, Color32::from_white_alpha(18));
            *hover = Some(i);
        }
        p.text(rect.left_center() + egui::vec2(4.0, 0.0), egui::Align2::LEFT_CENTER, SEGMENTS[i].label, egui::FontId::proportional(12.5), Color32::LIGHT_GRAY);
        let bar = egui::Rect::from_min_max(egui::pos2(rect.left() + 92.0, rect.top() + 3.0), egui::pos2(rect.right() - 92.0, rect.bottom() - 3.0));
        let w = v.abs() / max * bar.width();
        let color = if v < 0.0 { thrust_color32(0.4 + 0.6 * v.abs() / max) } else { heat_color32(0.4 + 0.6 * v / max) };
        p.rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(w, bar.height())), 1.5, color);
        let txt = if v < 0.0 { format!("{:5.1} N push", -v) } else { format!("{v:5.1} N drag") };
        p.text(rect.right_center() - egui::vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, txt, egui::FontId::monospace(11.5), Color32::WHITE);
    }
    ui.label(RichText::new("Purple bars push the swimmer forward; warm bars hold them back.").small().weak());
}
