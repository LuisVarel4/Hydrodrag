//! Built-in stroke cycles: freestyle, backstroke, breaststroke, butterfly and
//! the underwater dolphin kick.
//!
//! Arms are authored as directions (upper arm, forearm, palm normal) in the
//! torso's frame and turned into joint angles by a small inverse-kinematics
//! solve, which is far easier to get right than raw shoulder angles for moves
//! like the freestyle recovery. Legs, head and spine use angles directly.
//!
//! Direction helper `d(fwd, face, out)`: `fwd` toward the head, `face` toward
//! the face side (the pool floor when prone, the sky when supine), `out` away
//! from the midline on the arm's own side.

use glam::{Quat, Vec3};

use crate::kinematics::Attitude;
use crate::pose::Pose;
use crate::skeleton::{SEGMENTS, seg};
use crate::stroke::{Keyframe, Stroke};

/// Direction in the anatomical frame for the left (`left = true`) or right side.
fn dir(fwd: f32, face: f32, out: f32, left: bool) -> Vec3 {
    let sx = if left { 1.0 } else { -1.0 };
    Vec3::new(out * sx, fwd, face).normalize()
}

/// Arm target at one phase: upper arm, forearm and palm-normal directions, as (fwd, face, out).
#[derive(Clone, Copy)]
struct ArmKey {
    upper: [f32; 3],
    fore: [f32; 3],
    palm: [f32; 3],
}

const fn arm(upper: [f32; 3], fore: [f32; 3], palm: [f32; 3]) -> ArmKey {
    ArmKey { upper, fore, palm }
}

struct Goal {
    /// Index into the chain.
    link: usize,
    local: Vec3,
    target: Vec3,
    weight: f32,
}

/// Damped least-squares IK over the joint angles of a parent→child chain.
/// Rotations are relative to the chain root's parent frame.
fn ik(pose: &mut Pose, chain: &[usize], goals: &[Goal]) -> f32 {
    let dofs: Vec<(usize, usize)> =
        chain.iter().flat_map(|&s| (0..SEGMENTS[s].dofs.len()).map(move |k| (s, k))).collect();
    let n = dofs.len();
    let start = pose.clone();
    let residual = |p: &Pose| -> Vec<f32> {
        let mut rot = Vec::with_capacity(chain.len());
        let mut q = Quat::IDENTITY;
        for &s in chain {
            q *= SEGMENTS[s].joint_rotation(&p.angles[s]);
            rot.push(q);
        }
        let mut r = Vec::with_capacity(goals.len() * 3 + n);
        for g in goals {
            let v = (rot[g.link] * g.local - g.target) * g.weight;
            r.extend_from_slice(&[v.x, v.y, v.z]);
        }
        // Weak pull toward the starting angles picks the natural solution.
        for &(s, k) in &dofs {
            r.push(0.002 * (p.angles[s][k] - start.angles[s][k]).to_radians());
        }
        r
    };
    let norm2 = |r: &[f32]| r.iter().map(|x| x * x).sum::<f32>();
    let mut r = residual(pose);
    let mut lambda = 1e-2f32;
    for _ in 0..200 {
        let h = 0.05f32;
        let jac: Vec<Vec<f32>> = dofs
            .iter()
            .map(|&(s, k)| {
                let mut p = pose.clone();
                p.angles[s][k] += h;
                residual(&p).iter().zip(&r).map(|(a, b)| (a - b) / h).collect()
            })
            .collect();
        let mut a = vec![vec![0.0f32; n]; n];
        let mut g = vec![0.0f32; n];
        for i in 0..n {
            for j in 0..n {
                a[i][j] = jac[i].iter().zip(&jac[j]).map(|(x, y)| x * y).sum();
            }
            a[i][i] += lambda * (1.0 + a[i][i]);
            g[i] = -jac[i].iter().zip(&r).map(|(x, y)| x * y).sum::<f32>();
        }
        let Some(delta) = gauss(a, g) else { break };
        let mut trial = pose.clone();
        for (i, &(s, k)) in dofs.iter().enumerate() {
            trial.angles[s][k] += delta[i];
        }
        trial.clamp();
        let rt = residual(&trial);
        if norm2(&rt) < norm2(&r) - 1e-12 {
            *pose = trial;
            r = rt;
            lambda = (lambda * 0.3).max(1e-6);
        } else {
            lambda *= 8.0;
            if lambda > 1e7 {
                break;
            }
        }
    }
    norm2(&r)
}

