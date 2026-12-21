//! Stroke cycles: keyframed poses through one cycle, smooth interpolation,
//! the velocity of every surface sample, and drag and propulsion through the
//! cycle (quasi-steady: each frame is solved as if the flow were steady).
//!
//! A stroke is a list of `(phase, pose, attitude)` keyframes, `phase ∈ [0, 1)`.
//! Joint angles become quaternions and are interpolated with a Catmull-Rom
//! spline built from slerps (Barry–Goldman), so the speed of every joint is
//! continuous through the keyframes and large motions such as the freestyle
//! recovery take the short way round. Attitude (pitch, roll, yaw, depth) uses
//! the same spline on plain numbers. The cycle wraps: the last keyframe blends
//! back into the first.

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::body::{BodyModel, SAMPLES_PER_SEGMENT};
use crate::drag::{DragReport, DragSolver, Dynamics, FlowParams, Prepared, SegmentMotion};
use crate::kinematics::{Attitude, BodyState, JointRotations, joint_rotations, solve_rotations};
use crate::pose::Pose;
use crate::skeleton::{SEGMENTS, SEGMENT_COUNT};

/// One key pose of a stroke cycle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    /// Position in the cycle, `0 ≤ phase < 1`.
    pub phase: f32,
    pub pose: Pose,
    #[serde(default)]
    pub attitude: Attitude,
}

/// A stroke cycle. Saved and shared as JSON, like scenarios.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stroke {
    pub name: String,
    pub description: String,
    /// Stroke rate in cycles per minute (one cycle = both arms in freestyle).
    pub rate_cpm: f32,
    /// Swimming speed (m/s), or the starting speed in free-speed mode.
    pub speed_mps: f32,
    /// Face up: adds 180° of roll to every keyframe (backstroke).
    pub supine: bool,
    pub keyframes: Vec<Keyframe>,
}

impl Default for Stroke {
    fn default() -> Self {
        Self {
            name: "Still".into(),
            description: String::new(),
            rate_cpm: 50.0,
            speed_mps: 1.8,
            supine: false,
            keyframes: vec![Keyframe { phase: 0.0, pose: Pose::default(), attitude: Attitude::default() }],
        }
    }
}

/// The interpolated body at one phase.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub joints: JointRotations,
    pub attitude: Attitude,
}

/// Rates and speeds the editor and file loader accept.
pub const RATE_RANGE: (f32, f32) = (10.0, 150.0);
pub const SPEED_RANGE: (f32, f32) = (0.0, 3.0);
/// Keyframes closer than this (in phase) are merged.
const MIN_GAP: f32 = 1e-3;

