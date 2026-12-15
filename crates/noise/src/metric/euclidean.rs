//! `Euclidean` - the euclidean [`Metric`].

use crate::Scalar;
use crate::metric::Metric;
use crate::metric::MetricKind;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// Euclidean distance - round cells, organic caustics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Euclidean;

impl Metric for Euclidean {
    const NAME: &'static str = "Euclidean";

    fn kind(&self) -> MetricKind {
        MetricKind::Euclidean
    }

    fn from_kind(kind: MetricKind) -> Option<Self> {
        (kind == MetricKind::Euclidean).then_some(Self)
    }

    fn distance_2d<T: Scalar>(&self, d: Vec2<(), T>) -> T {
        (d.x * d.x + d.y * d.y).sqrt()
    }

    fn distance_3d<T: Scalar>(&self, d: Vec3<(), T>) -> T {
        (d.x * d.x + d.y * d.y + d.z * d.z).sqrt()
    }

    fn max_f1_2d<T: Scalar>(&self) -> T {
        T::from_f64(std::f64::consts::SQRT_2)
    }

    fn max_f1_3d<T: Scalar>(&self) -> T {
        T::from_f64(3.0f64.sqrt())
    }
}