fn gauss(mut a: Vec<Vec<f32>>, mut b: Vec<f32>) -> Option<Vec<f32>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-12 {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in 0..n {
            if r != c {
                let f = a[r][c] / a[c][c];
                for k in c..n {
                    a[r][k] -= f * a[c][k];
                }
                b[r] -= f * b[c];
            }
        }
    }
    Some((0..n).map(|i| b[i] / a[i][i]).collect())
}

/// Solve one arm's angles for `key`, trying a few starting points and
/// preferring the previous solution (keeps neighbouring keyframes consistent).
fn solve_arm(pose: &mut Pose, left: bool, key: &ArmKey, prev: Option<&Pose>, explore: bool) {
    let (ua, fa, hd) = if left {
        (seg::UPPER_ARM_L, seg::FOREARM_L, seg::HAND_L)
    } else {
        (seg::UPPER_ARM_R, seg::FOREARM_R, seg::HAND_R)
    };
    let sx = if left { 1.0 } else { -1.0 };
    let goals = [
        Goal { link: 0, local: Vec3::NEG_Y, target: dir(key.upper[0], key.upper[1], key.upper[2], left), weight: 1.0 },
        Goal { link: 1, local: Vec3::NEG_Y, target: dir(key.fore[0], key.fore[1], key.fore[2], left), weight: 1.0 },
        Goal { link: 2, local: Vec3::NEG_Y, target: dir(key.fore[0], key.fore[1], key.fore[2], left), weight: 0.3 },
        // Palm faces the body midline at rest: local −X on the left, +X on the right.
        Goal {
            link: 2,
            local: Vec3::new(-sx, 0.0, 0.0),
            target: dir(key.palm[0], key.palm[1], key.palm[2], left),
            weight: 0.5,
        },
    ];
    let chain = [ua, fa, hd];
    let seeds: [[f32; 3]; 12] = [
        [180.0, 0.0, 90.0],
        [180.0, 0.0, -90.0],
        [60.0, 30.0, 90.0],
        [-30.0, 45.0, 45.0],
        [180.0, 0.0, 0.0],
        [90.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 90.0, 0.0],
        [90.0, 90.0, 0.0],
        [150.0, 60.0, 45.0],
        [-40.0, 60.0, 60.0],
        [60.0, 120.0, -45.0],
    ];
    let attempt = |init: &Pose| {
        let mut p = init.clone();
        let err = ik(&mut p, &chain, &goals);
        (err, p)
    };
    // Among good fits, prefer the one whose joint rotations are closest to the
    // previous keyframe's: the spline interpolates rotations, so this keeps the
    // arm from swinging through a different (equivalent) solution in between.
    let distance = |p: &Pose| -> f32 {
        prev.map_or(0.0, |q| {
            chain
                .iter()
                .map(|&s| {
                    let (a, b) = (SEGMENTS[s].joint_rotation(&p.angles[s]), SEGMENTS[s].joint_rotation(&q.angles[s]));
                    2.0 * a.dot(b).abs().min(1.0).acos()
                })
                .sum()
        })
    };
    let mut best: Option<(f32, Pose)> = None;
    let mut consider = |init: &Pose| {
        let (err, p) = attempt(init);
        let score = err + 0.02 * distance(&p);
        if best.as_ref().is_none_or(|(e, _)| score < *e) {
            best = Some((score, p));
        }
    };
    if let Some(prev) = prev {
        let mut p = pose.clone();
        for s in chain {
            p.angles[s] = prev.angles[s];
        }
        consider(&p);
        // The same shoulder rotation written on other Euler branches: continuing
        // from these lets the angles leave a branch that runs into a joint limit
        // without any jump in the actual motion.
        let q = SEGMENTS[ua].joint_rotation(&prev.angles[ua]);
        for sd in seeds {
            let alt = SEGMENTS[ua].angles_from_rotation(q, sd);
            let back = SEGMENTS[ua].joint_rotation(&alt);
            if back.dot(q).abs() > 0.999 {
                let mut p2 = p.clone();
                p2.angles[ua] = alt;
                consider(&p2);
            }
        }
    }
    for sd in seeds.into_iter().filter(|_| explore || prev.is_none()) {
        let mut p = pose.clone();
        p.angles[ua] = sd;
        p.angles[fa] = [20.0, 0.0, 0.0];
        p.angles[hd] = [0.0; 3];
        consider(&p);
    }
    if let Some((_, p)) = best {
        for s in chain {
            pose.angles[s] = p.angles[s];
        }
    }
}

