use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// A signed, unitless multiplier (`0.0` = neutral, negative values
/// invert).
///
/// The general-purpose sibling of [`crate::ScaleFactor`]: where
/// `ScaleFactor` describes a size relation (zoom level, `1.0` =
/// natural), `Factor` marks any plain signed coefficient - tilt,
/// squish, drift speed - so it cannot be confused with other scalar
/// quantities flowing through the pipeline. No validation; domain
/// bounds belong to consumer wrappers.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Factor(pub f64);

impl Factor {
    /// Neutral factor - no contribution.
    pub const ZERO: Self = Self(0.0);

    /// Unit factor - full strength in the positive direction.
    pub const ONE: Self = Self(1.0);

    /// Creates a factor.
    pub const fn new(factor: f64) -> Self {
        Self(factor)
    }

    /// The numeric value.
    pub const fn as_f64(self) -> f64 {
        self.0
    }
}

impl From<Factor> for f64 {
    fn from(factor: Factor) -> Self {
        factor.0
    }
}

impl fmt::Display for Factor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Factor {
    type Err = std::num::ParseFloatError;

    /// Parses the canonical `f64` form - no validation, like
    /// [`Factor::new`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(s.trim().parse()?))
    }
}

impl Default for Factor {
    fn default() -> Self {
        Self::ONE
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(Factor);

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for Factor {
    type Error = zbus::Error;

    /// A `d` variant.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        value.downcast_ref::<f64>().map(Factor::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_is_transparent() {
        let factor = Factor::new(-0.3);
        let json = serde_json::to_string(&factor).unwrap();
        assert_eq!(json, "-0.3");
        let back: Factor = serde_json::from_str(&json).unwrap();
        assert_eq!(back, factor);
    }
}