impl Stroke {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("stroke serializes")
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        let mut st: Stroke = serde_json::from_str(s)?;
        st.normalize();
        Ok(st)
    }

    /// Seconds per cycle.
    pub fn period_s(&self) -> f32 {
        60.0 / self.rate_cpm.max(1.0)
    }

    /// Clamp values, wrap phases into [0, 1), sort keyframes and merge
    /// duplicates. Always leaves at least one keyframe.
    pub fn normalize(&mut self) {
        self.rate_cpm = if self.rate_cpm.is_finite() { self.rate_cpm.clamp(RATE_RANGE.0, RATE_RANGE.1) } else { 50.0 };
        self.speed_mps =
            if self.speed_mps.is_finite() { self.speed_mps.clamp(SPEED_RANGE.0, SPEED_RANGE.1) } else { 1.5 };
        for k in &mut self.keyframes {
            k.phase = if k.phase.is_finite() { k.phase.rem_euclid(1.0) } else { 0.0 };
            if k.phase >= 1.0 {
                k.phase = 0.0;
            }
            k.pose.clamp();
            k.attitude.depth_m = k.attitude.depth_m.clamp(0.0, 1.5);
        }
        self.keyframes.sort_by(|a, b| a.phase.total_cmp(&b.phase));
        self.keyframes.dedup_by(|b, a| (b.phase - a.phase).abs() < MIN_GAP);
        if self.keyframes.len() > 1 {
            let (first, last) = (self.keyframes[0].phase, self.keyframes[self.keyframes.len() - 1].phase);
            if first + 1.0 - last < MIN_GAP {
                self.keyframes.pop();
            }
        }
        if self.keyframes.is_empty() {
            self.keyframes.push(Keyframe { phase: 0.0, pose: Pose::default(), attitude: Attitude::default() });
        }
    }

    /// Index of the keyframe at `phase` (within `tol`), if any.
    pub fn keyframe_at(&self, phase: f32, tol: f32) -> Option<usize> {
        self.keyframes.iter().position(|k| {
            let d = (k.phase - phase.rem_euclid(1.0)).abs();
            d.min(1.0 - d) <= tol
        })
    }

    /// Interpolated joint rotations and attitude at `phase` (any real number;
    /// the cycle repeats).
    pub fn frame(&self, phase: f32) -> Frame {
        let kf = &self.keyframes;
        let n = kf.len();
        let attitude = |a: Attitude| {
            if self.supine {
                Attitude { roll_deg: a.roll_deg + 180.0, ..a }
            } else {
                a
            }
        };
        if n == 0 {
            return Frame { joints: [Quat::IDENTITY; SEGMENT_COUNT], attitude: attitude(Attitude::default()) };
        }
        if n == 1 {
            return Frame { joints: joint_rotations(&kf[0].pose), attitude: attitude(kf[0].attitude) };
        }
        let phase = phase.rem_euclid(1.0);
        // Keyframe j (any integer) sits at phase[j mod n] + ⌊j / n⌋.
        let knot = |j: i64| kf[j.rem_euclid(n as i64) as usize].phase + j.div_euclid(n as i64) as f32;
        let key = |j: i64| &kf[j.rem_euclid(n as i64) as usize];
        // Last keyframe at or before `phase` (index −1 wraps to the previous cycle).
        let i1 = kf.iter().rposition(|k| k.phase <= phase).map_or(-1, |i| i as i64);
        let t = [knot(i1 - 1), knot(i1), knot(i1 + 1), knot(i1 + 2)];
        let (k0, k1, k2, k3) = (key(i1 - 1), key(i1), key(i1 + 1), key(i1 + 2));

        let joints = std::array::from_fn(|s| {
            let d = &SEGMENTS[s];
            if d.dofs.is_empty() {
                return Quat::IDENTITY;
            }
            let q = [
                d.joint_rotation(&k0.pose.angles[s]),
                d.joint_rotation(&k1.pose.angles[s]),
                d.joint_rotation(&k2.pose.angles[s]),
                d.joint_rotation(&k3.pose.angles[s]),
            ];
            catmull_rom_quat(q, t, phase)
        });
        let a = [k0.attitude, k1.attitude, k2.attitude, k3.attitude];
        let field = |f: fn(&Attitude) -> f32| catmull_rom([f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])], t, phase);
        let att = Attitude {
            pitch_deg: field(|a| a.pitch_deg),
            roll_deg: field(|a| a.roll_deg),
            yaw_deg: field(|a| a.yaw_deg),
            depth_m: field(|a| a.depth_m).max(0.0),
        };
        Frame { joints, attitude: attitude(att) }
    }

    /// Interpolated pose as joint angles (for the editor's sliders and for
    /// adding a keyframe between two others). `guess` seeds the angle search;
    /// the nearest keyframe's pose is a good one.
    pub fn pose_at(&self, phase: f32) -> (Pose, Attitude) {
        let f = self.frame(phase);
        let guess = self.nearest_keyframe(phase).map(|i| self.keyframes[i].pose.clone()).unwrap_or_default();
        let mut pose = Pose::default();
        for (s, d) in SEGMENTS.iter().enumerate() {
            pose.angles[s] = d.angles_from_rotation(f.joints[s], guess.angles[s]);
        }
        let mut att = f.attitude;
        if self.supine {
            att.roll_deg -= 180.0;
        }
        (pose, att)
    }

    pub fn nearest_keyframe(&self, phase: f32) -> Option<usize> {
        let p = phase.rem_euclid(1.0);
        (0..self.keyframes.len()).min_by(|&a, &b| {
            let d = |i: usize| {
                let d = (self.keyframes[i].phase - p).abs();
                d.min(1.0 - d)
            };
            d(a).total_cmp(&d(b))
        })
    }

    /// Insert (or replace) a keyframe; returns its index after sorting.
    pub fn set_keyframe(&mut self, phase: f32, pose: Pose, attitude: Attitude) -> usize {
        let phase = phase.rem_euclid(1.0);
        if let Some(i) = self.keyframe_at(phase, MIN_GAP) {
            self.keyframes[i].pose = pose;
            self.keyframes[i].attitude = attitude;
            return i;
        }
        self.keyframes.push(Keyframe { phase, pose, attitude });
        self.normalize();
        self.keyframe_at(phase, MIN_GAP).unwrap_or(0)
    }

    /// Move keyframe `i` to `phase`, keeping it between its neighbours.
    /// Returns its new index.
    pub fn move_keyframe(&mut self, i: usize, phase: f32) -> usize {
        let n = self.keyframes.len();
        if i >= n || n < 2 {
            return i;
        }
        let phase = phase.rem_euclid(1.0);
        if self.keyframes.iter().enumerate().any(|(j, k)| j != i && {
            let d = (k.phase - phase).abs();
            d.min(1.0 - d) < 2.0 * MIN_GAP
        }) {
            return i;
        }
        let pose = self.keyframes[i].clone();
        self.keyframes[i].phase = phase;
        self.normalize();
        self.keyframes.iter().position(|k| k.phase == phase && k.pose == pose.pose).unwrap_or(i)
    }

    pub fn remove_keyframe(&mut self, i: usize) {
        if self.keyframes.len() > 1 && i < self.keyframes.len() {
            self.keyframes.remove(i);
        }
    }

    /// The same motion played backwards (phase → 1 − phase).
    pub fn reversed(&self) -> Stroke {
        let mut s = self.clone();
        for k in &mut s.keyframes {
            k.phase = (1.0 - k.phase).rem_euclid(1.0);
        }
        s.normalize();
        s
    }
}

