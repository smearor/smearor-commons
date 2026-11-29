//! Joint types — the constraint primitive binding two bodies through
//! local anchor points: `Spring` springs them together, `Rigid`/
//! `Hinge`/`Slide`/`Distance` are declared for phase MS2's solved
//! constraints.

mod anchor;
mod joint;
mod joint_arena;
mod joint_capture;
mod joint_id;
mod joint_kind;
mod spring_config;
mod spring_damping;
mod stiffness;

pub use joint::Joint;
pub use joint_id::JointId;
pub use joint_kind::JointKind;
pub use spring_config::SpringConfig;
pub use spring_damping::SpringDamping;
pub use stiffness::Stiffness;

pub(crate) use anchor::world_anchor;
pub(crate) use joint_arena::JointArena;
pub(crate) use joint_capture::JointCapture;
