//! Hydrodrag core: parametric swimmer body, forward kinematics and a real-time
//! drag estimate. No rendering dependencies, so it can be unit-tested and reused
//! (desktop app, WASM web demo).

pub mod body;
pub mod drag;
pub mod kinematics;
pub mod pose;
pub mod skeleton;
pub mod stroke;
pub mod stroke_presets;

pub use body::{BodyModel, BodyParams};
pub use drag::{CurvePoint, DragReport, DragSolver, Dynamics, FlowParams, Prepared, SegmentForces, SegmentMotion};
pub use kinematics::{Attitude, BodyState, JointRotations, solve, solve_rotations};
pub use pose::{Pose, Preset, Scenario, presets};
pub use skeleton::{SEGMENTS, SEGMENT_COUNT, seg};
pub use stroke::{CycleOptions, CyclePoint, CycleReport, Keyframe, MotionFrame, Stroke, analyze_cycle, motion_at, solve_frame};
pub use stroke_presets::stroke_presets;