/// Leg angles: hip [flex, abd, internal rot], knee bend, ankle [plantarflex, inversion].
#[derive(Clone, Copy, Default)]
struct LegKey {
    hip: [f32; 3],
    knee: f32,
    ankle: [f32; 2],
}

fn set_leg(pose: &mut Pose, left: bool, l: LegKey) {
    let (th, sh, ft) =
        if left { (seg::THIGH_L, seg::SHANK_L, seg::FOOT_L) } else { (seg::THIGH_R, seg::SHANK_R, seg::FOOT_R) };
    pose.angles[th] = l.hip;
    pose.angles[sh] = [l.knee, 0.0, 0.0];
    pose.angles[ft] = [l.ankle[0], l.ankle[1], 0.0];
}

/// Flutter / dolphin kick leg at kick phase `k` (radians): the downbeat (hip
/// flexing, knee straightening) runs from −π/2 to π/2.
fn kick_leg(k: f32, hip_mid: f32, hip_amp: f32, knee_max: f32, ankle: f32) -> LegKey {
    let s = k.sin();
    LegKey {
        hip: [hip_mid + hip_amp * s, 0.0, 0.0],
        knee: 0.5 * knee_max * (1.0 - s),
        // Ankle relaxes a little during the downbeat (water pushes the foot).
        ankle: [ankle - 5.0 * k.cos(), 5.0],
    }
}

fn wrap(x: f32) -> f32 {
    x.rem_euclid(1.0)
}

/// Builds keyframes at `phases`, calling `body` for torso/head/legs/attitude
/// and solving arms from `arm_at(phase, left)`.
fn build(
    phases: &[f32],
    mut body: impl FnMut(f32, &mut Pose) -> Attitude,
    arm_at: impl Fn(f32, bool) -> ArmKey,
) -> Vec<Keyframe> {
    let mut out: Vec<Keyframe> = Vec::with_capacity(phases.len());
    // Solve twice around the loop so the first keyframe can use the last as its seed.
    // Seed with arms in streamline (flexed overhead, forearms pronated): the
    // branch from which every stroke's arm path stays inside the joint limits.
    let mut seed = Pose::default();
    seed.set_both(seg::UPPER_ARM_L, [178.0, -8.0, 0.0]).set_both(seg::FOREARM_L, [5.0, 90.0, 0.0]);
    let mut prev: Option<Pose> = Some(seed);
    for (i, &ph) in phases.iter().enumerate() {
        let mut pose = Pose::default();
        let attitude = body(ph, &mut pose);
        for left in [true, false] {
            // The first keyframe continues from the seed only, which fixes the branch.
            solve_arm(&mut pose, left, &arm_at(ph, left), prev.as_ref(), i > 0);
        }
        pose.clamp();
        prev = Some(pose.clone());
        out.push(Keyframe { phase: ph, pose, attitude });
    }
    out
}

