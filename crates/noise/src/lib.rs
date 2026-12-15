//! # smearor-commons-noise
//!
//! Deterministic procedural noise: the Hoskins hash family as a generic
//! [`Hash`] trait, table-free simplex fields ([`Simplex2D`],
//! [`Simplex3D`]), jittered-grid cellular fields ([`Worley2D`],
//! [`Worley3D`]) and a generic fractal-Brownian-motion combinator
//! ([`Fbm`]) - all over [`Vec2`](smearor_commons_geometry::Vec2)/
//! [`Vec3`](smearor_commons_geometry::Vec3)/
//! [`Vec4`](smearor_commons_geometry::Vec4) from
//! `smearor-commons-geometry`. [`Splitmix64`] completes the set: the
//! seedable pseudo-random stream for games and replays.
//!
//! ## Determinism
//!
//! The hash family is sine-free (`fract`, multiply, add only - David
//! Hoskins' "hash without sine" recipe), so it is bitwise stable across
//! platforms and math libraries. Both simplex fields build their
//! gradients from `hash22`/`hash33` (the Burn-My-Windows/MIT-licensed
//! variants), which keeps the whole crate deterministic: a given
//! [`Seed`] always replays the same field - and the same stream.

mod fbm;
mod field;
mod hash;
mod metric;
mod scalar;
mod seed;
mod simplex_2d;
mod simplex_3d;
mod splitmix64;
mod worley_2d;
mod worley_3d;

pub use fbm::Fbm;
pub use fbm::Gain;
pub use fbm::Lacunarity;
pub use fbm::Octaves;
pub use field::Field;
pub use hash::Hash;
pub use metric::Chebyshev;
pub use metric::Euclidean;
pub use metric::EuclideanSquared;
pub use metric::Exponent;
pub use metric::Hybrid;
pub use metric::Manhattan;
pub use metric::Metric;
pub use metric::MetricKind;
pub use metric::Minkowski;
pub use scalar::Scalar;
pub use seed::Seed;
pub use simplex_2d::Simplex2D;
pub use simplex_2d::Simplex2DFractal;
pub use simplex_3d::Simplex3D;
pub use simplex_3d::Simplex3DFractal;
pub use splitmix64::Splitmix64;
pub use worley_2d::Worley2D;
pub use worley_3d::Worley3D;
