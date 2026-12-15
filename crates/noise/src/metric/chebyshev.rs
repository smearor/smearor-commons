//! `Chebyshev` - the chebyshev [`Metric`].

use crate::Scalar;
use crate::metric::Metric;
use crate::metric::MetricKind;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// Chebyshev distance `max(|dx|, |dy|, |dz|)` - square cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Chebyshev;

impl Metric for Chebyshev {
    const NAME: &'static str = "Chebyshev";

    fn kind(&self) -> MetricKind {
        MetricKind::Chebyshev
    }

    fn from_kind(kind: MetricKind) -> Option<Self> {
        (kind == MetricKind::Chebyshev).then_some(Self)
    }

    fn distance_2d<T: Scalar>(&self, d: Vec2<(), T>) -> T {
        d.x.abs().max(d.y.abs())
    }

    fn distance_3d<T: Scalar>(&self, d: Vec3<(), T>) -> T {
        d.x.abs().max(d.y.abs()).max(d.z.abs())
    }

    fn max_f1_2d<T: Scalar>(&self) -> T {
        T::from_f64(1.0)
    }

    fn max_f1_3d<T: Scalar>(&self) -> T {
        T::from_f64(1.0)
    }
}
