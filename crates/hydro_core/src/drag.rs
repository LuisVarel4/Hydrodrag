//! Real-time hydrodynamic drag estimate on the posed body.
//!
//! This is an engineering model, not CFD. For every surface sample:
//!
//! * **Pressure (form) drag**: windward surface that the flow actually reaches
//!   (not hidden behind upstream body parts) gets a stagnation-type pressure
//!   `Cp = cos²θ` (Newtonian impact model); exposed leeward surface gets a wake
//!   suction `Cp = −k·cos²θ`, so blunt backs cost more than tapered ones.
//!   Exposure comes from a depth buffer along the flow direction, which models
//!   shielding (e.g. head hidden behind the arms in streamline).
//! * **Skin friction**: ITTC-57 friction line on the tangential flow, with a
//!   form factor `(1 + k)` for the viscous pressure drag of a streamlined body.
//! * **Wave drag**: near the free surface the pressure drag is amplified by a
//!   factor that peaks around hull speed (Froude ≈ 0.45) and decays
//!   exponentially with depth, so it fades out below ~0.6 m.
//!
//! The constants are calibrated so that a reference elite swimmer
//! (1.85 m, 78 kg) in tight streamline at 2.0 m/s and 0.6 m depth sees ~60 N,
//! inside the 50–80 N range reported for passive drag of elite swimmers, and
//! about 25–40 % more at the surface.

use glam::Vec3;

use crate::body::{BodyModel, SAMPLES_PER_SEGMENT};
use crate::kinematics::BodyState;
use crate::skeleton::SEGMENT_COUNT;

/// Wake suction on exposed leeward surface, relative to windward impact pressure.
pub const BASE_SUCTION: f32 = 0.5;
/// Global scale on the impact/suction pressure model.
pub const PRESSURE_SCALE: f32 = 1.3;
/// Viscous form factor `k` applied on top of flat-plate friction.
pub const FORM_FACTOR: f32 = 0.6;
/// Peak amplification of pressure drag right at the surface.
pub const WAVE_MAX: f32 = 1.1;
pub const WAVE_PEAK_FROUDE: f32 = 0.45;
pub const WAVE_FROUDE_WIDTH: f32 = 0.4;
/// e-folding depth of wave drag (m).
pub const WAVE_DECAY_DEPTH: f32 = 0.2;
/// Shadow buffer cell size (m).
pub const SHADOW_CELL: f32 = 0.01;

#[derive(Clone, Copy, Debug)]
pub struct FlowParams {
    /// Swimming speed (m/s) along world +X.
    pub speed_mps: f32,
    pub water_density: f32,
    pub kinematic_viscosity: f32,
    pub gravity: f32,
}

impl Default for FlowParams {
    fn default() -> Self {
        // Pool water at ~27 °C.
        Self { speed_mps: 2.0, water_density: 997.0, kinematic_viscosity: 0.85e-6, gravity: 9.81 }
    }
}

impl FlowParams {
    pub fn with_speed(speed_mps: f32) -> Self {
        Self { speed_mps, ..Default::default() }
    }
}

/// Force of the water on one segment (world frame, N), split by mechanism.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SegmentForces {
    pub pressure: Vec3,
    pub friction: Vec3,
    pub wave: Vec3,
}

impl SegmentForces {
    pub fn total(&self) -> Vec3 {
        self.pressure + self.friction + self.wave
    }
    /// Retarding component (N), positive when it slows the swimmer.
    pub fn drag(&self) -> f32 {
        -self.total().x
    }
}

