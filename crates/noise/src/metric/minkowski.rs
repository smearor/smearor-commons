//! `Minkowski` - the parameterized `Lp` [`Metric`].

use crate::Scalar;
use crate::metric::Exponent;
use crate::metric::Metric;
use crate::metric::MetricKind;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// Minkowski distance `(|dx|^p + |dy|^p)^(1/p)` - interpolates
/// manhattan (`p = 1`), euclidean (`p = 2`) and chebyshev (`p → ∞`).
/// `p >= 1` is a true metric; below it the triangle inequality fails
/// but the star-like look stays usable. Costs a `powf` per measured
/// distance.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Minkowski(pub Exponent);

impl Metric for Minkowski {
    const NAME: &'static str = "Minkowski";

    fn kind(&self) -> MetricKind {
        MetricKind::Minkowski(self.0)
    }

    fn from_kind(kind: MetricKind) -> Option<Self> {
        match kind {
            MetricKind::Minkowski(exponent) => Some(Self(exponent)),
            _ => None,
        }
    }

    fn distance_2d<T: Scalar>(&self, d: Vec2<(), T>) -> T {
        let exponent = T::from_f64(self.0.0);
        (d.x.abs().powf(exponent) + d.y.abs().powf(exponent)).powf(T::ONE / exponent)
    }

    fn distance_3d<T: Scalar>(&self, d: Vec3<(), T>) -> T {
        let exponent = T::from_f64(self.0.0);
        (d.x.abs().powf(exponent) + d.y.abs().powf(exponent) + d.z.abs().powf(exponent)).powf(T::ONE / exponent)
    }

    fn max_f1_2d<T: Scalar>(&self) -> T {
        T::from_f64(2.0f64.powf(1.0 / self.0.0))
    }

    fn max_f1_3d<T: Scalar>(&self) -> T {
        T::from_f64(3.0f64.powf(1.0 / self.0.0))
    }
}
