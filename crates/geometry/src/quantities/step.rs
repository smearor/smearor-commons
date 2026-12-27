use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;

/// The quantization stride of a slider-like value: valid settings
/// are `min + k * step` for integer `k` - the granularity a control
/// snaps to.
///
/// `Step` is a plain scalar newtype, sibling of `Fraction`: it is
/// neither a bound nor an offset, so it cannot be confused with a
/// `default` or a `range` end it sits next to.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Step(pub f64);

impl Step {
    /// A stride of one - integer-quantized values.
    pub const UNIT: Self = Self(1.0);

    /// Creates a step.
    pub const fn new(step: f64) -> Self {
        Self(step)
    }

    /// The numeric stride.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}

impl From<f64> for Step {
    fn from(step: f64) -> Self {
        Self(step)
    }
}

impl From<Step> for f64 {
    fn from(step: Step) -> Self {
        step.0
    }
}

impl Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
#[cfg(feature = "glib")]
crate::glib_property::impl_f64_property!(Step);
