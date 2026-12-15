//! `Scalar` - the component type a field is sampled in.

use std::ops::Add;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Sub;

/// The scalar the noise fields compute in - `f64` for full
/// precision, `f32` for GPU-adjacent pipelines and wider SIMD.
///
/// `std` has no `Float` trait, so this internal abstraction carries
/// exactly the operations the hash, metric and field code needs.
/// Every operation is a `std` primitive op, so determinism holds for
/// both scalars - though `f32`'s 24-bit mantissa degrades hash
/// quality at large lattice coordinates.
pub trait Scalar: Copy + PartialEq + PartialOrd + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> {
    /// Additive identity.
    const ZERO: Self;
    /// Multiplicative identity.
    const ONE: Self;
    /// The largest finite value - the search's initial bound.
    const MAX: Self;

    /// `value` in this scalar - for the `f64`-born recipe constants.
    fn from_f64(value: f64) -> Self;
    /// Absolute value.
    fn abs(self) -> Self;
    /// Largest integer not above `self`.
    fn floor(self) -> Self;
    /// Square root.
    fn sqrt(self) -> Self;
    /// `self` raised to `n`.
    fn powf(self, n: Self) -> Self;
    /// Component maximum.
    fn max(self, other: Self) -> Self;
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const MAX: Self = f64::MAX;

    fn from_f64(value: f64) -> Self {
        value
    }

    fn abs(self) -> Self {
        f64::abs(self)
    }

    fn floor(self) -> Self {
        f64::floor(self)
    }

    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }

    fn powf(self, n: Self) -> Self {
        f64::powf(self, n)
    }

    fn max(self, other: Self) -> Self {
        f64::max(self, other)
    }
}

impl Scalar for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const MAX: Self = f32::MAX;

    fn from_f64(value: f64) -> Self {
        value as f32
    }

    fn abs(self) -> Self {
        f32::abs(self)
    }

    fn floor(self) -> Self {
        f32::floor(self)
    }

    fn sqrt(self) -> Self {
        f32::sqrt(self)
    }

    fn powf(self, n: Self) -> Self {
        f32::powf(self, n)
    }

    fn max(self, other: Self) -> Self {
        f32::max(self, other)
    }
}
