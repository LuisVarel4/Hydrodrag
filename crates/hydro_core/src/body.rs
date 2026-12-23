//! Parametric body: segment sizes from height and mass, segment surface shapes,
//! and the surface sample grid that is shared by the renderer and the drag model.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::skeleton::{Kind, SEGMENTS, SEGMENT_COUNT, Side, seg};

/// Body density used to turn segment mass into volume (kg/m³). Swimmers with
/// air in the lungs are close to neutrally buoyant.
pub const BODY_DENSITY: f32 = 1000.0;

/// Surface sample grid resolution per segment.
pub const RINGS: usize = 16;
pub const AROUND: usize = 24;
pub const SAMPLES_PER_SEGMENT: usize = (RINGS + 1) * AROUND;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BodyParams {
    pub height_m: f32,
    pub mass_kg: f32,
    /// Multipliers on the standard segment lengths.
    pub arm_scale: f32,
    pub leg_scale: f32,
    pub torso_scale: f32,
    pub shoulder_scale: f32,
}

impl Default for BodyParams {
    fn default() -> Self {
        Self {
            height_m: 1.85,
            mass_kg: 78.0,
            arm_scale: 1.0,
            leg_scale: 1.0,
            torso_scale: 1.0,
            shoulder_scale: 1.0,
        }
    }
}

impl BodyParams {
    pub fn clamped(mut self) -> Self {
        self.height_m = self.height_m.clamp(1.2, 2.3);
        self.mass_kg = self.mass_kg.clamp(30.0, 160.0);
        self.arm_scale = self.arm_scale.clamp(0.8, 1.25);
        self.leg_scale = self.leg_scale.clamp(0.8, 1.25);
        self.torso_scale = self.torso_scale.clamp(0.8, 1.25);
        self.shoulder_scale = self.shoulder_scale.clamp(0.8, 1.3);
        self
    }
}

/// A segment's surface: an elliptic tube along `axis` whose radius follows a
/// super-ellipse profile (rounded ends) times a linear taper. Defined in the
/// segment's rest frame with the proximal joint at the origin.
#[derive(Clone, Copy, Debug)]
pub struct SegmentShape {
    pub axis: Vec3,
    /// Direction of the `a` semi-axis (width); `tdir = axis × wdir` carries `b`.
    pub wdir: Vec3,
    pub tdir: Vec3,
    /// Joint-to-joint length.
    pub length: f32,
    /// How far the surface extends past the proximal / distal joint.
    pub over0: f32,
    pub over1: f32,
    pub a: f32,
    pub b: f32,
    pub taper0: f32,
    pub taper1: f32,
    pub exponent: f32,
}

impl SegmentShape {
    pub fn total_len(&self) -> f32 {
        self.length + self.over0 + self.over1
    }

    /// Radius multiplier at parameter `u ∈ [0, 1]` along the extended length.
    pub fn radius_scale(&self, u: f32) -> f32 {
        let x = (2.0 * u - 1.0).abs().min(1.0);
        let prof = (1.0 - x.powf(self.exponent)).max(0.0).powf(1.0 / self.exponent);
        prof * (self.taper0 + (self.taper1 - self.taper0) * u)
    }

    pub fn along(&self, u: f32) -> f32 {
        -self.over0 + u * self.total_len()
    }

    pub fn local_point(&self, u: f32, phi: f32) -> Vec3 {
        let k = self.radius_scale(u);
        self.axis * self.along(u)
            + self.wdir * (self.a * k * phi.cos())
            + self.tdir * (self.b * k * phi.sin())
    }

    /// Is local point `q` inside the surface, shrunk by `margin` (0..1)?
    pub fn contains_local(&self, q: Vec3, margin: f32) -> bool {
        let u = (q.dot(self.axis) + self.over0) / self.total_len();
        if u <= 0.0 || u >= 1.0 {
            return false;
        }
        // Cheap reject against the widest cross-section before the powf profile.
        let x = q.dot(self.wdir) / self.a;
        let z = q.dot(self.tdir) / self.b;
        let kmax = self.taper0.max(self.taper1) * margin;
        if x * x + z * z >= kmax * kmax {
            return false;
        }
        let k = self.radius_scale(u) * margin;
        if k < 1e-5 {
            return false;
        }
        let x = q.dot(self.wdir) / (self.a * k);
        let z = q.dot(self.tdir) / (self.b * k);
        x * x + z * z < 1.0
    }

