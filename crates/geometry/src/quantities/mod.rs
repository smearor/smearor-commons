//! Scalar quantity newtypes - measured values with semantics.
//!
//! Unlike the coordinate-space tags in [`crate::units`] (which mark
//! which space a `Vec2<U>` lives in), these types wrap plain `f64`
//! scalars so quantities cannot be confused with each other or with
//! raw numbers flowing through the pipeline: an [`AspectRatio`], a
//! [`ScaleFactor`] and a [`RotationRad`] all contain `f64` yet are
//! never interchangeable.

mod aspect_ratio;
mod eighth_turn;
mod factor;
mod fraction;
mod interval;
mod quarter_turn;
mod rotation;
mod rotation_direction;
mod rotation_rad;
mod scale_factor;
mod sixth_turn;
mod smoothing_alpha;
mod step;
mod turn;

pub use aspect_ratio::AspectRatio;
pub use eighth_turn::EighthTurn;
pub use factor::Factor;
pub use fraction::Fraction;
pub use interval::Interval;
pub use quarter_turn::QuarterTurn;
pub use rotation::Rotation;
pub use rotation_direction::RotationDirection;
pub use rotation_rad::RotationRad;
pub use scale_factor::ScaleFactor;
pub use sixth_turn::SixthTurn;
pub use smoothing_alpha::SmoothingAlpha;
pub use step::Step;
pub use turn::Turn;
