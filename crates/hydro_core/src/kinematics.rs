//! Forward kinematics: pose + attitude -> world transform of every segment.
//!
//! World frame (matches Bevy): +X is the swimming direction, +Y up, water
//! surface at `y = 0`. A swimmer with zero attitude lies prone: head toward +X,
//! face toward −Y (the pool floor), left side toward −Z.

use glam::{Mat3, Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::body::BodyModel;
use crate::pose::Pose;
use crate::skeleton::{SEGMENTS, SEGMENT_COUNT};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attitude {
    /// Head up (+) / head down (−), degrees.
    pub pitch_deg: f32,
    /// Roll about the long axis, + rolls the left side up, degrees.
    pub roll_deg: f32,
    /// Heading change, + turns toward the swimmer's left, degrees.
    pub yaw_deg: f32,
    /// Depth of the body's volume centre below the surface (m).
    pub depth_m: f32,
}

impl Default for Attitude {
    fn default() -> Self {
        Self { pitch_deg: 0.0, roll_deg: 0.0, yaw_deg: 0.0, depth_m: 0.6 }
    }
}

/// Rotation that takes the anatomical body frame to the prone swimming frame.
pub fn prone_basis() -> Quat {
    // body +X (left) -> world −Z, body +Y (head) -> world +X, body +Z (face) -> world −Y
    Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y))
}

pub fn attitude_rotation(att: &Attitude) -> Quat {
    Quat::from_rotation_y(att.yaw_deg.to_radians())
        * Quat::from_rotation_z(att.pitch_deg.to_radians())
        * Quat::from_rotation_x(att.roll_deg.to_radians())
}

#[derive(Clone, Copy, Debug)]
pub struct BodyState {
    /// World position of each segment's proximal joint (its local origin).
    pub seg_pos: [Vec3; SEGMENT_COUNT],
    /// World rotation of each segment's local frame.
    pub seg_rot: [Quat; SEGMENT_COUNT],
    /// World position of the body's volume centre.
    pub center: Vec3,
}

impl BodyState {
    pub fn to_world(&self, seg: usize, local: Vec3) -> Vec3 {
        self.seg_pos[seg] + self.seg_rot[seg] * local
    }

    /// World position of a joint by segment index (the segment's proximal end).
    pub fn joint(&self, seg: usize) -> Vec3 {
        self.seg_pos[seg]
    }
}

/// Each joint's rotation in its parent's frame.
pub type JointRotations = [Quat; SEGMENT_COUNT];

pub fn joint_rotations(pose: &Pose) -> JointRotations {
    std::array::from_fn(|i| SEGMENTS[i].joint_rotation(&pose.angles[i]))
}

pub fn solve(model: &BodyModel, pose: &Pose, att: &Attitude) -> BodyState {
    solve_rotations(model, &joint_rotations(pose), att)
}

/// Forward kinematics from joint rotations instead of angles (used by the
/// stroke animation, which interpolates rotations).
pub fn solve_rotations(model: &BodyModel, joints: &JointRotations, att: &Attitude) -> BodyState {
    let mut pos = [Vec3::ZERO; SEGMENT_COUNT];
    let mut rot = [Quat::IDENTITY; SEGMENT_COUNT];
    for (i, d) in SEGMENTS.iter().enumerate() {
        if let Some(p) = d.parent {
            pos[i] = pos[p] + rot[p] * model.offsets[i];
            rot[i] = (rot[p] * joints[i]).normalize();
        }
    }
    let total_vol: f32 = model.volumes.iter().sum();
    let cov = (0..SEGMENT_COUNT)
        .map(|i| (pos[i] + rot[i] * model.centroids[i]) * model.volumes[i])
        .sum::<Vec3>()
        / total_vol;

    let r = attitude_rotation(att) * prone_basis();
    let center = Vec3::new(0.0, -att.depth_m, 0.0);
    let seg_pos = std::array::from_fn(|i| center + r * (pos[i] - cov));
    let seg_rot = std::array::from_fn(|i| (r * rot[i]).normalize());
    BodyState { seg_pos, seg_rot, center }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::BodyParams;
    use crate::skeleton::seg;

    #[test]
    fn prone_body_points_head_forward() {
        let m = BodyModel::new(BodyParams::default());
        let s = solve(&m, &Pose::default(), &Attitude::default());
        let head = s.joint(seg::HEAD);
        let ankle = s.joint(seg::FOOT_L);
        assert!(head.x > ankle.x + 1.0, "head {head:?} ankle {ankle:?}");
        assert!((s.center.y + 0.6).abs() < 1e-5);
        // Left shoulder is on the −Z side.
        assert!(s.joint(seg::UPPER_ARM_L).z < 0.0);
        // Face (body +Z) points down.
        let face = s.seg_rot[seg::HEAD] * Vec3::Z;
        assert!(face.y < -0.99);
    }

    #[test]
    fn pitch_raises_head() {
        let m = BodyModel::new(BodyParams::default());
        let att = Attitude { pitch_deg: 20.0, ..Default::default() };
        let s = solve(&m, &Pose::default(), &att);
        assert!(s.joint(seg::HEAD).y > s.joint(seg::FOOT_L).y);
    }
}