/// Linear interpolation in a periodic table of arm keys at phases `at` (ascending, from 0).
fn arm_table(table: &[ArmKey], at: &[f32], phase: f32) -> ArmKey {
    let n = table.len();
    let x = wrap(phase);
    let i = at.iter().rposition(|&p| p <= x).unwrap_or(0);
    let j = (i + 1) % n;
    let end = if j == 0 { 1.0 } else { at[j] };
    let f = ((x - at[i]) / (end - at[i])).clamp(0.0, 1.0);
    let l = |a: [f32; 3], b: [f32; 3]| {
        let v = Vec3::from(a).normalize().lerp(Vec3::from(b).normalize(), f);
        v.to_array()
    };
    ArmKey {
        upper: l(table[i].upper, table[j].upper),
        fore: l(table[i].fore, table[j].fore),
        palm: l(table[i].palm, table[j].palm),
    }
}

fn even_phases(n: usize) -> Vec<f32> {
    (0..n).map(|i| i as f32 / n as f32).collect()
}

const TAU: f32 = std::f32::consts::TAU;

/// Front crawl, one cycle = left + right arm, six-beat kick, breathing to the
/// left every cycle (every 2 strokes). Phase 0: left hand enters.
pub fn freestyle() -> Stroke {
    // Left arm, 12 steps from entry. (fwd, face, out); face = toward the floor.
    const T: [ArmKey; 12] = [
        arm([1.0, 0.12, 0.12], [1.0, 0.18, 0.05], [0.0, 1.0, 0.0]), // entry, extend
        arm([1.0, 0.3, 0.1], [0.95, 0.45, 0.0], [-0.2, 1.0, 0.0]),  // glide / start catch
        arm([0.8, 0.6, 0.12], [0.3, 1.0, 0.0], [-1.0, 0.25, 0.0]),  // high-elbow catch
        arm([0.3, 1.0, 0.15], [-0.25, 1.0, -0.1], [-1.0, 0.0, 0.0]), // pull under the shoulder
        arm([-0.35, 1.0, 0.12], [-0.8, 0.6, -0.05], [-1.0, -0.2, 0.0]), // push
        arm([-1.0, 0.25, 0.18], [-1.0, 0.05, 0.05], [-0.3, -0.2, -1.0]), // finish by the thigh
        arm([-0.55, -0.55, 0.6], [-0.2, 0.8, 0.25], [-0.3, 0.2, -1.0]), // exit, elbow first
        arm([0.0, -0.6, 0.8], [0.55, 0.75, 0.2], [-0.4, 0.6, -0.6]), // mid recovery, elbow high
        arm([0.65, -0.45, 0.6], [0.9, 0.4, -0.05], [0.0, 0.8, -0.5]), // hand passes the head
        arm([0.95, -0.15, 0.3], [0.95, 0.3, 0.0], [0.0, 1.0, -0.3]), // reach for entry
        arm([1.0, 0.0, 0.18], [1.0, 0.12, 0.05], [0.0, 1.0, 0.0]), // hand in the water
        arm([1.0, 0.08, 0.14], [1.0, 0.15, 0.05], [0.0, 1.0, 0.0]), // extend forward
    ];
    // Underwater ~60 % of the arm cycle, recovery ~40 %.
    const AT: [f32; 12] = [0.0, 0.1, 0.22, 0.34, 0.46, 0.56, 0.62, 0.71, 0.8, 0.88, 0.94, 0.97];
    let phases = even_phases(24);
    let body = |ph: f32, pose: &mut Pose| {
        // Six-beat kick: three kicks per leg per cycle, legs in antiphase.
        let k = TAU * 3.0 * ph;
        set_leg(pose, true, kick_leg(k, 4.0, 5.0, 22.0, 68.0));
        set_leg(pose, false, kick_leg(k + std::f32::consts::PI, 4.0, 5.0, 22.0, 68.0));
        // Breathe left: turn the head as the left arm pushes and recovers.
        let breath = ((ph - 0.55) / 0.14).powi(2);
        let turn = 70.0 * (-breath).exp();
        pose.angles[seg::HEAD] = [8.0, 0.0, turn];
        // Body roll: left side up through the left recovery (peak at 0.62).
        let roll = 42.0 * (TAU * (ph - 0.37)).sin();
        Attitude { pitch_deg: -2.0, roll_deg: roll, yaw_deg: 0.0, depth_m: 0.2 }
    };
    Stroke {
        name: "Freestyle".into(),
        description: "Front crawl, high-elbow catch, six-beat kick, breathing to the left every cycle (2 strokes).".into(),
        rate_cpm: 50.0,
        speed_mps: 1.8,
        supine: false,
        keyframes: build(&phases, body, |ph, left| arm_table(&T, &AT, if left { ph } else { ph + 0.5 })),
    }
}