    /// `∫ k(u)² du` and `∫ along(u) k(u)² du` over the extended length.
    fn profile_moments(&self) -> (f32, f32) {
        const N: usize = 256;
        let (mut m0, mut m1) = (0.0, 0.0);
        for i in 0..N {
            let u = (i as f32 + 0.5) / N as f32;
            let k2 = self.radius_scale(u).powi(2);
            m0 += k2;
            m1 += k2 * self.along(u);
        }
        (m0 / N as f32, m1 / N as f32)
    }

    pub fn volume(&self) -> f32 {
        std::f32::consts::PI * self.a * self.b * self.total_len() * self.profile_moments().0
    }

    /// Volume centroid in the segment's local frame.
    pub fn centroid_local(&self) -> Vec3 {
        let (m0, m1) = self.profile_moments();
        self.axis * (m1 / m0)
    }

    /// Radius of a sphere around `centroid_local` enclosing the surface.
    pub fn bounding_radius(&self) -> f32 {
        let c = self.centroid_local().dot(self.axis);
        let half = (self.along(0.0) - c).abs().max((self.along(1.0) - c).abs());
        let r = self.a.max(self.b) * self.taper0.max(self.taper1);
        (half * half + r * r).sqrt()
    }
}

/// Per-kind anthropometric shape description.
struct KindSpec {
    /// Fraction of body mass (de Leva 1996, male).
    mass_frac: f32,
    /// Thickness / width of the cross-section.
    aspect: f32,
    taper0: f32,
    taper1: f32,
    exponent: f32,
    /// Overhangs as a multiple of the width semi-axis `a`.
    over0_k: f32,
    over1_k: f32,
    /// Width direction in the rest frame.
    wdir: Vec3,
}

fn kind_spec(kind: Kind) -> KindSpec {
    let (mass_frac, aspect, taper0, taper1, exponent, over0_k, over1_k, wdir) = match kind {
        Kind::Pelvis => (0.1117, 0.72, 1.0, 0.92, 3.0, 1.1, 0.5, Vec3::X),
        Kind::Abdomen => (0.1633, 0.62, 0.94, 0.98, 4.0, 0.25, 0.25, Vec3::X),
        Kind::Torso => (0.1596, 0.62, 0.96, 1.06, 4.0, 0.25, 0.4, Vec3::X),
        Kind::Head => (0.0694, 1.15, 0.7, 1.0, 2.2, 0.1, 0.0, Vec3::X),
        Kind::UpperArm => (0.0271, 1.0, 1.05, 0.85, 4.0, 0.6, 0.4, Vec3::X),
        Kind::Forearm => (0.0162, 0.8, 1.1, 0.75, 4.0, 0.4, 0.3, Vec3::Z),
        Kind::Hand => (0.0061, 0.32, 1.0, 0.85, 3.0, 0.3, 0.0, Vec3::Z),
        Kind::Thigh => (0.1416, 1.0, 1.2, 0.75, 4.0, 0.35, 0.35, Vec3::X),
        Kind::Shank => (0.0433, 0.92, 1.1, 0.65, 4.0, 0.35, 0.3, Vec3::X),
        Kind::Foot => (0.0137, 0.55, 1.0, 0.8, 3.0, 0.9, 0.05, Vec3::X),
    };
    KindSpec { mass_frac, aspect, taper0, taper1, exponent, over0_k, over1_k, wdir }
}

/// Surface samples of one segment in its local frame. Vertex `j * AROUND + i`
/// is ring `j` (0 = proximal pole), angle `i`.
#[derive(Clone, Debug, Default)]
pub struct SurfaceTemplate {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub areas: Vec<f32>,
    pub indices: Vec<u32>,
}

