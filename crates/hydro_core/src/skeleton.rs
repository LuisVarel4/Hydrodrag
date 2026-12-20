//! Segment tree, joint degrees of freedom and their anatomical limits.
//!
//! Body frame (anatomical standing pose): +Y up (head), +Z forward (face),
//! +X to the body's left. Every segment's rest frame equals the body frame, so a
//! joint rotation is expressed directly in body-frame axes. Axes below are given
//! for the left side / midline; the right side mirrors them across the X = 0
//! plane (rotation axes are pseudo-vectors: `(x, y, z) -> (x, -y, -z)`), so the
//! same angle on both sides produces a symmetric pose.

use glam::{Quat, Vec3};

pub const SEGMENT_COUNT: usize = 15;

pub mod seg {
    pub const PELVIS: usize = 0;
    pub const TORSO: usize = 1;
    pub const HEAD: usize = 2;
    pub const UPPER_ARM_L: usize = 3;
    pub const FOREARM_L: usize = 4;
    pub const HAND_L: usize = 5;
    pub const UPPER_ARM_R: usize = 6;
    pub const FOREARM_R: usize = 7;
    pub const HAND_R: usize = 8;
    pub const THIGH_L: usize = 9;
    pub const SHANK_L: usize = 10;
    pub const FOOT_L: usize = 11;
    pub const THIGH_R: usize = 12;
    pub const SHANK_R: usize = 13;
    pub const FOOT_R: usize = 14;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Center,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pelvis,
    Torso,
    Head,
    UpperArm,
    Forearm,
    Hand,
    Thigh,
    Shank,
    Foot,
}

/// One rotational degree of freedom of a joint. Angles are in degrees.
#[derive(Clone, Copy, Debug)]
pub struct Dof {
    pub label: &'static str,
    /// Rotation axis for the left side / midline, in the parent's rest frame.
    pub axis: Vec3,
    pub min: f32,
    pub max: f32,
}

const fn dof(label: &'static str, axis: Vec3, min: f32, max: f32) -> Dof {
    Dof { label, axis, min, max }
}

const NX: Vec3 = Vec3::new(-1.0, 0.0, 0.0);
const NY: Vec3 = Vec3::new(0.0, -1.0, 0.0);
const NZ: Vec3 = Vec3::new(0.0, 0.0, -1.0);

const TORSO_DOFS: [Dof; 3] = [
    dof("Bend forward (+) / arch (−)", Vec3::X, -30.0, 70.0),
    dof("Side bend (+ left)", NZ, -35.0, 35.0),
    dof("Twist (+ left)", Vec3::Y, -45.0, 45.0),
];
const HEAD_DOFS: [Dof; 3] = [
    dof("Chin to chest (+) / look forward (−)", Vec3::X, -60.0, 70.0),
    dof("Tilt (+ left ear down)", NZ, -40.0, 40.0),
    dof("Turn (+ left)", Vec3::Y, -80.0, 80.0),
];
const SHOULDER_DOFS: [Dof; 3] = [
    dof("Raise forward / overhead (flexion)", NX, -60.0, 185.0),
    dof("Out to the side (abduction)", Vec3::Z, -40.0, 185.0),
    dof("Twist inward (internal rotation)", NY, -90.0, 90.0),
];
const ELBOW_DOFS: [Dof; 2] = [
    dof("Bend elbow", NX, 0.0, 150.0),
    dof("Turn palm back (pronation)", NY, -90.0, 90.0),
];
const WRIST_DOFS: [Dof; 2] = [
    dof("Bend wrist to palm (flexion)", NZ, -70.0, 80.0),
    dof("Tilt to thumb (radial dev.)", NX, -30.0, 25.0),
];
const HIP_DOFS: [Dof; 3] = [
    dof("Raise thigh forward (flexion)", NX, -30.0, 130.0),
    dof("Out to the side (abduction)", Vec3::Z, -30.0, 60.0),
    dof("Twist inward (internal rotation)", NY, -45.0, 45.0),
];
const KNEE_DOFS: [Dof; 1] = [dof("Bend knee", Vec3::X, 0.0, 150.0)];
const ANKLE_DOFS: [Dof; 2] = [
    dof("Point toes (plantarflexion)", Vec3::X, -25.0, 90.0),
    dof("Sole inward (inversion)", NZ, -25.0, 35.0),
];

pub struct SegmentDef {
    pub key: &'static str,
    pub label: &'static str,
    pub joint: &'static str,
    pub parent: Option<usize>,
    pub side: Side,
    pub kind: Kind,
    pub dofs: &'static [Dof],
}

