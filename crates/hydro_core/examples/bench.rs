//! `cargo run -p hydro_core --release --example bench`: time the drag solver.
use hydro_core::*;
use std::time::Instant;

fn main() {
    let model = BodyModel::new(BodyParams::default());
    for p in presets() {
        let state = solve(&model, &p.pose, &p.attitude);
        let mut solver = DragSolver::new();
        let n = 200;
        let t = Instant::now();
        for _ in 0..n {
            solver.prepare(&model, &state);
        }
        let prep = t.elapsed().as_secs_f64() * 1e3 / n as f64;
        let t = Instant::now();
        let mut r = None;
        for _ in 0..n {
            r = Some(solver.forces(&FlowParams::default(), None));
        }
        let force = t.elapsed().as_secs_f64() * 1e3 / n as f64;
        let r = r.unwrap();
        println!("{:28} prepare {prep:.2} ms  forces {force:.2} ms  drag {:.1} N", p.name, r.drag_n);
    }
}