/// Slerp that also extrapolates (`t` outside 0..1) and always takes the short way.
fn slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut d = a.conjugate() * b;
    if d.w < 0.0 {
        d = -d;
    }
    let v = d.to_scaled_axis();
    (a * Quat::from_scaled_axis(v * t)).normalize()
}

fn ratio(x: f32, a: f32, b: f32) -> f32 {
    if (b - a).abs() < 1e-9 { 0.0 } else { (x - a) / (b - a) }
}

/// Non-uniform Catmull-Rom through `p1` (at `t[1]`) and `p2` (at `t[2]`), Barry–Goldman form.
fn catmull_rom(p: [f32; 4], t: [f32; 4], x: f32) -> f32 {
    let lerp = |a: f32, b: f32, u: f32| a + (b - a) * u;
    let a1 = lerp(p[0], p[1], ratio(x, t[0], t[1]));
    let a2 = lerp(p[1], p[2], ratio(x, t[1], t[2]));
    let a3 = lerp(p[2], p[3], ratio(x, t[2], t[3]));
    let b1 = lerp(a1, a2, ratio(x, t[0], t[2]));
    let b2 = lerp(a2, a3, ratio(x, t[1], t[3]));
    lerp(b1, b2, ratio(x, t[1], t[2]))
}

/// The same spline on rotations, with slerp in place of lerp.
fn catmull_rom_quat(mut q: [Quat; 4], t: [f32; 4], x: f32) -> Quat {
    // Keep neighbours in the same hemisphere as the segment's start.
    for i in [0usize, 2] {
        if q[i].dot(q[1]) < 0.0 {
            q[i] = -q[i];
        }
    }
    if q[3].dot(q[2]) < 0.0 {
        q[3] = -q[3];
    }
    let a1 = slerp(q[0], q[1], ratio(x, t[0], t[1]));
    let a2 = slerp(q[1], q[2], ratio(x, t[1], t[2]));
    let a3 = slerp(q[2], q[3], ratio(x, t[2], t[3]));
    let b1 = slerp(a1, a2, ratio(x, t[0], t[2]));
    let b2 = slerp(a2, a3, ratio(x, t[1], t[3]));
    slerp(b1, b2, ratio(x, t[1], t[2]))
}

