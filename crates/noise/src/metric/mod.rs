//! `Metric` - the distance metric a Worley field measures in.
//!
//! Two ways to pick one: the metric *types* fix the choice at compile
//! time - unit markers ([`Euclidean`], [`EuclideanSquared`],
//! [`Manhattan`], [`Chebyshev`], [`Hybrid`]) stay `Eq`-able,
//! [`Minkowski`] carries its exponent - and [`MetricKind`] selects at
//! runtime, serde-friendly.

mod chebyshev;
mod euclidean;
mod euclidean_squared;
mod exponent;
mod hybrid;
mod kind;
mod manhattan;
mod minkowski;

pub use chebyshev::Chebyshev;
pub use euclidean::Euclidean;
pub use euclidean_squared::EuclideanSquared;
pub use exponent::Exponent;
pub use hybrid::Hybrid;
pub use kind::MetricKind;
pub use manhattan::Manhattan;
pub use minkowski::Minkowski;

use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// The distance metric a [`crate::Worley2D`]/[`crate::Worley3D`]
/// field measures feature-point distances in.
pub trait Metric {
    /// The metric's display name - for serde error messages and
    /// schema names.
    const NAME: &'static str;

    /// This metric's runtime kind - `MetricKind::Manhattan` for
    /// `Manhattan`.
    fn kind(&self) -> MetricKind;

    /// The metric named by `kind`, or `None` when `kind` names a
    /// different metric - serde uses it to pin the serialized
    /// representation to the metric type.
    fn from_kind(kind: MetricKind) -> Option<Self>
    where
        Self: Sized;

    /// The length of offset `d` in this metric, 2D.
    fn distance_2d<T: crate::Scalar>(&self, d: Vec2<(), T>) -> T;

    /// The length of offset `d` in this metric, 3D.
    fn distance_3d<T: crate::Scalar>(&self, d: Vec3<(), T>) -> T;

    /// The largest possible `f1` in 2D - the query's own cell always
    /// holds a feature point, so `f1` never exceeds the metric's
    /// cell diagonal.
    fn max_f1_2d<T: crate::Scalar>(&self) -> T;

    /// The largest possible `f1` in 3D.
    fn max_f1_3d<T: crate::Scalar>(&self) -> T;
}
