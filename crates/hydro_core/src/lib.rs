//! Hydrodrag core: parametric swimmer body, forward kinematics and a real-time
//! drag estimate. No rendering dependencies, so it can be unit-tested and reused
//! (desktop app, WASM web demo).

pub mod body;
pub mod drag;
pub mod kinematics;
pub mod pose;
pub mod skeleton;

pub use body::{BodyModel, BodyParams};
pub use drag::{CurvePoint, DragReport, DragSolver, FlowParams, SegmentForces};
pub use kinematics::{Attitude, BodyState, solve};
pub use pose::{Pose, Preset, Scenario, presets};
pub use skeleton::{SEGMENTS, SEGMENT_COUNT, seg};