/// World positions of every surface sample for a body state.
pub fn sample_positions(model: &BodyModel, state: &BodyState, out: &mut Vec<Vec3>) {
    out.clear();
    for s in 0..SEGMENT_COUNT {
        let t = &model.surfaces[s];
        for k in 0..SAMPLES_PER_SEGMENT {
            out.push(state.seg_pos[s] + state.seg_rot[s] * t.positions[k]);
        }
    }
}

/// Body state and limb motion at one phase.
#[derive(Clone, Debug)]
pub struct MotionFrame {
    pub phase: f32,
    pub state: BodyState,
    /// Velocity of each surface sample relative to the swimmer's centre (m/s).
    pub sample_velocity: Vec<Vec3>,
    pub segments: SegmentMotion,
}

/// Phase step for the finite differences (fraction of a cycle).
const FD_STEP: f32 = 1.0 / 512.0;
/// Phase step for the added-mass derivative.
const AM_STEP: f32 = 1.0 / 128.0;

/// Kinematics at `phase` plus sample velocities and segment accelerations by
/// central differences over `±FD_STEP` of the cycle.
pub fn motion_at(model: &BodyModel, stroke: &Stroke, phase: f32) -> MotionFrame {
    let solve_at = |p: f32| {
        let f = stroke.frame(p);
        solve_rotations(model, &f.joints, &f.attitude)
    };
    let (sm, s0, sp) = (solve_at(phase - FD_STEP), solve_at(phase), solve_at(phase + FD_STEP));
    let dt = FD_STEP * stroke.period_s();
    let (mut pm, mut pp) = (Vec::new(), Vec::new());
    sample_positions(model, &sm, &mut pm);
    sample_positions(model, &sp, &mut pp);
    let sample_velocity = pm.iter().zip(&pp).map(|(a, b)| (*b - *a) / (2.0 * dt)).collect();

    let mut seg = SegmentMotion::default();
    for s in 0..SEGMENT_COUNT {
        let c = model.centroids[s];
        let (cm, c0, cp) = (sm.to_world(s, c), s0.to_world(s, c), sp.to_world(s, c));
        seg.velocity[s] = (cp - cm) / (2.0 * dt);
        seg.accel[s] = (cp - 2.0 * c0 + cm) / (dt * dt);
        let shape = &model.shapes[s];
        seg.axis[s] = (s0.seg_rot[s] * shape.axis).normalize_or_zero();
        seg.normal[s] = (s0.seg_rot[s] * shape.tdir).normalize_or_zero();
        seg.volume[s] = model.volumes[s];
    }

    // Added mass: d/dt of (wet fraction × crossflow velocity), over a wider step
    // so a limb breaking the surface gives a smooth impulse rather than a spike.
    let h = AM_STEP;
    let dt_am = h * stroke.period_s();
    let crossflow_momentum = |p: f32| -> [Vec3; SEGMENT_COUNT] {
        let (a, b) = (solve_at(p - FD_STEP), solve_at(p + FD_STEP));
        let mid = solve_at(p);
        let mut pos = Vec::new();
        sample_positions(model, &mid, &mut pos);
        std::array::from_fn(|s| {
            let c = model.centroids[s];
            let v = (b.to_world(s, c) - a.to_world(s, c)) / (2.0 * dt);
            let axis = (mid.seg_rot[s] * model.shapes[s].axis).normalize_or_zero();
            let r = s * SAMPLES_PER_SEGMENT..(s + 1) * SAMPLES_PER_SEGMENT;
            let areas = &model.surfaces[s].areas;
            let total: f32 = areas.iter().sum();
            let wet: f32 = r.clone().zip(areas).filter(|(i, _)| pos[*i].y <= 0.0).map(|(_, a)| a).sum();
            (v - axis * v.dot(axis)) * (wet / total.max(1e-9))
        })
    };
    let (mm, mp) = (crossflow_momentum(phase - h), crossflow_momentum(phase + h));
    for s in 0..SEGMENT_COUNT {
        seg.added_mass_rate[s] = (mp[s] - mm[s]) / (2.0 * dt_am);
    }
    MotionFrame { phase, state: s0, sample_velocity, segments: seg }
}