impl SegmentDef {
    /// Rotation axis of dof `i`, mirrored for the right side.
    pub fn dof_axis(&self, i: usize) -> Vec3 {
        let a = self.dofs[i].axis;
        match self.side {
            Side::Right => Vec3::new(a.x, -a.y, -a.z),
            _ => a,
        }
    }

    /// Joint rotation in the parent's frame: `R = R0 · R1 · R2`.
    pub fn joint_rotation(&self, angles_deg: &[f32; 3]) -> Quat {
        let mut q = Quat::IDENTITY;
        for (i, _) in self.dofs.iter().enumerate() {
            q *= Quat::from_axis_angle(self.dof_axis(i), angles_deg[i].to_radians());
        }
        q
    }
}

const fn def(
    key: &'static str,
    label: &'static str,
    joint: &'static str,
    parent: Option<usize>,
    side: Side,
    kind: Kind,
    dofs: &'static [Dof],
) -> SegmentDef {
    SegmentDef { key, label, joint, parent, side, kind, dofs }
}

use seg::*;
use Kind as K;
use Side::{Center as C, Left as L, Right as R};

/// Parents always come before children, so forward kinematics is a single pass.
pub static SEGMENTS: [SegmentDef; SEGMENT_COUNT] = [
    def("pelvis", "Pelvis", "Body", None, C, K::Pelvis, &[]),
    def("torso", "Torso", "Spine", Some(PELVIS), C, K::Torso, &TORSO_DOFS),
    def("head", "Head", "Neck", Some(TORSO), C, K::Head, &HEAD_DOFS),
    def("upper_arm_l", "Upper arm L", "Shoulder L", Some(TORSO), L, K::UpperArm, &SHOULDER_DOFS),
    def("forearm_l", "Forearm L", "Elbow L", Some(UPPER_ARM_L), L, K::Forearm, &ELBOW_DOFS),
    def("hand_l", "Hand L", "Wrist L", Some(FOREARM_L), L, K::Hand, &WRIST_DOFS),
    def("upper_arm_r", "Upper arm R", "Shoulder R", Some(TORSO), R, K::UpperArm, &SHOULDER_DOFS),
    def("forearm_r", "Forearm R", "Elbow R", Some(UPPER_ARM_R), R, K::Forearm, &ELBOW_DOFS),
    def("hand_r", "Hand R", "Wrist R", Some(FOREARM_R), R, K::Hand, &WRIST_DOFS),
    def("thigh_l", "Thigh L", "Hip L", Some(PELVIS), L, K::Thigh, &HIP_DOFS),
    def("shank_l", "Shin L", "Knee L", Some(THIGH_L), L, K::Shank, &KNEE_DOFS),
    def("foot_l", "Foot L", "Ankle L", Some(SHANK_L), L, K::Foot, &ANKLE_DOFS),
    def("thigh_r", "Thigh R", "Hip R", Some(PELVIS), R, K::Thigh, &HIP_DOFS),
    def("shank_r", "Shin R", "Knee R", Some(THIGH_R), R, K::Shank, &KNEE_DOFS),
    def("foot_r", "Foot R", "Ankle R", Some(SHANK_R), R, K::Foot, &ANKLE_DOFS),
];

/// Index of the mirror-image segment (itself for midline segments).
pub fn mirror_of(i: usize) -> usize {
    match i {
        UPPER_ARM_L..=HAND_L => i + 3,
        UPPER_ARM_R..=HAND_R => i - 3,
        THIGH_L..=FOOT_L => i + 3,
        THIGH_R..=FOOT_R => i - 3,
        _ => i,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parents_precede_children() {
        for (i, s) in SEGMENTS.iter().enumerate() {
            if let Some(p) = s.parent {
                assert!(p < i, "{} has parent after it", s.key);
            }
        }
    }

    #[test]
    fn mirrored_abduction_is_symmetric() {
        let a = [0.0, 45.0, 0.0];
        let down = Vec3::NEG_Y;
        let l = SEGMENTS[UPPER_ARM_L].joint_rotation(&a) * down;
        let r = SEGMENTS[UPPER_ARM_R].joint_rotation(&a) * down;
        assert!(l.x > 0.5 && r.x < -0.5);
        assert!((l.x + r.x).abs() < 1e-5 && (l.y - r.y).abs() < 1e-5);
    }

    #[test]
    fn flexion_raises_arm_forward() {
        let up = SEGMENTS[UPPER_ARM_L].joint_rotation(&[90.0, 0.0, 0.0]) * Vec3::NEG_Y;
        assert!(up.z > 0.99, "{up:?}");
        let knee = SEGMENTS[SHANK_L].joint_rotation(&[90.0, 0.0, 0.0]) * Vec3::NEG_Y;
        assert!(knee.z < -0.99, "knee should bend backwards: {knee:?}");
    }
}
