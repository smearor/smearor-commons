//! Two-dimensional similarity transforms - rotation, uniform scale
//! and translation around anchor points.
//!
//! [`SimilarityTransform`] and [`RigidTransform`] are *fitted*:
//! least-squares-computed from corresponding point sets (gesture
//! tracking, marker detection); the rigid variant pins the scale to
//! `1` for same-unit correspondences.
//! [`CenteredTransform`] is *declared*: an author-specified
//! placement spec for a child extent centered on a point.
//! [`QuarterTurnView`] is the discrete sibling: the screen↔content
//! mapping of a rotatable table whose turn only ever lands on a
//! [`QuarterTurn`].

#[cfg(feature = "gtk4")]
mod centered;
mod fit;
mod quarter_turn_view;
mod rigid;
mod similarity;

#[cfg(feature = "gtk4")]
pub use centered::CenteredTransform;
pub use fit::FitTransform;
pub use quarter_turn_view::QuarterTurnView;
pub use rigid::RigidTransform;
pub use similarity::SimilarityTransform;
