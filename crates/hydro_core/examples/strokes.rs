//! `cargo run -p hydro_core --release --example strokes [json]`
//!
//! Prints the cycle analysis of every built-in stroke. With `json`, writes
//! joint positions through each cycle instead (for the landing page demo and
//! for checking the motion by eye).
use hydro_core::*;
use serde_json::json;

fn main() {
    let model = BodyModel::new(BodyParams::default());
    let as_json = std::env::args().any(|a| a == "json");
    if as_json {
        let strokes: Vec<_> = stroke_presets()
            .iter()
            .map(|st| {
                let n = 32;
                let frames: Vec<_> = (0..n)
                    .map(|k| {
                        let f = st.frame(k as f32 / n as f32);
                        let s = solve_rotations(&model, &f.joints, &f.attitude);
                        let r2 = |x: f32| (x as f64 * 100.0).round() / 100.0;
                        let r3 = |v: glam::Vec3| [r2(v.x), r2(v.y), r2(v.z)];
                        let joints: Vec<_> = (0..SEGMENT_COUNT).map(|i| r3(s.joint(i))).collect();
                        // Distal end of every segment (hands, feet, head top).
                        let ends: Vec<_> = (0..SEGMENT_COUNT)
                            .map(|i| r3(s.to_world(i, model.shapes[i].axis * model.shapes[i].length)))
                            .collect();
                        json!({ "joints": joints, "ends": ends })
                    })
                    .collect();
                let cycle = analyze_cycle(&model, st, &FlowParams::with_speed(st.speed_mps), &CycleOptions { samples: n, ..Default::default() });
                let r1 = |x: f32| (x as f64 * 10.0).round() / 10.0;
                json!({
                    "name": st.name,
                    "description": st.description,
                    "rate_cpm": st.rate_cpm,
                    "speed_mps": st.speed_mps,
                    "supine": st.supine,
                    "frames": frames,
                    "drag_n": cycle.points.iter().map(|p| r1(p.resistive_n)).collect::<Vec<_>>(),
                    "propulsion_n": cycle.points.iter().map(|p| r1(p.propulsion_n)).collect::<Vec<_>>(),
                    "net_drag_n": cycle.points.iter().map(|p| r1(p.net_drag_n)).collect::<Vec<_>>(),
                    "mean_drag_n": r1(cycle.mean_resistive_n),
                    "mean_propulsion_n": r1(cycle.mean_propulsion_n),
                })
            })
            .collect();
        let parents: Vec<_> = SEGMENTS.iter().map(|d| d.parent.map_or(-1, |p| p as i64)).collect();
        let out = json!({
            "generated_by": "cargo run -p hydro_core --release --example strokes -- json",
            "axes": "world: +x swim direction, +y up (surface at 0), +z swimmer's right",
            "parents": parents,
            "segments": SEGMENTS.iter().map(|d| d.key).collect::<Vec<_>>(),
            "strokes": strokes,
        });
        println!("{}", serde_json::to_string(&out).unwrap());
        return;
    }
    for st in stroke_presets() {
        let flow = FlowParams::with_speed(st.speed_mps);
        let t = std::time::Instant::now();
        let fixed = analyze_cycle(&model, &st, &flow, &CycleOptions::default());
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let free = analyze_cycle(&model, &st, &flow, &CycleOptions { free_speed: true, ..Default::default() });
        println!(
            "{:26} {:>4.0}/min {:.2} m/s | resistive {:5.1} N  propulsion {:5.1} N  net fwd {:+6.1} N  side {:+5.1}  peak {:5.1} N @ {:.2}  recovery {:4.1} N | free speed {:.2} m/s ({:.2}–{:.2}) | {:.0} ms",
            st.name, st.rate_cpm, st.speed_mps, fixed.mean_resistive_n, fixed.mean_propulsion_n, fixed.mean_net_forward_n,
            fixed.mean_side_n, fixed.peak_resistive_n, fixed.peak_resistive_phase, fixed.recovery_drag_n,
            free.mean_speed_mps, free.min_speed_mps, free.max_speed_mps, ms
        );
    }
}