/// Back crawl: face up, straight-arm recovery, bent-arm pull to the side.
/// Phase 0: left hand enters behind the head.
pub fn backstroke() -> Stroke {
    // (fwd, face, out); face = toward the sky when on the back, so the pull is at −face.
    const T: [ArmKey; 12] = [
        arm([1.0, 0.0, 0.35], [1.0, 0.0, 0.35], [0.0, 0.0, 1.0]),     // entry, little finger first
        arm([0.9, -0.3, 0.45], [0.8, -0.5, 0.35], [-0.6, 0.0, 0.8]),  // catch, arm sinks
        arm([0.25, -0.55, 0.8], [0.35, 0.9, 0.15], [-1.0, 0.0, 0.0]), // pull, elbow bent ~90°
        arm([-0.4, -0.35, 0.85], [-0.6, 0.75, 0.15], [-1.0, 0.2, 0.0]), // push toward the feet
        arm([-1.0, -0.15, 0.25], [-1.0, -0.25, 0.05], [0.0, -1.0, 0.0]), // finish below the thigh
        arm([-0.9, 0.4, 0.15], [-0.9, 0.4, 0.15], [0.0, 0.0, -1.0]),  // release, thumb first
        arm([-0.4, 0.9, 0.1], [-0.4, 0.9, 0.1], [0.0, 0.0, -1.0]),    // straight-arm recovery
        arm([0.0, 1.0, 0.1], [0.0, 1.0, 0.1], [0.0, 0.0, -1.0]),      // arm vertical
        arm([0.5, 0.85, 0.15], [0.5, 0.85, 0.15], [0.0, 0.3, 1.0]),   // rotate palm out
        arm([0.85, 0.45, 0.25], [0.85, 0.45, 0.25], [0.0, 0.0, 1.0]),
        arm([1.0, 0.1, 0.3], [1.0, 0.1, 0.3], [0.0, 0.0, 1.0]),
        arm([1.0, -0.02, 0.33], [1.0, -0.02, 0.33], [0.0, 0.0, 1.0]),
    ];
    const AT: [f32; 12] = [0.0, 0.1, 0.24, 0.37, 0.48, 0.55, 0.63, 0.71, 0.79, 0.86, 0.92, 0.96];
    let phases = even_phases(24);
    let body = |ph: f32, pose: &mut Pose| {
        let k = TAU * 3.0 * ph;
        set_leg(pose, true, kick_leg(k, 6.0, 6.0, 24.0, 60.0));
        set_leg(pose, false, kick_leg(k + std::f32::consts::PI, 6.0, 6.0, 24.0, 60.0));
        pose.angles[seg::HEAD] = [12.0, 0.0, 0.0];
        // Supine: the pulling arm's shoulder drops. Left pulls over 0..0.4.
        let roll = 40.0 * (TAU * (ph - 0.95)).sin();
        Attitude { pitch_deg: 2.0, roll_deg: roll, yaw_deg: 0.0, depth_m: 0.15 }
    };
    Stroke {
        name: "Backstroke".into(),
        description: "Back crawl: straight-arm recovery, bent-arm pull to the side, six-beat kick, strong roll.".into(),
        rate_cpm: 46.0,
        speed_mps: 1.65,
        supine: true,
        keyframes: build(&phases, body, |ph, left| arm_table(&T, &AT, if left { ph } else { ph + 0.5 })),
    }
}

