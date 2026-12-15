//! `MetricKind` - the runtime-selectable [`Metric`] enum.

use crate::Scalar;
use crate::metric::Chebyshev;
use crate::metric::Euclidean;
use crate::metric::EuclideanSquared;
use crate::metric::Exponent;
use crate::metric::Hybrid;
use crate::metric::Manhattan;
use crate::metric::Metric;
use crate::metric::Minkowski;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// A runtime-selected [`Metric`] - serde-friendly (`"Manhattan"`,
/// `{"Minkowski":2.5}`). `Worley2D<MetricKind>` picks the metric per
/// value where the unit-metric types fix it at compile time - and
/// keep `Eq`.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum MetricKind {
    /// Euclidean distance - round cells, organic caustics.
    #[default]
    Euclidean,
    /// Squared euclidean distance - quadratic falloff, no `sqrt`.
    EuclideanSquared,
    /// Manhattan distance - axis-aligned diamonds.
    Manhattan,
    /// Chebyshev distance - square cells.
    Chebyshev,
    /// Manhattan + squared euclidean - curved cell boundaries.
    Hybrid,
    /// Minkowski distance with exponent `p`.
    Minkowski(Exponent),
}

impl MetricKind {
    /// Every parameter-free kind - `Minkowski` carries its own `p`
    /// and joins sweeps explicitly.
    pub const ALL: [MetricKind; 5] = [Self::Euclidean, Self::EuclideanSquared, Self::Manhattan, Self::Chebyshev, Self::Hybrid];
}

impl Metric for MetricKind {
    const NAME: &'static str = "MetricKind";

    fn kind(&self) -> MetricKind {
        *self
    }

    fn from_kind(kind: MetricKind) -> Option<Self> {
        Some(kind)
    }

    fn distance_2d<T: Scalar>(&self, d: Vec2<(), T>) -> T {
        match self {
            Self::Euclidean => Euclidean.distance_2d(d),
            Self::EuclideanSquared => EuclideanSquared.distance_2d(d),
            Self::Manhattan => Manhattan.distance_2d(d),
            Self::Chebyshev => Chebyshev.distance_2d(d),
            Self::Hybrid => Hybrid.distance_2d(d),
            Self::Minkowski(exponent) => Minkowski(*exponent).distance_2d(d),
        }
    }

    fn distance_3d<T: Scalar>(&self, d: Vec3<(), T>) -> T {
        match self {
            Self::Euclidean => Euclidean.distance_3d(d),
            Self::EuclideanSquared => EuclideanSquared.distance_3d(d),
            Self::Manhattan => Manhattan.distance_3d(d),
            Self::Chebyshev => Chebyshev.distance_3d(d),
            Self::Hybrid => Hybrid.distance_3d(d),
            Self::Minkowski(exponent) => Minkowski(*exponent).distance_3d(d),
        }
    }

    fn max_f1_2d<T: Scalar>(&self) -> T {
        match self {
            Self::Euclidean => Euclidean.max_f1_2d(),
            Self::EuclideanSquared => EuclideanSquared.max_f1_2d(),
            Self::Manhattan => Manhattan.max_f1_2d(),
            Self::Chebyshev => Chebyshev.max_f1_2d(),
            Self::Hybrid => Hybrid.max_f1_2d(),
            Self::Minkowski(exponent) => Minkowski(*exponent).max_f1_2d(),
        }
    }

    fn max_f1_3d<T: Scalar>(&self) -> T {
        match self {
            Self::Euclidean => Euclidean.max_f1_3d(),
            Self::EuclideanSquared => EuclideanSquared.max_f1_3d(),
            Self::Manhattan => Manhattan.max_f1_3d(),
            Self::Chebyshev => Chebyshev.max_f1_3d(),
            Self::Hybrid => Hybrid.max_f1_3d(),
            Self::Minkowski(exponent) => Minkowski(*exponent).max_f1_3d(),
        }
    }
}