/// Solve one animated frame: geometry, then forces with limb motion.
pub fn solve_frame(
    solver: &mut DragSolver,
    model: &BodyModel,
    motion: &MotionFrame,
    flow: &FlowParams,
    dynamics: &Dynamics,
) -> DragReport {
    solver.prepare(model, &motion.state);
    solver.prepared().forces(flow, Some(&motion.sample_velocity), Some((&motion.segments, dynamics)))
}

/// Settings for a cycle analysis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CycleOptions {
    /// Phases sampled through the cycle.
    pub samples: usize,
    pub dynamics: Dynamics,
    /// Integrate the swimming speed from the net force instead of holding it.
    pub free_speed: bool,
}

impl Default for CycleOptions {
    fn default() -> Self {
        Self { samples: 96, dynamics: Dynamics::default(), free_speed: false }
    }
}

/// Forces at one phase of the cycle (N; drag positive backwards).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CyclePoint {
    pub phase: f32,
    pub speed_mps: f32,
    /// Net retarding force: resistive − propulsive.
    pub net_drag_n: f32,
    pub resistive_n: f32,
    pub propulsion_n: f32,
    pub lift_n: f32,
    pub side_n: f32,
    /// Net retarding force per segment.
    pub segment_drag: [f32; SEGMENT_COUNT],
}

#[derive(Clone, Debug, Default)]
pub struct CycleReport {
    pub points: Vec<CyclePoint>,
    pub mean_resistive_n: f32,
    pub mean_propulsion_n: f32,
    /// Mean net force forward (N): + speeds the swimmer up.
    pub mean_net_forward_n: f32,
    pub mean_side_n: f32,
    pub mean_lift_n: f32,
    pub peak_resistive_n: f32,
    pub peak_resistive_phase: f32,
    pub mean_speed_mps: f32,
    pub min_speed_mps: f32,
    pub max_speed_mps: f32,
    /// Cycle mean of each segment's net retarding force.
    pub segment_mean: [f32; SEGMENT_COUNT],
    /// Resistive force from arms out of their propulsive phase, plus the head (N, cycle mean).
    pub recovery_drag_n: f32,
    /// Mean propulsive power (W) = mean of propulsion × speed.
    pub propulsive_power_w: f32,
}

/// Effective mass for free-speed mode: body plus surge added mass (~25 %).
pub fn surge_mass(model: &BodyModel) -> f32 {
    model.params.mass_kg * 1.25
}

