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
impl TryFrom<&zbus::Variant<'_>> for Factor {
    type Error = zbus::Error;

    /// A `d` variant.
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        value.downcast_ref::<f64>().map(Factor::new)
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for Factor {
    type Error = zbus::Error;

    /// An `a{sv}` property entry carrying the value - delegates to
    /// the [`zbus::Variant`]-level decode.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        Self::try_from(&**value)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::StaticVariantType for Factor {
    fn static_variant_type() -> std::borrow::Cow<'static, glib::VariantTy> {
        <f64 as glib::variant::StaticVariantType>::static_variant_type()
    }
}

#[cfg(feature = "glib")]
impl glib::variant::FromVariant for Factor {
    /// A `d` variant.
    fn from_variant(value: &glib::Variant) -> Option<Self> {
        value.get::<f64>().map(Factor::new)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::ToVariant for Factor {
    /// Encoded as `d`.
    fn to_variant(&self) -> glib::Variant {
        self.as_f64().to_variant()
    }
}

#[cfg(feature = "glib")]
crate::glib_property::impl_f64_property!(Factor);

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

    #[test]
    #[cfg(feature = "glib")]
    fn factor_glib_variant_round_trip() {
        use glib::variant::FromVariant;
        use glib::variant::ToVariant;

        let expected: Factor = Factor::new(0.5);
        assert_eq!(Factor::from_variant(&expected.to_variant()), Some(expected));
        assert_eq!(Factor::from_variant(&"oops".to_variant()), None);
    }
}
