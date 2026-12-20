//! Joint angles, presets, and the saveable scenario file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::body::BodyParams;
use crate::kinematics::Attitude;
use crate::skeleton::{SEGMENTS, SEGMENT_COUNT, mirror_of, seg};

/// Joint angles in degrees, `angles[segment][dof]`, for each segment's proximal joint.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(from = "PoseRepr", into = "PoseRepr")]
pub struct Pose {
    pub angles: [[f32; 3]; SEGMENT_COUNT],
}

type PoseRepr = BTreeMap<String, Vec<f32>>;

impl From<PoseRepr> for Pose {
    fn from(map: PoseRepr) -> Self {
        let mut pose = Pose::default();
        for (i, d) in SEGMENTS.iter().enumerate() {
            if let Some(v) = map.get(d.key) {
                for (k, a) in v.iter().take(d.dofs.len()).enumerate() {
                    pose.angles[i][k] = *a;
                }
            }
        }
        pose.clamp();
        pose
    }
}

impl From<Pose> for PoseRepr {
    fn from(p: Pose) -> Self {
        SEGMENTS
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.dofs.is_empty())
            .map(|(i, d)| (d.key.to_string(), p.angles[i][..d.dofs.len()].to_vec()))
            .collect()
    }
}

impl Pose {
    pub fn clamp(&mut self) {
        for (i, d) in SEGMENTS.iter().enumerate() {
            for (k, dof) in d.dofs.iter().enumerate() {
                self.angles[i][k] = self.angles[i][k].clamp(dof.min, dof.max);
            }
            for k in d.dofs.len()..3 {
                self.angles[i][k] = 0.0;
            }
        }
    }

    /// Set a segment and its mirror image to the same angles.
    pub fn set_both(&mut self, left: usize, angles: [f32; 3]) -> &mut Self {
        self.angles[left] = angles;
        self.angles[mirror_of(left)] = angles;
        self
    }

    pub fn set(&mut self, s: usize, angles: [f32; 3]) -> &mut Self {
        self.angles[s] = angles;
        self
    }

    /// Copy one side onto the other (mirror).
    pub fn mirror_from(&mut self, left_side: bool) {
        for i in 0..SEGMENT_COUNT {
            let m = mirror_of(i);
            let is_left = matches!(SEGMENTS[i].side, crate::skeleton::Side::Left);
            if m != i && is_left == left_side {
                self.angles[m] = self.angles[i];
            }
        }
    }
}

/// Everything needed to reproduce a view: saved and loaded as JSON.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scenario {
    pub name: String,
    pub body: BodyParams,
    pub pose: Pose,
    pub attitude: Attitude,
    pub speed_mps: f32,
}

impl Default for Scenario {
    fn default() -> Self {
        let p = &presets()[0];
        Self {
            name: p.name.to_string(),
            body: BodyParams::default(),
            pose: p.pose.clone(),
            attitude: p.attitude,
            speed_mps: 2.0,
        }
    }
}

impl Scenario {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("scenario serializes")
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        let mut sc: Scenario = serde_json::from_str(s)?;
        sc.body = sc.body.clamped();
        sc.speed_mps = sc.speed_mps.clamp(0.0, 3.0);
        sc.pose.clamp();
        Ok(sc)
    }
}

pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub pose: Pose,
    pub attitude: Attitude,
}

fn streamline() -> Pose {
    let mut p = Pose::default();
    p.set_both(seg::UPPER_ARM_L, [180.0, -13.0, 0.0])
        .set_both(seg::FOREARM_L, [0.0, 90.0, 0.0])
        .set_both(seg::FOOT_L, [75.0, 10.0, 0.0]);
    p
}

pub fn presets() -> Vec<Preset> {
    let deep = Attitude::default();
    let surface = Attitude { depth_m: 0.15, ..deep };

    let tight = streamline();

    let mut head_up = streamline();
    head_up.set(seg::HEAD, [-35.0, 0.0, 0.0]);

    let mut loose = Pose::default();
    loose
        .set_both(seg::UPPER_ARM_L, [170.0, 12.0, 0.0])
        .set_both(seg::FOREARM_L, [15.0, 60.0, 0.0])
        .set_both(seg::HAND_L, [20.0, 0.0, 0.0])
        .set_both(seg::SHANK_L, [15.0, 0.0, 0.0])
        .set_both(seg::FOOT_L, [30.0, 0.0, 0.0]);

    let mut sides = Pose::default();
    sides.set_both(seg::FOOT_L, [70.0, 10.0, 0.0]);

    let mut kick = streamline();
    kick.set_both(seg::THIGH_L, [25.0, 0.0, 0.0]).set_both(seg::SHANK_L, [70.0, 0.0, 0.0]);

    let mut catch_pose = Pose::default();
    catch_pose
        .set(seg::UPPER_ARM_L, [175.0, -5.0, 0.0])
        .set(seg::FOREARM_L, [0.0, 90.0, 0.0])
        .set(seg::UPPER_ARM_R, [0.0, 5.0, 0.0])
        .set(seg::HEAD, [0.0, 0.0, 0.0])
        .set_both(seg::FOOT_L, [65.0, 5.0, 0.0]);

    let mut t_pose = Pose::default();
    t_pose.set_both(seg::UPPER_ARM_L, [0.0, 90.0, 0.0]);

    vec![
        Preset {
            name: "Tight streamline",
            description: "Arms squeezed behind the head, hands stacked, toes pointed. Glide depth 0.6 m.",
            pose: tight.clone(),
            attitude: deep,
        },
        Preset {
            name: "Streamline at surface",
            description: "Same streamline, but at the surface: wave drag appears.",
            pose: tight,
            attitude: surface,
        },
        Preset {
            name: "Streamline, head up",
            description: "Looking forward instead of down: the head leaves the arm shadow.",
            pose: head_up,
            attitude: deep,
        },
        Preset {
            name: "Loose streamline",
            description: "Arms apart, bent elbows and wrists, toes not pointed.",
            pose: loose,
            attitude: deep,
        },
        Preset {
            name: "Arms at sides",
            description: "Glide with arms along the body (breaststroke pull-out position).",
            pose: sides,
            attitude: deep,
        },
        Preset {
            name: "Streamline, knees bent",
            description: "Streamline with the knees dropped as in the start of a kick.",
            pose: kick,
            attitude: deep,
        },
        Preset {
            name: "Freestyle glide (one arm)",
            description: "Lead arm extended, other arm at the side, at the surface.",
            pose: catch_pose,
            attitude: Attitude { depth_m: 0.15, roll_deg: 0.0, ..deep },
        },
        Preset {
            name: "T-pose",
            description: "Arms out to the sides: a big frontal area for comparison.",
            pose: t_pose,
            attitude: deep,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_round_trips_through_json() {
        let mut sc = Scenario::default();
        sc.pose.angles[seg::HEAD][0] = -20.0;
        sc.speed_mps = 1.7;
        let back = Scenario::from_json(&sc.to_json()).unwrap();
        assert_eq!(sc, back);
    }

    #[test]
    fn presets_are_within_limits() {
        for p in presets() {
            let mut c = p.pose.clone();
            c.clamp();
            assert_eq!(c, p.pose, "preset {} exceeds joint limits", p.name);
        }
    }
}