impl SurfaceTemplate {
    fn build(s: &SegmentShape) -> Self {
        use std::f32::consts::{PI, TAU};
        let mut t = SurfaceTemplate::default();
        let us: Vec<f32> = (0..=RINGS)
            .map(|j| 0.5 * (1.0 - (PI * j as f32 / RINGS as f32).cos()))
            .collect();
        let dphi = TAU / AROUND as f32;
        let total = s.total_len();
        for j in 0..=RINGS {
            let u = us[j];
            let du_cell = 0.5 * (us[(j + 1).min(RINGS)] - us[j.saturating_sub(1)]);
            let k = s.radius_scale(u);
            let h = 1e-3;
            let dk = (s.radius_scale((u + h).min(1.0)) - s.radius_scale((u - h).max(0.0)))
                / ((u + h).min(1.0) - (u - h).max(0.0));
            for i in 0..AROUND {
                let phi = i as f32 * dphi;
                let radial = s.wdir * (s.a * phi.cos()) + s.tdir * (s.b * phi.sin());
                let dp_du = s.axis * total + radial * dk;
                let dp_dphi = (s.wdir * (-s.a * phi.sin()) + s.tdir * (s.b * phi.cos())) * k;
                let c = dp_dphi.cross(dp_du);
                let pole = j == 0 || j == RINGS || k < 1e-4;
                let n = if pole || c.length_squared() < 1e-14 {
                    if u < 0.5 { -s.axis } else { s.axis }
                } else {
                    let n = c.normalize();
                    if n.dot(radial) < 0.0 { -n } else { n }
                };
                t.positions.push(s.local_point(u, phi));
                t.normals.push(n);
                t.areas.push(c.length() * du_cell * dphi);
            }
        }
        for j in 0..RINGS {
            for i in 0..AROUND {
                let i1 = (i + 1) % AROUND;
                let v00 = (j * AROUND + i) as u32;
                let v01 = (j * AROUND + i1) as u32;
                let v10 = ((j + 1) * AROUND + i) as u32;
                let v11 = ((j + 1) * AROUND + i1) as u32;
                t.indices.extend_from_slice(&[v00, v01, v11, v00, v11, v10]);
            }
        }
        t
    }
}

/// Everything about the body that does not depend on pose.
#[derive(Clone, Debug)]
pub struct BodyModel {
    pub params: BodyParams,
    pub shapes: [SegmentShape; SEGMENT_COUNT],
    /// Proximal joint position relative to the parent's joint, rest body frame.
    pub offsets: [Vec3; SEGMENT_COUNT],
    pub surfaces: Vec<SurfaceTemplate>,
    pub volumes: [f32; SEGMENT_COUNT],
    pub centroids: [Vec3; SEGMENT_COUNT],
}

