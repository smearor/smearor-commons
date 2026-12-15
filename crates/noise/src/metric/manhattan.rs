//! `Manhattan` - the manhattan [`Metric`].

use crate::Scalar;
use crate::metric::Metric;
use crate::metric::MetricKind;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// Manhattan distance - axis-aligned diamonds, paving and grid looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Manhattan;

impl Metric for Manhattan {
    const NAME: &'static str = "Manhattan";

    fn kind(&self) -> MetricKind {
        MetricKind::Manhattan
    }

    fn from_kind(kind: MetricKind) -> Option<Self> {
        (kind == MetricKind::Manhattan).then_some(Self)
    }

    fn distance_2d<T: Scalar>(&self, d: Vec2<(), T>) -> T {
        d.x.abs() + d.y.abs()
    }

    fn distance_3d<T: Scalar>(&self, d: Vec3<(), T>) -> T {
        d.x.abs() + d.y.abs() + d.z.abs()
    }

    fn max_f1_2d<T: Scalar>(&self) -> T {
        T::from_f64(2.0)
    }

    fn max_f1_3d<T: Scalar>(&self) -> T {
        T::from_f64(3.0)
    }
}
