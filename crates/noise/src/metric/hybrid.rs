//! `Hybrid` - the manhattan-plus-squared-euclidean [`Metric`].

use crate::Scalar;
use crate::metric::Metric;
use crate::metric::MetricKind;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// Manhattan + squared euclidean - the FastNoiseLite hybrid, blending
/// both for curved cell boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Hybrid;

impl Metric for Hybrid {
    const NAME: &'static str = "Hybrid";

    fn kind(&self) -> MetricKind {
        MetricKind::Hybrid
    }

    fn from_kind(kind: MetricKind) -> Option<Self> {
        (kind == MetricKind::Hybrid).then_some(Self)
    }

    fn distance_2d<T: Scalar>(&self, d: Vec2<(), T>) -> T {
        d.x.abs() + d.y.abs() + d.x * d.x + d.y * d.y
    }

    fn distance_3d<T: Scalar>(&self, d: Vec3<(), T>) -> T {
        d.x.abs() + d.y.abs() + d.z.abs() + d.x * d.x + d.y * d.y + d.z * d.z
    }

    fn max_f1_2d<T: Scalar>(&self) -> T {
        T::from_f64(4.0)
    }

    fn max_f1_3d<T: Scalar>(&self) -> T {
        T::from_f64(6.0)
    }
}
