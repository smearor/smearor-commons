//! The [`FontScale`] size rule — a reference-relative font size
//! clamped to a pixel band.

use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;

/// A scalar that can carry [`FontScale`] arithmetic via an `f64`
/// roundtrip — implemented for `f32` and `f64`.
pub trait ScaleScalar: Copy {
    /// Widens to `f64` for the fractional arithmetic.
    fn to_f64(self) -> f64;
    /// Narrows back from `f64` — lossy for `f32`.
    fn from_f64(value: f64) -> Self;
}

impl ScaleScalar for f32 {
    fn to_f64(self) -> f64 {
        self as f64
    }
    fn from_f64(value: f64) -> Self {
        value as f32
    }
}

impl ScaleScalar for f64 {
    fn to_f64(self) -> f64 {
        self
    }
    fn from_f64(value: f64) -> Self {
        value
    }
}

/// A font size rule: `reference * fraction`, clamped to
/// `minimum..=maximum` pixels.
///
/// Spec defaults that scale a glyph with the target (e.g. tile
/// height) while keeping it legible at small sizes express their
/// policy as a `FontScale` instead of raw pixel constants — see
/// [`crate::ops::STATUS_TILE_MAIN_SIZE`].
///
/// The scalar type `T` defaults to `f32` — the unit of the
/// [`crate::ops::DrawTextOps`] raster seam. `FontScale<f64>` serves
/// geometry-space consumers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontScale<T = f32> {
    /// Fraction of the reference length (typically a height).
    pub fraction: Fraction,
    /// Lower pixel bound of the resolved size.
    pub minimum: Pixels<T>,
    /// Upper pixel bound of the resolved size.
    pub maximum: Pixels<T>,
}

impl<T> FontScale<T> {
    /// Creates a scale rule from a `fraction` of the reference length
    /// and a `minimum..=maximum` pixel band.
    pub const fn new(fraction: f64, minimum: T, maximum: T) -> Self {
        Self {
            fraction: Fraction::new(fraction),
            minimum: Pixels::new(minimum),
            maximum: Pixels::new(maximum),
        }
    }
}

impl<T: ScaleScalar> FontScale<T> {
    /// Resolves the rule against `reference`: `reference * fraction`,
    /// clamped to the pixel band.
    pub fn resolve(&self, reference: Pixels<T>) -> Pixels<T> {
        let scaled = reference.0.to_f64() * self.fraction.0;
        Pixels::new(T::from_f64(scaled.clamp(self.minimum.0.to_f64(), self.maximum.0.to_f64())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_scales_and_clamps() {
        let scale = FontScale::new(0.22, 10.0, 16.0);
        assert_eq!(scale.resolve(Pixels::new(72.0)), Pixels::new(15.84));
        assert_eq!(scale.resolve(Pixels::new(20.0)), Pixels::new(10.0));
        assert_eq!(scale.resolve(Pixels::new(200.0)), Pixels::new(16.0));
    }

    #[test]
    fn resolve_supports_f64() {
        let scale = FontScale::<f64>::new(0.5, 4.0, 100.0);
        assert_eq!(scale.resolve(Pixels::new(72.0)), Pixels::new(36.0));
        assert_eq!(scale.resolve(Pixels::new(4.0)), Pixels::new(4.0));
    }
}