/// Drag and propulsion through one cycle. About 3 ms per sample phase.
pub fn analyze_cycle(model: &BodyModel, stroke: &Stroke, flow: &FlowParams, opts: &CycleOptions) -> CycleReport {
    let n = opts.samples.clamp(8, 512);
    let mut solver = DragSolver::new();
    let frames: Vec<(MotionFrame, Prepared)> = (0..n)
        .map(|k| {
            let m = motion_at(model, stroke, k as f32 / n as f32);
            solver.prepare(model, &m.state);
            let geo = solver.prepared().clone();
            (m, geo)
        })
        .collect();
    let force_at = |k: usize, v: f32| {
        let (m, g) = &frames[k];
        g.forces(&FlowParams { speed_mps: v, ..*flow }, Some(&m.sample_velocity), Some((&m.segments, &opts.dynamics)))
    };

    let mut speeds = vec![stroke.speed_mps.max(0.0); n];
    if opts.free_speed {
        let mass = surge_mass(model);
        let dt = stroke.period_s() / n as f32;
        let mut v = stroke.speed_mps.max(0.05);
        // Run until the cycle repeats (the speed's time constant is ~1 s).
        for _cycle in 0..16 {
            let start = v;
            for k in 0..n {
                speeds[k] = v;
                // Midpoint step: stable for the stiff v² drag at small dt.
                let a1 = force_at(k, v).total.x / mass;
                let vm = (v + 0.5 * dt * a1).max(0.0);
                let a2 = force_at(k, vm).total.x / mass;
                v = (v + dt * a2).clamp(0.0, 4.0);
            }
            if (v - start).abs() < 1e-3 {
                break;
            }
        }
    }

    let mut rep = CycleReport { min_speed_mps: f32::MAX, ..Default::default() };
    for k in 0..n {
        let r = force_at(k, speeds[k]);
        let p = CyclePoint {
            phase: k as f32 / n as f32,
            speed_mps: speeds[k],
            net_drag_n: r.drag_n,
            resistive_n: r.resistive_n,
            propulsion_n: r.propulsion_n,
            lift_n: r.lift_n,
            side_n: r.side_n,
            segment_drag: std::array::from_fn(|s| r.segments[s].drag()),
        };
        // Recovery / breathing cost: resistive force on arm segments that are not
        // propelling at this moment, plus the head.
        use crate::skeleton::seg::*;
        for arm in [[UPPER_ARM_L, FOREARM_L, HAND_L], [UPPER_ARM_R, FOREARM_R, HAND_R]] {
            let net: f32 = arm.iter().map(|&s| r.segments[s].drag()).sum();
            if net > 0.0 {
                rep.recovery_drag_n += net;
            }
        }
        rep.recovery_drag_n += r.segments[HEAD].drag().max(0.0);
        rep.mean_resistive_n += p.resistive_n;
        rep.mean_propulsion_n += p.propulsion_n;
        rep.mean_net_forward_n += -p.net_drag_n;
        rep.mean_side_n += p.side_n;
        rep.mean_lift_n += p.lift_n;
        rep.mean_speed_mps += p.speed_mps;
        rep.propulsive_power_w += p.propulsion_n * p.speed_mps;
        rep.min_speed_mps = rep.min_speed_mps.min(p.speed_mps);
        rep.max_speed_mps = rep.max_speed_mps.max(p.speed_mps);
        for s in 0..SEGMENT_COUNT {
            rep.segment_mean[s] += p.segment_drag[s];
        }
        if p.resistive_n > rep.peak_resistive_n {
            rep.peak_resistive_n = p.resistive_n;
            rep.peak_resistive_phase = p.phase;
        }
        rep.points.push(p);
    }
    let inv = 1.0 / n as f32;
    rep.mean_resistive_n *= inv;
    rep.mean_propulsion_n *= inv;
    rep.mean_net_forward_n *= inv;
    rep.mean_side_n *= inv;
    rep.mean_lift_n *= inv;
    rep.mean_speed_mps *= inv;
    rep.propulsive_power_w *= inv;
    rep.recovery_drag_n *= inv;
    for s in &mut rep.segment_mean {
        *s *= inv;
    }
    rep
}