#[derive(Clone, Debug, Default)]
pub struct DragReport {
    pub speed_mps: f32,
    pub segments: [SegmentForces; SEGMENT_COUNT],
    pub total: Vec3,
    /// Retarding force (N).
    pub drag_n: f32,
    pub pressure_n: f32,
    pub friction_n: f32,
    pub wave_n: f32,
    /// Vertical force, + up (N).
    pub lift_n: f32,
    /// Sideways force, + toward world +Z (N).
    pub side_n: f32,
    /// Moment about the volume centre around world Z, + raises the head (N·m).
    pub pitch_moment_nm: f32,
    /// Area the flow sees head-on (m²).
    pub frontal_area_m2: f32,
    pub wetted_area_m2: f32,
    pub reynolds: f32,
    pub froude: f32,
    /// ½ρV² at the swimming speed (Pa).
    pub dynamic_pressure: f32,
    /// Power needed to overcome the drag at this speed (W).
    pub power_w: f32,
    /// Per-sample local drag stress divided by ½ρV² (dimensionless), NaN where dry.
    pub sample_heat: Vec<f32>,
}

impl DragReport {
    /// Effective drag area `Cd·A` (m²).
    pub fn drag_area_m2(&self) -> f32 {
        if self.dynamic_pressure > 0.0 { self.drag_n / self.dynamic_pressure } else { 0.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wet {
    Dry,
    Interior,
    Wet,
}

/// Reusable scratch buffers so that per-frame solves do not allocate.
#[derive(Default)]
pub struct DragSolver {
    pos: Vec<Vec3>,
    nrm: Vec<Vec3>,
    area: Vec<f32>,
    wet: Vec<Wet>,
    zmin: Vec<f32>,
    zmax: Vec<f32>,
    exposure: Vec<f32>,
    body_len: f32,
    center: Vec3,
}

pub fn ittc_friction_coefficient(reynolds: f32) -> f32 {
    let re = reynolds.max(1e5);
    0.075 / (re.log10() - 2.0).powi(2)
}

pub fn wave_factor(froude: f32) -> f32 {
    if froude <= 0.0 {
        return 0.0;
    }
    let x = (froude / WAVE_PEAK_FROUDE).ln() / WAVE_FROUDE_WIDTH;
    WAVE_MAX * (-x * x).exp()
}

impl DragSolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn solve(&mut self, model: &BodyModel, state: &BodyState, flow: &FlowParams) -> DragReport {
        self.prepare(model, state);
        self.forces(flow, None)
    }

    /// `sample_velocity`: optional extra velocity of every surface sample
    /// relative to the swimmer's centre (from animation), world frame.
    pub fn solve_with_motion(
        &mut self,
        model: &BodyModel,
        state: &BodyState,
        flow: &FlowParams,
        sample_velocity: Option<&[Vec3]>,
    ) -> DragReport {
        self.prepare(model, state);
        self.forces(flow, sample_velocity)
    }

    /// Geometry pass (speed independent): world samples, wetness, shielding.
    pub fn prepare(&mut self, model: &BodyModel, state: &BodyState) {
        let n = model.sample_count();
        self.pos.resize(n, Vec3::ZERO);
        self.nrm.resize(n, Vec3::ZERO);
        self.area.resize(n, 0.0);
        self.wet.resize(n, Wet::Dry);

        // 1. Surface samples in world space.
        for s in 0..SEGMENT_COUNT {
            let t = &model.surfaces[s];
            let rot = state.seg_rot[s];
            for k in 0..SAMPLES_PER_SEGMENT {
                let i = s * SAMPLES_PER_SEGMENT + k;
                self.pos[i] = state.seg_pos[s] + rot * t.positions[k];
                self.nrm[i] = rot * t.normals[k];
                self.area[i] = t.areas[k];
            }
        }

        // 2. Which samples touch water: below the surface and not inside another segment.
        let spheres: [(Vec3, f32); SEGMENT_COUNT] = std::array::from_fn(|s| {
            let r = model.shapes[s].bounding_radius();
            (state.to_world(s, model.centroids[s]), r * r)
        });
        let inv_rot: [_; SEGMENT_COUNT] = std::array::from_fn(|s| state.seg_rot[s].inverse());
        let (mut xmin, mut xmax) = (f32::MAX, f32::MIN);
        for i in 0..n {
            let p = self.pos[i];
            let own = i / SAMPLES_PER_SEGMENT;
            self.wet[i] = if p.y > 0.0 {
                Wet::Dry
            } else if (0..SEGMENT_COUNT).any(|j| {
                j != own
                    && (p - spheres[j].0).length_squared() < spheres[j].1
                    && model.shapes[j].contains_local(inv_rot[j] * (p - state.seg_pos[j]), 0.97)
            }) {
                Wet::Interior
            } else {
                xmin = xmin.min(p.x);
                xmax = xmax.max(p.x);
                Wet::Wet
            };
        }

        self.body_len = if xmax > xmin { (xmax - xmin).max(0.3) } else { 0.3 };
        self.center = state.center;
        self.exposure.clear();
        self.exposure.resize(n, 0.0);

        // 3. Shadow buffers along the mean flow direction (−X): grid on the YZ plane.
        let flow_dir = Vec3::NEG_X;
        let (mut y0, mut y1, mut z0, mut z1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for i in 0..n {
            if self.wet[i] == Wet::Wet {
                let p = self.pos[i];
                y0 = y0.min(p.y);
                y1 = y1.max(p.y);
                z0 = z0.min(p.z);
                z1 = z1.max(p.z);
            }
        }
        if y0 > y1 {
            return; // nothing in the water
        }
        const MAX_CELLS: f32 = 400.0;
        let cell = SHADOW_CELL.max((y1 - y0).max(z1 - z0) / MAX_CELLS);
        let pad = 8;
        let ny = ((y1 - y0) / cell) as usize + 1 + 2 * pad;
        let nz = ((z1 - z0) / cell) as usize + 1 + 2 * pad;
        self.zmin.clear();
        self.zmin.resize(ny * nz, f32::INFINITY);
        self.zmax.clear();
        self.zmax.resize(ny * nz, f32::NEG_INFINITY);
        // Continuous cell coordinates; cell index = floor.
        let to_grid = |p: Vec3| -> (f32, f32) {
            ((p.y - y0) / cell + pad as f32, (p.z - z0) / cell + pad as f32)
        };
        let cell_index = |p: Vec3| -> usize {
            let (gy, gz) = to_grid(p);
            (gy as usize).min(ny - 1) * nz + (gz as usize).min(nz - 1)
        };

        // Rasterize every surface triangle that is (partly) in the water into a
        // front (windward) or back (leeward) depth buffer, with interpolated depth.
        for s in 0..SEGMENT_COUNT {
            let base = s * SAMPLES_PER_SEGMENT;
            for tri in model.surfaces[s].indices.chunks_exact(3) {
                let [ia, ib, ic] = [base + tri[0] as usize, base + tri[1] as usize, base + tri[2] as usize];
                if self.wet[ia] == Wet::Dry && self.wet[ib] == Wet::Dry && self.wet[ic] == Wet::Dry {
                    continue;
                }
                let (pa, pb, pc) = (self.pos[ia], self.pos[ib], self.pos[ic]);
                let tri_n = (pb - pa).cross(pc - pa);
                let facing = tri_n.dot(flow_dir);
                if facing.abs() < 1e-12 {
                    continue;
                }
                let buf = if facing < 0.0 { &mut self.zmin } else { &mut self.zmax };
                let front = facing < 0.0;
                raster_triangle(
                    buf,
                    ny,
                    nz,
                    [to_grid(pa), to_grid(pb), to_grid(pc)],
                    [pa.dot(flow_dir), pb.dot(flow_dir), pc.dot(flow_dir)],
                    front,
                );
            }
        }
        // Fill sub-cell holes: every wet sample marks its own cell.
        for i in 0..n {
            if self.wet[i] != Wet::Wet {
                continue;
            }
            let facing = self.nrm[i].dot(flow_dir);
            let d = self.pos[i].dot(flow_dir);
            let c = cell_index(self.pos[i]);
            if facing < 0.0 {
                self.zmin[c] = self.zmin[c].min(d);
            } else if facing > 0.0 {
                self.zmax[c] = self.zmax[c].max(d);
            }
        }

        for i in 0..n {
            if self.wet[i] != Wet::Wet {
                continue;
            }
            let p = self.pos[i];
            let cidx = cell_index(p);
            let depth = p.dot(flow_dir);
            let facing = self.nrm[i].dot(flow_dir);
            // Tolerance grows on grazing surfaces, where depth changes fast across a cell.
            let slope = (1.0 - facing * facing).max(0.0).sqrt() / facing.abs().max(1e-3);
            let eps = (0.015 + 0.75 * cell * slope).min(0.12);
            let gap = if facing < 0.0 { depth - self.zmin[cidx] } else { self.zmax[cidx] - depth };
            self.exposure[i] = ((2.0 * eps - gap) / eps).clamp(0.0, 1.0);
        }
    }

    /// Force pass for the last `prepare`d geometry.
    pub fn forces(&self, flow: &FlowParams, sample_velocity: Option<&[Vec3]>) -> DragReport {
        let n = self.pos.len();
        let flow_dir = Vec3::NEG_X;
        let speed = flow.speed_mps.max(0.0);
        let rho = flow.water_density;
        let q_ref = 0.5 * rho * speed * speed;
        let body_len = self.body_len;
        let reynolds = speed * body_len / flow.kinematic_viscosity;
        let froude = speed / (flow.gravity * body_len).sqrt();
        let cf = ittc_friction_coefficient(reynolds) * (1.0 + FORM_FACTOR);
        let wave = wave_factor(froude);

        let mut report = DragReport {
            speed_mps: speed,
            reynolds,
            froude,
            dynamic_pressure: q_ref,
            sample_heat: vec![f32::NAN; n],
            ..Default::default()
        };

        // 4. Forces.
        let center = self.center;
        let mut moment = Vec3::ZERO;
        for i in 0..n {
            match self.wet[i] {
                Wet::Dry => continue,
                Wet::Interior => {
                    report.sample_heat[i] = 0.0;
                    continue;
                }
                Wet::Wet => {}
            }
            let p = self.pos[i];
            let nrm = self.nrm[i];
            let area = self.area[i];
            report.wetted_area_m2 += area;

            let body_vel = Vec3::X * speed + sample_velocity.map_or(Vec3::ZERO, |v| v[i]);
            let v_rel = -body_vel;
            let vmag = v_rel.length();
            if vmag < 1e-6 || area <= 0.0 {
                report.sample_heat[i] = 0.0;
                continue;
            }
            let v_hat = v_rel / vmag;
            let q = 0.5 * rho * vmag * vmag;

            let exposure = self.exposure[i];
            let facing_mean = nrm.dot(flow_dir);

            let cos_in = -nrm.dot(v_hat);
            let cp = PRESSURE_SCALE
                * exposure
                * if cos_in > 0.0 { cos_in * cos_in } else { -BASE_SUCTION * cos_in * cos_in };
            let f_pressure = -nrm * (cp * q * area);

            let water_depth = (-p.y).max(0.0);
            let f_wave = f_pressure * (wave * (-water_depth / WAVE_DECAY_DEPTH).exp());

            let v_t = v_rel - nrm * v_rel.dot(nrm);
            let f_friction = v_t * (0.5 * rho * cf * v_t.length() * area);

            if facing_mean < 0.0 && cos_in > 0.0 {
                report.frontal_area_m2 += exposure * area * (-facing_mean);
            }

            let s = i / SAMPLES_PER_SEGMENT;
            let sf = &mut report.segments[s];
            sf.pressure += f_pressure;
            sf.wave += f_wave;
            sf.friction += f_friction;
            let f = f_pressure + f_wave + f_friction;
            moment += (p - center).cross(f);
            report.sample_heat[i] = if q_ref > 0.0 { f.dot(flow_dir) / (area * q_ref) } else { 0.0 };
        }

        for sf in &report.segments {
            report.total += sf.total();
            report.pressure_n += -sf.pressure.x;
            report.friction_n += -sf.friction.x;
            report.wave_n += -sf.wave.x;
        }
        report.drag_n = -report.total.x;
        report.lift_n = report.total.y;
        report.side_n = report.total.z;
        report.pitch_moment_nm = moment.z;
        report.power_w = report.drag_n * speed;
        report
    }

    /// Drag (total, pressure, friction, wave) at each speed for a fixed pose.
    pub fn drag_curve(
        &mut self,
        model: &BodyModel,
        state: &BodyState,
        flow: &FlowParams,
        speeds: &[f32],
    ) -> Vec<CurvePoint> {
        self.prepare(model, state);
        speeds
            .iter()
            .map(|&v| {
                let r = self.forces(&FlowParams { speed_mps: v, ..*flow }, None);
                CurvePoint {
                    speed_mps: v,
                    drag_n: r.drag_n,
                    pressure_n: r.pressure_n,
                    friction_n: r.friction_n,
                    wave_n: r.wave_n,
                }
            })
            .collect()
    }
}

/// Rasterize one triangle (grid coordinates, per-vertex depth) into a depth
/// buffer, keeping the minimum (`front`) or maximum depth per cell.
fn raster_triangle(buf: &mut [f32], ny: usize, nz: usize, v: [(f32, f32); 3], d: [f32; 3], front: bool) {
    let (ymin, ymax) = (v[0].0.min(v[1].0).min(v[2].0), v[0].0.max(v[1].0).max(v[2].0));
    let (zmin, zmax) = (v[0].1.min(v[1].1).min(v[2].1), v[0].1.max(v[1].1).max(v[2].1));
    let iy0 = (ymin.floor().max(0.0)) as usize;
    let iy1 = (ymax.ceil() as usize).min(ny - 1);
    let iz0 = (zmin.floor().max(0.0)) as usize;
    let iz1 = (zmax.ceil() as usize).min(nz - 1);
    let edge = |a: (f32, f32), b: (f32, f32), p: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let area = edge(v[0], v[1], v[2]);
    if area.abs() < 1e-9 {
        return;
    }
    let inv = 1.0 / area;
    for iy in iy0..=iy1 {
        for iz in iz0..=iz1 {
            let p = (iy as f32 + 0.5, iz as f32 + 0.5);
            let w0 = edge(v[1], v[2], p) * inv;
            let w1 = edge(v[2], v[0], p) * inv;
            let w2 = edge(v[0], v[1], p) * inv;
            if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                continue;
            }
            let depth = w0 * d[0] + w1 * d[1] + w2 * d[2];
            let c = &mut buf[iy * nz + iz];
            *c = if front { c.min(depth) } else { c.max(depth) };
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CurvePoint {
    pub speed_mps: f32,
    pub drag_n: f32,
    pub pressure_n: f32,
    pub friction_n: f32,
    pub wave_n: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::BodyParams;
    use crate::kinematics::{Attitude, solve};
    use crate::pose::{Pose, presets};
    use crate::skeleton::seg;

    fn run(pose: &Pose, att: Attitude, speed: f32) -> DragReport {
        let m = BodyModel::new(BodyParams::default());
        let s = solve(&m, pose, &att);
        DragSolver::new().solve(&m, &s, &FlowParams::with_speed(speed))
    }

    fn preset(name: &str) -> (Pose, Attitude) {
        let p = presets().into_iter().find(|p| p.name == name).unwrap();
        (p.pose, p.attitude)
    }

    #[test]
    fn print_reference_numbers() {
        let m = BodyModel::new(BodyParams::default());
        let (p0, a0) = preset("Tight streamline");
        let st = solve(&m, &p0, &a0);
        let mut solver = DragSolver::new();
        let t = std::time::Instant::now();
        for _ in 0..50 {
            std::hint::black_box(solver.solve(&m, &st, &FlowParams::default()));
        }
        println!("solve: {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / 50.0);
        for p in presets() {
            let r = run(&p.pose, p.attitude, 2.0);
            println!(
                "{:28} drag {:6.1} N  (press {:5.1} fric {:5.1} wave {:5.1})  A {:.3} m²  wet {:.2} m²  lift {:6.1}",
                p.name, r.drag_n, r.pressure_n, r.friction_n, r.wave_n, r.frontal_area_m2, r.wetted_area_m2, r.lift_n
            );
        }
    }

    #[test]
    fn streamline_drag_is_in_literature_range() {
        let (p, a) = preset("Tight streamline");
        let r = run(&p, a, 2.0);
        assert!((50.0..80.0).contains(&r.drag_n), "streamline drag {:.1} N", r.drag_n);
        assert!(r.wave_n < 0.05 * r.drag_n, "wave drag should vanish at 0.6 m");
    }

    #[test]
    fn surface_adds_wave_drag() {
        let (p, deep) = preset("Tight streamline");
        let surf = Attitude { depth_m: 0.15, ..deep };
        let d = run(&p, deep, 2.0);
        let s = run(&p, surf, 2.0);
        let ratio = s.drag_n / d.drag_n;
        assert!((1.15..1.6).contains(&ratio), "surface/deep ratio {ratio:.2}");
    }

    #[test]
    fn drag_scales_roughly_with_speed_squared() {
        let (p, a) = preset("Tight streamline");
        let r1 = run(&p, a, 1.0);
        let r2 = run(&p, a, 2.0);
        let ratio = r2.drag_n / r1.drag_n;
        // Slightly below 4 because the friction coefficient falls with Re.
        assert!((3.5..4.1).contains(&ratio), "ratio {ratio:.2}");
    }

    #[test]
    fn poses_rank_as_expected() {
        let d = |name: &str| {
            let (p, a) = preset(name);
            run(&p, a, 2.0).drag_n
        };
        let tight = d("Tight streamline");
        let head_up = d("Streamline, head up");
        let loose = d("Loose streamline");
        let knees = d("Streamline, knees bent");
        let t_pose = d("T-pose");
        assert!(tight < head_up, "head up {head_up} vs tight {tight}");
        assert!(tight < loose, "loose {loose} vs tight {tight}");
        assert!(tight < knees, "knees {knees} vs tight {tight}");
        assert!(loose < t_pose, "t-pose {t_pose} vs loose {loose}");
    }

    #[test]
    fn symmetric_pose_has_no_side_force() {
        let (p, a) = preset("Tight streamline");
        let r = run(&p, a, 2.0);
        assert!(r.side_n.abs() < 0.02 * r.drag_n, "side {:.2} N", r.side_n);
    }

    #[test]
    fn shielding_hides_the_head_in_streamline() {
        let (p, a) = preset("Tight streamline");
        let tight = run(&p, a, 2.0);
        let (p2, a2) = preset("Streamline, head up");
        let up = run(&p2, a2, 2.0);
        let head = |r: &DragReport| r.segments[seg::HEAD].pressure.x.abs();
        assert!(head(&tight) < head(&up), "head pressure {} vs {}", head(&tight), head(&up));
    }

    #[test]
    fn cylinder_like_arm_crossflow_matches_textbook_order() {
        // An arm held straight down (T-pose rotated) in crossflow: Cd·D·L should be
        // within a factor of ~2 of the textbook 1.1 for a cylinder.
        let m = BodyModel::new(BodyParams::default());
        let mut pose = Pose::default();
        pose.set_both(seg::UPPER_ARM_L, [90.0, 0.0, 0.0]); // arms point at the floor
        let s = solve(&m, &pose, &Attitude::default());
        let r = DragSolver::new().solve(&m, &s, &FlowParams::with_speed(1.0));
        let arm = r.segments[seg::FOREARM_L].pressure.x.abs();
        let sh = &m.shapes[seg::FOREARM_L];
        let textbook = 1.1 * r.dynamic_pressure * 2.0 * sh.b * sh.length * 0.9;
        let ratio = arm / textbook;
        assert!((0.4..2.0).contains(&ratio), "forearm crossflow ratio {ratio:.2}");
    }

    #[test]
    fn no_speed_no_drag() {
        let (p, a) = preset("Tight streamline");
        let r = run(&p, a, 0.0);
        assert!(r.drag_n.abs() < 1e-6);
    }
}