/// Breaststroke: pull, breathe, kick, glide. Phase 0: glide in streamline.
pub fn breaststroke() -> Stroke {
    let streamline = arm([1.0, 0.05, 0.06], [1.0, 0.05, 0.02], [0.0, 1.0, -0.2]);
    let keys: [(f32, ArmKey); 9] = [
        (0.0, streamline),
        (0.12, arm([0.92, 0.1, 0.4], [0.9, 0.12, 0.45], [-0.4, 0.3, 1.0])), // outsweep
        (0.24, arm([0.65, 0.45, 0.6], [0.25, 0.95, 0.2], [-1.0, 0.2, 0.4])), // catch, elbows high
        (0.33, arm([0.15, 0.6, 0.8], [0.25, 0.7, -0.65], [-0.5, 0.0, -1.0])), // insweep
        (0.42, arm([-0.15, 0.75, 0.6], [0.7, 0.25, -0.65], [0.0, -0.4, -1.0])), // hands meet under the chin
        (0.52, arm([0.65, 0.65, 0.3], [1.0, 0.1, -0.15], [0.0, 1.0, -0.4])), // shoot forward
        (0.62, arm([1.0, 0.12, 0.08], [1.0, 0.05, 0.02], [0.0, 1.0, -0.2])),
        (0.75, streamline),
        (0.88, streamline),
    ];
    let leg_at = |ph: f32| -> LegKey {
        // Recovery 0.3..0.6 (heels to the seat), kick 0.6..0.8, then legs together.
        let table: [(f32, LegKey); 7] = [
            (0.0, LegKey { hip: [0.0, 0.0, 0.0], knee: 0.0, ankle: [72.0, 5.0] }),
            (0.3, LegKey { hip: [5.0, 2.0, 0.0], knee: 15.0, ankle: [60.0, 0.0] }),
            (0.45, LegKey { hip: [25.0, 8.0, -10.0], knee: 75.0, ankle: [35.0, -10.0] }),
            (0.6, LegKey { hip: [48.0, 14.0, -25.0], knee: 120.0, ankle: [-20.0, -22.0] }),
            (0.7, LegKey { hip: [30.0, 30.0, -20.0], knee: 70.0, ankle: [-15.0, -20.0] }),
            (0.8, LegKey { hip: [5.0, 12.0, -5.0], knee: 10.0, ankle: [40.0, 0.0] }),
            (0.9, LegKey { hip: [0.0, 0.0, 0.0], knee: 0.0, ankle: [72.0, 5.0] }),
        ];
        let i = table.iter().rposition(|(p, _)| *p <= ph).unwrap_or(0);
        let (p0, a) = table[i];
        let (p1, b) = if i + 1 < table.len() { table[i + 1] } else { (1.0, table[0].1) };
        let f = (ph - p0) / (p1 - p0);
        let l = |x: f32, y: f32| x + (y - x) * f;
        LegKey {
            hip: [l(a.hip[0], b.hip[0]), l(a.hip[1], b.hip[1]), l(a.hip[2], b.hip[2])],
            knee: l(a.knee, b.knee),
            ankle: [l(a.ankle[0], b.ankle[0]), l(a.ankle[1], b.ankle[1])],
        }
    };
    let phases: Vec<f32> = keys.iter().map(|(p, _)| *p).collect();
    let body = |ph: f32, pose: &mut Pose| {
        let leg = leg_at(ph);
        set_leg(pose, true, leg);
        set_leg(pose, false, leg);
        // Breath: shoulders and head rise during the insweep.
        let b = (-((ph - 0.42) / 0.1).powi(2)).exp();
        pose.angles[seg::TORSO] = [-14.0 * b, 0.0, 0.0];
        pose.angles[seg::HEAD] = [10.0 - 30.0 * b, 0.0, 0.0];
        Attitude { pitch_deg: 12.0 * b - 1.0, roll_deg: 0.0, yaw_deg: 0.0, depth_m: 0.22 - 0.08 * b }
    };
    Stroke {
        name: "Breaststroke".into(),
        description: "Outsweep, insweep with a breath, arms shoot forward, whip kick, glide.".into(),
        rate_cpm: 42.0,
        speed_mps: 1.45,
        supine: false,
        keyframes: build(&phases, body, |ph, _| {
            let i = keys.iter().position(|(p, _)| (p - ph).abs() < 1e-4).unwrap_or(0);
            keys[i].1
        }),
    }
}