impl CycleReport {
    /// Linear interpolation of the cycle curve at `phase`.
    pub fn at(&self, phase: f32) -> Option<CyclePoint> {
        let n = self.points.len();
        if n == 0 {
            return None;
        }
        let x = phase.rem_euclid(1.0) * n as f32;
        let i = (x as usize).min(n - 1);
        let f = x - i as f32;
        let (a, b) = (&self.points[i], &self.points[(i + 1) % n]);
        let l = |p: f32, q: f32| p + (q - p) * f;
        Some(CyclePoint {
            phase,
            speed_mps: l(a.speed_mps, b.speed_mps),
            net_drag_n: l(a.net_drag_n, b.net_drag_n),
            resistive_n: l(a.resistive_n, b.resistive_n),
            propulsion_n: l(a.propulsion_n, b.propulsion_n),
            lift_n: l(a.lift_n, b.lift_n),
            side_n: l(a.side_n, b.side_n),
            segment_drag: std::array::from_fn(|s| l(a.segment_drag[s], b.segment_drag[s])),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::BodyParams;
    use crate::kinematics::solve;
    use crate::pose::presets;
    use crate::skeleton::seg;

    fn two_key_stroke() -> Stroke {
        let mut a = Pose::default();
        a.set_both(seg::UPPER_ARM_L, [170.0, 10.0, 0.0]);
        let mut b = Pose::default();
        b.set_both(seg::UPPER_ARM_L, [10.0, 10.0, 0.0]).set_both(seg::FOREARM_L, [60.0, 0.0, 0.0]);
        Stroke {
            keyframes: vec![
                Keyframe { phase: 0.0, pose: a, attitude: Attitude::default() },
                Keyframe { phase: 0.5, pose: b, attitude: Attitude { depth_m: 0.4, ..Default::default() } },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn spline_passes_through_keyframes() {
        let st = two_key_stroke();
        for k in &st.keyframes {
            let f = st.frame(k.phase);
            let q = joint_rotations(&k.pose);
            for s in 0..SEGMENT_COUNT {
                assert!(f.joints[s].dot(q[s]).abs() > 0.9999, "segment {s} at {}", k.phase);
            }
            assert!((f.attitude.depth_m - k.attitude.depth_m).abs() < 1e-5);
        }
    }

    #[test]
    fn cycle_wraps_continuously() {
        let st = two_key_stroke();
        let a = st.frame(0.9999);
        let b = st.frame(0.0001);
        for s in 0..SEGMENT_COUNT {
            assert!(a.joints[s].dot(b.joints[s]).abs() > 0.9999);
        }
    }

    #[test]
    fn interpolated_pose_round_trips_to_angles() {
        let st = two_key_stroke();
        let (pose, _) = st.pose_at(0.25);
        let f = st.frame(0.25);
        let q = joint_rotations(&pose);
        for s in 0..SEGMENT_COUNT {
            assert!(q[s].dot(f.joints[s]).abs() > 0.999, "segment {s}");
        }
    }

    #[test]
    fn still_stroke_equals_static_pose() {
        let m = BodyModel::new(BodyParams::default());
        let p = &presets()[0];
        let st = Stroke {
            keyframes: vec![
                Keyframe { phase: 0.0, pose: p.pose.clone(), attitude: p.attitude },
                Keyframe { phase: 0.5, pose: p.pose.clone(), attitude: p.attitude },
            ],
            ..Default::default()
        };
        let flow = FlowParams::with_speed(2.0);
        let stat = DragSolver::new().solve(&m, &solve(&m, &p.pose, &p.attitude), &flow);
        let mot = motion_at(&m, &st, 0.3);
        let anim = solve_frame(&mut DragSolver::new(), &m, &mot, &flow, &Dynamics::default());
        assert!((stat.drag_n - anim.drag_n).abs() < 0.01 * stat.drag_n, "{} vs {}", stat.drag_n, anim.drag_n);
        assert!(anim.propulsion_n < 1e-3);
        assert!(mot.sample_velocity.iter().all(|v| v.length() < 1e-3));
    }

    #[test]
    fn json_round_trip() {
        let st = two_key_stroke();
        let back = Stroke::from_json(&st.to_json()).unwrap();
        assert_eq!(st.keyframes.len(), back.keyframes.len());
        assert_eq!(st.keyframes[1].pose, back.keyframes[1].pose);
    }

    #[test]
    fn keyframe_editing_keeps_order() {
        let mut st = two_key_stroke();
        let (pose, att) = st.pose_at(0.25);
        let i = st.set_keyframe(0.25, pose, att);
        assert_eq!(i, 1);
        assert_eq!(st.keyframes.len(), 3);
        let j = st.move_keyframe(1, 0.75);
        assert_eq!(j, 2);
        assert!((st.keyframes[2].phase - 0.75).abs() < 1e-6);
        st.remove_keyframe(2);
        assert_eq!(st.keyframes.len(), 2);
    }

    #[test]
    fn reversing_the_motion_flips_hand_thrust() {
        // At zero swim speed the only flow is from the limbs, so playing the
        // stroke backwards must flip the sign of the force on the moving hand.
        let m = BodyModel::new(BodyParams::default());
        let st = two_key_stroke();
        let rev = st.reversed();
        let flow = FlowParams::with_speed(0.0);
        let dynamics = Dynamics { hand_lift: false, added_mass: false };
        let fwd = solve_frame(&mut DragSolver::new(), &m, &motion_at(&m, &st, 0.25), &flow, &dynamics);
        let back = solve_frame(&mut DragSolver::new(), &m, &motion_at(&m, &rev, 0.75), &flow, &dynamics);
        let h = |r: &DragReport| r.segments[seg::HAND_L].total().x + r.segments[seg::FOREARM_L].total().x;
        let (a, b) = (h(&fwd), h(&back));
        assert!(a.abs() > 0.5, "hand force too small: {a}");
        assert!(a * b < 0.0, "forward {a} vs reversed {b}");
    }
}