impl BodyModel {
    pub fn new(params: BodyParams) -> Self {
        let p = params.clamped();
        let h = p.height_m;
        let (ts, arm, leg, sh) = (p.torso_scale, p.arm_scale, p.leg_scale, p.shoulder_scale);

        // Joint-to-joint lengths (fractions of height: Winter / Drillis-Contini).
        let foot_dir = Vec3::new(0.0, -0.2, 1.0).normalize();
        let mut axis = [Vec3::NEG_Y; SEGMENT_COUNT];
        let mut length = [0.0f32; SEGMENT_COUNT];
        let mut offsets = [Vec3::ZERO; SEGMENT_COUNT];
        for (i, d) in SEGMENTS.iter().enumerate() {
            let x_sign = if d.side == Side::Right { -1.0 } else { 1.0 };
            let (ax, len, off) = match d.kind {
                Kind::Pelvis => (Vec3::Y, 0.07 * h, Vec3::ZERO),
                Kind::Abdomen => (Vec3::Y, 0.1 * h * ts, Vec3::new(0.0, 0.07 * h, 0.0)),
                Kind::Torso => (Vec3::Y, 0.118 * h * ts, Vec3::new(0.0, 0.1 * h * ts, 0.0)),
                Kind::Head => (Vec3::Y, 0.182 * h, Vec3::new(0.0, 0.118 * h * ts, 0.0)),
                Kind::UpperArm => (
                    Vec3::NEG_Y,
                    0.186 * h * arm,
                    Vec3::new(x_sign * 0.105 * h * sh, 0.105 * h * ts, 0.0),
                ),
                Kind::Forearm => (Vec3::NEG_Y, 0.146 * h * arm, Vec3::new(0.0, -0.186 * h * arm, 0.0)),
                Kind::Hand => (Vec3::NEG_Y, 0.108 * h * arm, Vec3::new(0.0, -0.146 * h * arm, 0.0)),
                Kind::Thigh => (Vec3::NEG_Y, 0.245 * h * leg, Vec3::new(x_sign * 0.05 * h, 0.0, 0.0)),
                Kind::Shank => (Vec3::NEG_Y, 0.246 * h * leg, Vec3::new(0.0, -0.245 * h * leg, 0.0)),
                Kind::Foot => (foot_dir, 0.13 * h, Vec3::new(0.0, -0.246 * h * leg, 0.0)),
            };
            axis[i] = ax;
            length[i] = len;
            offsets[i] = off;
        }

        let shapes: [SegmentShape; SEGMENT_COUNT] = std::array::from_fn(|i| {
            let spec = kind_spec(SEGMENTS[i].kind);
            let volume = spec.mass_frac * p.mass_kg / BODY_DENSITY;
            let tdir = axis[i].cross(spec.wdir).normalize();
            let mut s = SegmentShape {
                axis: axis[i],
                wdir: spec.wdir,
                tdir,
                length: length[i],
                over0: 0.0,
                over1: 0.0,
                a: 0.05,
                b: 0.05 * spec.aspect,
                taper0: spec.taper0,
                taper1: spec.taper1,
                exponent: spec.exponent,
            };
            // Overhangs depend on the radius, which depends on the total length.
            for _ in 0..4 {
                s.over0 = spec.over0_k * s.a;
                s.over1 = spec.over1_k * s.a;
                let unit = SegmentShape { a: 1.0, b: spec.aspect, ..s };
                s.a = (volume / unit.volume()).sqrt();
                s.b = s.a * spec.aspect;
            }
            s
        });

        let surfaces = shapes.iter().map(SurfaceTemplate::build).collect();
        let volumes = std::array::from_fn(|i| shapes[i].volume());
        let centroids = std::array::from_fn(|i| shapes[i].centroid_local());
        Self { params: p, shapes, offsets, surfaces, volumes, centroids }
    }

    pub fn sample_count(&self) -> usize {
        SEGMENT_COUNT * SAMPLES_PER_SEGMENT
    }

    /// Approximate standing height of the generated model (for UI display).
    pub fn model_height(&self) -> f32 {
        let s = &self.shapes;
        self.offsets[seg::ABDOMEN].y
            + self.offsets[seg::TORSO].y
            + self.offsets[seg::HEAD].y
            + s[seg::HEAD].length
            + self.offsets[seg::SHANK_L].y.abs()
            + self.offsets[seg::FOOT_L].y.abs()
            + 0.039 * self.params.height_m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_match_mass() {
        let m = BodyModel::new(BodyParams::default());
        let v: f32 = m.volumes.iter().sum();
        let expected = 0.9998 * 78.0 / BODY_DENSITY; // mass fractions sum to ~1
        assert!((v - expected).abs() / expected < 0.02, "{v} vs {expected}");
    }

    #[test]
    fn segment_widths_are_plausible() {
        let m = BodyModel::new(BodyParams::default());
        let head_width = 2.0 * m.shapes[seg::HEAD].a;
        let thigh_width = 2.0 * m.shapes[seg::THIGH_L].a * m.shapes[seg::THIGH_L].taper0;
        assert!((0.12..0.22).contains(&head_width), "head {head_width}");
        assert!((0.12..0.25).contains(&thigh_width), "thigh {thigh_width}");
    }

    #[test]
    fn normals_point_outward_and_area_is_sane() {
        let m = BodyModel::new(BodyParams::default());
        let mut area = 0.0;
        for (si, t) in m.surfaces.iter().enumerate() {
            let c = m.centroids[si];
            let shape = &m.shapes[si];
            for (k, (p, n)) in t.positions.iter().zip(&t.normals).enumerate() {
                let along = shape.axis * p.dot(shape.axis);
                let radial = *p - along;
                if radial.length() > 1e-3 && k % AROUND == 0 {
                    assert!(n.dot(radial) > 0.0, "inward normal on {}", SEGMENTS[si].key);
                }
                let _ = c;
            }
            area += t.areas.iter().sum::<f32>();
        }
        // Total (overlapping) segment area; real body surface is ~1.9-2.1 m².
        assert!((1.6..3.2).contains(&area), "area {area}");
    }
}