/// Butterfly: both arms together, two dolphin kicks per cycle, breath every
/// cycle. Phase 0: hands enter.
pub fn butterfly() -> Stroke {
    const T: [ArmKey; 10] = [
        arm([1.0, 0.05, 0.42], [1.0, 0.1, 0.38], [0.0, 0.8, 0.6]),   // entry, shoulder width
        arm([0.85, 0.35, 0.5], [0.55, 0.8, 0.35], [-1.0, 0.3, 0.3]), // outsweep / catch
        arm([0.4, 0.7, 0.6], [-0.1, 0.95, -0.35], [-1.0, 0.0, -0.3]), // insweep (keyhole)
        arm([-0.4, 0.8, 0.4], [-0.8, 0.55, 0.15], [-1.0, -0.2, 0.0]), // push
        arm([-0.95, 0.15, 0.32], [-1.0, -0.05, 0.12], [-0.2, -0.4, -1.0]), // finish
        arm([-0.6, -0.55, 0.65], [-0.6, -0.5, 0.65], [0.0, 0.5, -1.0]), // exit to the side
        arm([0.0, -0.5, 1.0], [0.0, -0.45, 1.0], [0.0, 1.0, 0.0]),   // recovery over the water, arms wide
        arm([0.6, -0.4, 0.8], [0.6, -0.35, 0.8], [0.0, 1.0, 0.2]),
        arm([0.9, -0.2, 0.45], [0.9, -0.15, 0.45], [0.0, 1.0, 0.3]),
        arm([1.0, 0.0, 0.4], [1.0, 0.05, 0.38], [0.0, 1.0, 0.4]),
    ];
    const AT: [f32; 10] = [0.0, 0.12, 0.25, 0.37, 0.47, 0.53, 0.63, 0.76, 0.87, 0.94];
    let phases = even_phases(20);
    let body = |ph: f32, pose: &mut Pose| {
        // Two downbeats, ending at ~0.05 (entry) and ~0.55 (push).
        let k = TAU * 2.0 * ph + 0.3 * std::f32::consts::PI;
        let leg = kick_leg(k, 8.0, 8.0, 32.0, 66.0);
        set_leg(pose, true, leg);
        set_leg(pose, false, leg);
        let b = (-((ph - 0.45) / 0.12).powi(2)).exp();
        let wave = (TAU * ph).cos();
        pose.angles[seg::TORSO] = [4.0 * wave - 4.0 * b, 0.0, 0.0];
        pose.angles[seg::HEAD] = [12.0 - 24.0 * b, 0.0, 0.0];
        Attitude { pitch_deg: -3.0 * wave + 2.0 * b, roll_deg: 0.0, yaw_deg: 0.0, depth_m: 0.22 + 0.04 * wave - 0.03 * b }
    };
    Stroke {
        name: "Butterfly".into(),
        description: "Both arms together, keyhole pull, low wide recovery, two dolphin kicks, breath every cycle.".into(),
        rate_cpm: 50.0,
        speed_mps: 1.75,
        supine: false,
        keyframes: build(&phases, body, |ph, _| arm_table(&T, &AT, ph)),
    }
}

