//! [`Quantized`] - the hashable pack of one path-cache key part.

use smearor_commons_geometry::Distance;
use smearor_commons_geometry::RotationRad;

/// An eighth-pixel-quantized scalar for a path-cache key. The unit-
/// tagged scalars convert through `From`: `Distance`/`RotationRad`/
/// raw `f64` snap to eighth pixels (fine enough that the drawn
/// geometry is indistinguishable, coarse enough that float noise
/// can't spawn duplicate entries); integer key parts pass through
/// verbatim.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Quantized(u64);

impl Quantized {
    /// `value` snapped to eighth pixels as key bits.
    pub fn new(value: f64) -> Self {
        Self((value * 8.0).round().to_bits())
    }

    /// A verbatim key part - for integer parameters that shape the
    /// path (indices, counts, flags).
    pub fn raw(bits: u64) -> Self {
        Self(bits)
    }
}

impl From<f64> for Quantized {
    fn from(value: f64) -> Self {
        Self::new(value)
    }
}

impl<U> From<Distance<U>> for Quantized {
    fn from(value: Distance<U>) -> Self {
        Self::new(value.as_f64())
    }
}

impl From<RotationRad> for Quantized {
    fn from(value: RotationRad) -> Self {
        Self::new(value.as_f64())
    }
}

impl From<u64> for Quantized {
    fn from(value: u64) -> Self {
        Self::raw(value)
    }
}

impl From<u32> for Quantized {
    fn from(value: u32) -> Self {
        Self::raw(u64::from(value))
    }
}

impl From<usize> for Quantized {
    fn from(value: usize) -> Self {
        Self::raw(value as u64)
    }
}
