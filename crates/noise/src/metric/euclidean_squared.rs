//! `EuclideanSquared` - the squared-euclidean [`Metric`].

use crate::Scalar;
use crate::metric::Metric;
use crate::metric::MetricKind;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// Squared euclidean distance - the same cell rankings as
/// [`crate::Euclidean`] without the `sqrt`; the quadratic falloff
/// deepens the cell centers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct EuclideanSquared;

impl Metric for EuclideanSquared {
    const NAME: &'static str = "EuclideanSquared";

    fn kind(&self) -> MetricKind {
        MetricKind::EuclideanSquared
    }

    fn from_kind(kind: MetricKind) -> Option<Self> {
        (kind == MetricKind::EuclideanSquared).then_some(Self)
    }

    fn distance_2d<T: Scalar>(&self, d: Vec2<(), T>) -> T {
        d.x * d.x + d.y * d.y
    }

    fn distance_3d<T: Scalar>(&self, d: Vec3<(), T>) -> T {
        d.x * d.x + d.y * d.y + d.z * d.z
    }

    fn max_f1_2d<T: Scalar>(&self) -> T {
        T::from_f64(2.0)
    }

    fn max_f1_3d<T: Scalar>(&self) -> T {
        T::from_f64(3.0)
    }
}