/// Underwater dolphin kick in streamline, deep enough to avoid wave drag.
pub fn dolphin_kick() -> Stroke {
    let phases = even_phases(12);
    let streamline = arm([1.0, 0.0, 0.07], [1.0, 0.0, 0.02], [0.0, 1.0, -0.2]);
    let body = |ph: f32, pose: &mut Pose| {
        // A wave that runs from the chest to the toes.
        let w = TAU * ph;
        pose.angles[seg::TORSO] = [3.0 * w.sin(), 0.0, 0.0];
        let k = w - 1.1;
        let leg = kick_leg(k, 6.0, 8.0, 34.0, 72.0);
        set_leg(pose, true, leg);
        set_leg(pose, false, leg);
        pose.angles[seg::HEAD] = [5.0, 0.0, 0.0];
        Attitude { pitch_deg: -2.0 * (w + 0.4).sin(), roll_deg: 0.0, yaw_deg: 0.0, depth_m: 0.8 + 0.02 * (w - 0.6).sin() }
    };
    Stroke {
        name: "Underwater dolphin kick".into(),
        description: "Streamline at 0.8 m with a body wave from chest to toes, about 2 kicks per second.".into(),
        rate_cpm: 120.0,
        speed_mps: 1.6,
        supine: false,
        keyframes: build(&phases, body, |_, _| streamline),
    }
}

/// All built-in strokes, in menu order.
pub fn stroke_presets() -> Vec<Stroke> {
    vec![freestyle(), backstroke(), breaststroke(), butterfly(), dolphin_kick()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{BodyModel, BodyParams};
    use crate::drag::FlowParams;
    use crate::stroke::{CycleOptions, analyze_cycle};

    #[test]
    fn presets_are_valid() {
        for st in stroke_presets() {
            assert!(st.keyframes.len() >= 8, "{}", st.name);
            let mut n = st.clone();
            n.normalize();
            assert_eq!(n.keyframes.len(), st.keyframes.len(), "{} keyframes merged", st.name);
            for k in &st.keyframes {
                let mut p = k.pose.clone();
                p.clamp();
                assert_eq!(p, k.pose, "{} at {} exceeds limits", st.name, k.phase);
            }
        }
    }

    #[test]
    fn ik_reaches_a_simple_target() {
        let mut pose = Pose::default();
        // Arm straight forward overhead, palm down (prone streamline).
        solve_arm(&mut pose, true, &arm([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), None, true);
        let up = SEGMENTS[seg::UPPER_ARM_L].joint_rotation(&pose.angles[seg::UPPER_ARM_L]) * Vec3::NEG_Y;
        assert!(up.y > 0.98, "{up:?} from {:?}", pose.angles[seg::UPPER_ARM_L]);
    }

    #[test]
    fn symmetric_strokes_have_no_mean_side_force() {
        let m = BodyModel::new(BodyParams::default());
        for st in [breaststroke(), butterfly(), dolphin_kick()] {
            let opts = CycleOptions { samples: 32, ..Default::default() };
            let r = analyze_cycle(&m, &st, &FlowParams::with_speed(st.speed_mps), &opts);
            assert!(
                r.mean_side_n.abs() < 0.03 * r.mean_resistive_n.max(1.0),
                "{}: side {:.2} N vs resistive {:.1} N",
                st.name,
                r.mean_side_n,
                r.mean_resistive_n
            );
        }
    }
}
