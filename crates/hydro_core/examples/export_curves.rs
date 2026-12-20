//! `cargo run -p hydro_core --release --example export_curves > landing/src/data/drag-curves.json`
//!
//! Writes drag-vs-speed curves for every preset, so the landing page shows real
//! model output instead of hand-typed numbers.
use hydro_core::*;
use serde_json::json;

fn main() {
    let model = BodyModel::new(BodyParams::default());
    let flow = FlowParams::default();
    // 1.0 to 2.6 m/s in 0.05 steps: covers easy glide to sprint start speed.
    let speeds: Vec<f32> = (0..=32).map(|i| 1.0 + i as f32 * 0.05).collect();
    let round = |x: f32| (x as f64 * 10.0).round() / 10.0;

    let presets: Vec<_> = presets()
        .into_iter()
        .map(|p| {
            let state = solve(&model, &p.pose, &p.attitude);
            let curve = DragSolver::new().drag_curve(&model, &state, &flow, &speeds);
            json!({
                "name": p.name,
                "description": p.description,
                "depth_m": round(p.attitude.depth_m),
                "drag_n": curve.iter().map(|c| round(c.drag_n)).collect::<Vec<_>>(),
                "pressure_n": curve.iter().map(|c| round(c.pressure_n)).collect::<Vec<_>>(),
                "friction_n": curve.iter().map(|c| round(c.friction_n)).collect::<Vec<_>>(),
                "wave_n": curve.iter().map(|c| round(c.wave_n)).collect::<Vec<_>>(),
            })
        })
        .collect();

    let out = json!({
        "generated_by": "cargo run -p hydro_core --release --example export_curves",
        "body": { "height_m": (model.params.height_m as f64 * 100.0).round() / 100.0, "mass_kg": round(model.params.mass_kg) },
        "speeds_mps": speeds.iter().map(|&v| (v as f64 * 100.0).round() / 100.0).collect::<Vec<_>>(),
        "presets": presets,
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
