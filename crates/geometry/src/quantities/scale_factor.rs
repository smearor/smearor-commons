use crate::Fraction;
use crate::Millimeters;
use crate::Pixels;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::ops::Div;
use std::ops::Mul;
use std::str::FromStr;

/// A uniform scale factor (`1.0` = natural size).
///
/// Wraps the plain `f64` so factors cannot be confused with other
/// scalar values flowing through the pipeline. A technical primitive
/// without validation: negative factors legitimately express mirrored
/// transforms; domain limits (degenerate-size floors, per-object
/// bounds) belong to consumer wrappers.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct ScaleFactor(pub f64);

impl ScaleFactor {
    /// Identity scale - natural size, no zoom.
    pub const ONE: Self = Self(1.0);

    /// Creates a scale factor.
    pub const fn new(factor: f64) -> Self {
        Self(factor)
    }

    /// The factor (`1.0` = natural size).
    pub const fn as_f64(self) -> f64 {
        self.0
    }

    /// The factor as `f32` for `f32`-based framework APIs (e.g. GTK4).
    pub fn as_f32(self) -> f32 {
        self.0 as f32
    }

    /// Whether the factor is `1.0` - scaling by it changes nothing.
    pub fn is_identity(self) -> bool {
        self.0 == 1.0
    }

    /// The reciprocal `1/factor` - the scale that undoes this one
    /// (`a * a.inverse()` composes to identity for nonzero `a`).
    pub fn inverse(self) -> Self {
        Self(1.0 / self.0)
    }

    /// Linear interpolation `from + t * (to - from)` - plain
    /// lerp for animations; unlike [`crate::RotationRad`] there is
    /// no wrap-around to take the shortest way across.
    pub fn lerp(from: ScaleFactor, to: ScaleFactor, t: Fraction) -> Self {
        Self(from.0 + (to.0 - from.0) * t)
    }

    /// The scale `after / before` between two pixel spans - the
    /// pinch-gesture factor. `ONE` for a `before` span at or below
    /// ~1 px: a degenerate pinch never scales.
    pub fn between(before: Pixels, after: Pixels) -> Self {
        /// Base spans at or below this never pinch (division guard).
        const MIN_BASE: Pixels = Pixels::new(1.0);
        if before > MIN_BASE { Self::new(after / before) } else { Self::ONE }
    }
}

impl Default for ScaleFactor {
    fn default() -> Self {
        Self::ONE
    }
}

impl Div for ScaleFactor {
    type Output = Fraction;

    /// The dimensionless ratio of two scales (`2.0 / 0.5 = 4.0`) -
    /// the factor units cancel, so the quotient is a [`Fraction`].
    /// A zero divisor yields an infinite ratio like plain `f64`
    /// division; positivity limits belong to consumer wrappers.
    fn div(self, other: ScaleFactor) -> Fraction {
        Fraction(self.0 / other.0)
    }
}

impl Mul for ScaleFactor {
    type Output = ScaleFactor;

    /// Composes two scales - zooming by `a` then `b` yields `a * b`.
    fn mul(self, other: ScaleFactor) -> ScaleFactor {
        ScaleFactor(self.0 * other.0)
    }
}

impl<U> Mul<ScaleFactor> for Vec2<U> {
    type Output = Vec2<U>;

    /// Scales the vector uniformly (`v * factor`).
    fn mul(self, factor: ScaleFactor) -> Vec2<U> {
        self * factor.0
    }
}

impl<U> Div<ScaleFactor> for Vec2<U> {
    type Output = Vec2<U>;

    /// Scales the vector by the inverse factor (`v / factor` undoes
    /// `v * factor`) - e.g. logical extents from device pixels.
    fn div(self, factor: ScaleFactor) -> Vec2<U> {
        self / factor.0
    }
}

impl Mul<ScaleFactor> for Millimeters {
    type Output = Millimeters;

    /// Scales the millimeter length uniformly (`len * factor`).
    fn mul(self, factor: ScaleFactor) -> Millimeters {
        self * factor.0
    }
}

impl Mul<ScaleFactor> for Pixels<f64> {
    type Output = Pixels<f64>;

    /// Scales the pixel length uniformly (`len * factor`).
    fn mul(self, factor: ScaleFactor) -> Pixels<f64> {
        self * factor.0
    }
}

impl Mul<ScaleFactor> for f64 {
    type Output = f64;

    /// A bare dimension scaled by a factor (`len * factor`).
    fn mul(self, factor: ScaleFactor) -> f64 {
        self * factor.0
    }
}

impl Mul<f64> for ScaleFactor {
    type Output = f64;

    fn mul(self, scalar: f64) -> f64 {
        self.0 * scalar
    }
}

impl From<f64> for ScaleFactor {
    fn from(factor: f64) -> Self {
        Self::new(factor)
    }
}

impl From<ScaleFactor> for f64 {
    fn from(factor: ScaleFactor) -> Self {
        factor.0
    }
}

impl FromStr for ScaleFactor {
    type Err = std::num::ParseFloatError;

    /// Parses the canonical `f64` form - no validation, like
    /// [`ScaleFactor::new`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.trim().parse().map(Self::new)
    }
}

impl Display for ScaleFactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(feature = "zbus")]
impl zbus::Type for ScaleFactor {
    const SIGNATURE: &'static zbus::Signature = <f64 as zbus::Type>::SIGNATURE;
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ScaleFactor);

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::Variant<'_>> for ScaleFactor {
    type Error = zbus::Error;

    /// A `d` variant.
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        value.downcast_ref::<f64>().map(ScaleFactor::new)
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for ScaleFactor {
    type Error = zbus::Error;

    /// An `a{sv}` property entry carrying the value - delegates to
    /// the [`zbus::Variant`]-level decode.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        Self::try_from(&**value)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::StaticVariantType for ScaleFactor {
    fn static_variant_type() -> std::borrow::Cow<'static, glib::VariantTy> {
        <f64 as glib::variant::StaticVariantType>::static_variant_type()
    }
}

#[cfg(feature = "glib")]
impl glib::variant::FromVariant for ScaleFactor {
    /// A `d` variant.
    fn from_variant(value: &glib::Variant) -> Option<Self> {
        value.get::<f64>().map(ScaleFactor::new)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::ToVariant for ScaleFactor {
    /// Encoded as `d`.
    fn to_variant(&self) -> glib::Variant {
        self.as_f64().to_variant()
    }
}

#[cfg(feature = "glib")]
crate::glib_property::impl_f64_property!(ScaleFactor);

#[cfg(test)]
mod tests {
    use super::ScaleFactor;
    use crate::Fraction;
    use crate::Millimeters;
    use crate::Pixels;
    use crate::Vec2;

    #[test]
    fn default_is_identity() {
        assert_eq!(ScaleFactor::default().as_f64(), 1.0);
        assert!(ScaleFactor::ONE.is_identity());
        assert!(!ScaleFactor::new(2.0).is_identity());
    }

    /// Composition multiplies: `2x` then `3x` is `6x`.
    #[test]
    fn mul_composes() {
        let zoom = ScaleFactor::new(2.0) * ScaleFactor::new(3.0);
        assert_eq!(zoom.as_f64(), 6.0);
    }

    /// A bare `f64` dimension scales in both operand orders.
    #[test]
    fn f64_scales_by_factor() {
        let half = ScaleFactor::new(0.5);
        assert_eq!(64.0 * half, 32.0);
        assert_eq!(half * 64.0, 32.0);
    }

    /// `a * a.inverse()` lands back at identity.
    #[test]
    fn inverse_undoes_scale() {
        let scale = ScaleFactor::new(4.0);
        assert!((scale * scale.inverse()).as_f64() - 1.0 < 1e-9);
        assert_eq!(scale.inverse().as_f64(), 0.25);
    }

    /// Lerp hits the endpoints and the midpoint.
    #[test]
    fn lerp_interpolates() {
        let (a, b) = (ScaleFactor::new(1.0), ScaleFactor::new(2.0));
        assert_eq!(ScaleFactor::lerp(a, b, Fraction::new(0.0)), a);
        assert_eq!(ScaleFactor::lerp(a, b, Fraction::new(1.0)), b);
        assert_eq!(ScaleFactor::lerp(a, b, Fraction::new(0.5)).as_f64(), 1.5);
    }

    /// Dividing two scales yields their dimensionless ratio.
    #[test]
    fn div_yields_ratio() {
        let ratio = ScaleFactor::new(2.0) / ScaleFactor::new(0.5);
        assert_eq!(ratio.as_f64(), 4.0);
        assert_eq!(ScaleFactor::ONE / ScaleFactor::new(4.0), Fraction::new(0.25));
    }

    /// A vector scales uniformly in both components.
    #[test]
    fn vec_mul_scales_both_axes() {
        let v = Vec2::<Pixels>::new(4.0, -2.0) * ScaleFactor::new(0.5);
        assert_eq!(v.x, 2.0);
        assert_eq!(v.y, -1.0);
    }

    /// `v / factor` unscales - the inverse of `v * factor`.
    #[test]
    fn vec_div_unscales() {
        let v = Vec2::<Pixels>::new(8.0, -4.0);
        assert_eq!(v * ScaleFactor::new(2.0) / ScaleFactor::new(2.0), v);
    }

    /// Unit lengths scale uniformly too.
    #[test]
    fn mul_scales_unit_lengths() {
        assert_eq!((Millimeters::new(10.0) * ScaleFactor::new(0.5)).as_f64(), 5.0);
        assert_eq!((Pixels::new(8.0) * ScaleFactor::new(2.0)).as_f64(), 16.0);
    }

    /// Pinching computes the span ratio; a degenerate base yields ONE.
    #[test]
    fn between_computes_ratio_with_guard() {
        assert_eq!(ScaleFactor::between(Pixels::new(100.0), Pixels::new(80.0)).as_f64(), 0.8);
        assert_eq!(ScaleFactor::between(Pixels::new(0.5), Pixels::new(40.0)), ScaleFactor::ONE);
    }

    #[test]
    #[cfg(feature = "glib")]
    fn scale_factor_glib_variant_round_trip() {
        use glib::variant::FromVariant;
        use glib::variant::ToVariant;

        let expected: ScaleFactor = ScaleFactor::new(1.25);
        assert_eq!(ScaleFactor::from_variant(&expected.to_variant()), Some(expected));
        assert_eq!(ScaleFactor::from_variant(&"oops".to_variant()), None);
    }
}
