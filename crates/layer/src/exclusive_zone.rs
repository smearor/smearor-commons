use crate::ParseExclusiveZoneError;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Pixels;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// The layer-shell exclusive-zone vocabulary: how much of the output
/// edge a layer surface reserves. The wire form is a plain integer
/// (`Display` and serde both keep the integer spelling): `0` yields
/// to other surfaces' zones, `-1` keeps the full output (dont-care),
/// `-2` asks the compositor for an automatic zone (the window-size
/// reservation `auto_exclusive_zone_enable` enables), `>0` reserves
/// that many pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(into = "i32", try_from = "i32")]
pub enum ExclusiveZone {
    /// `0` - no reservation; the surface yields to other surfaces' zones.
    None,
    /// `-1` - dont-care: keeps the full output.
    DontCare,
    /// `-2` - the compositor picks the zone
    /// (`auto_exclusive_zone_enable`).
    Auto,
    /// `>0` - that many pixels reserved along the anchored edges.
    Pixels(Pixels<i32>),
}

impl ExclusiveZone {
    /// The raw integer wire value.
    pub fn as_i32(self) -> i32 {
        match self {
            Self::None => 0,
            Self::DontCare => -1,
            Self::Auto => -2,
            Self::Pixels(pixels) => pixels.0,
        }
    }
}

impl From<ExclusiveZone> for i32 {
    fn from(zone: ExclusiveZone) -> Self {
        zone.as_i32()
    }
}

impl TryFrom<i32> for ExclusiveZone {
    type Error = ParseExclusiveZoneError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            -1 => Ok(Self::DontCare),
            -2 => Ok(Self::Auto),
            pixels if pixels > 0 => Ok(Self::Pixels(Pixels::new(pixels))),
            _ => Err(ParseExclusiveZoneError::new(&value.to_string())),
        }
    }
}

impl Display for ExclusiveZone {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.as_i32().fmt(f)
    }
}

impl FromStr for ExclusiveZone {
    type Err = ParseExclusiveZoneError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let zone = value.parse::<i32>().map_err(|_| ParseExclusiveZoneError::new(value))?;
        zone.try_into()
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::Variant<'_>> for ExclusiveZone {
    type Error = zbus::Error;

    /// An `i` variant (`i32` exclusive zone).
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        value.downcast_ref::<i32>()?.try_into().map_err(|_| zbus::Error::IncorrectType)
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for ExclusiveZone {
    type Error = zbus::Error;

    /// An `a{sv}` property entry carrying the value - delegates to
    /// the [`zbus::Variant`]-level decode.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        Self::try_from(&**value)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::StaticVariantType for ExclusiveZone {
    fn static_variant_type() -> std::borrow::Cow<'static, glib::VariantTy> {
        <i32 as glib::variant::StaticVariantType>::static_variant_type()
    }
}

#[cfg(feature = "glib")]
impl glib::variant::FromVariant for ExclusiveZone {
    /// An `i` variant (`i32` exclusive zone).
    fn from_variant(value: &glib::Variant) -> Option<Self> {
        value.get::<i32>().and_then(|zone| zone.try_into().ok())
    }
}

#[cfg(feature = "glib")]
impl glib::variant::ToVariant for ExclusiveZone {
    /// Encoded as `i`.
    fn to_variant(&self) -> glib::Variant {
        self.as_i32().to_variant()
    }
}

#[cfg(test)]
mod tests {
    use super::ExclusiveZone;
    use smearor_commons_geometry::Pixels;

    /// The integer wire values round-trip through `i32`.
    #[test]
    fn wire_values_round_trip() {
        for (raw, zone) in [
            (0, ExclusiveZone::None),
            (-1, ExclusiveZone::DontCare),
            (-2, ExclusiveZone::Auto),
            (24, ExclusiveZone::Pixels(Pixels::new(24))),
        ] {
            assert_eq!(ExclusiveZone::try_from(raw), Ok(zone));
            assert_eq!(zone.as_i32(), raw);
            assert_eq!(zone.to_string(), raw.to_string());
            assert_eq!(zone.to_string().parse::<ExclusiveZone>(), Ok(zone));
        }
    }

    /// Undeclared sentinels and non-numbers are rejected.
    #[test]
    fn undeclared_values_are_rejected() {
        for raw in [-3, i32::MIN] {
            assert!(ExclusiveZone::try_from(raw).is_err());
        }
        for raw in ["-3", "far", ""] {
            assert!(raw.parse::<ExclusiveZone>().is_err());
        }
    }

    /// Serde keeps the bare-integer wire format.
    #[test]
    fn serde_uses_the_integer_wire_form() {
        assert_eq!(serde_json::to_string(&ExclusiveZone::Auto).unwrap(), "-2");
        assert_eq!(serde_json::to_string(&ExclusiveZone::Pixels(Pixels::new(24))).unwrap(), "24");
        assert_eq!(serde_json::from_str::<ExclusiveZone>("-1").unwrap(), ExclusiveZone::DontCare);
        assert!(serde_json::from_str::<ExclusiveZone>("-3").is_err());
    }

    #[test]
    #[cfg(feature = "glib")]
    fn exclusive_zone_glib_variant_round_trip() {
        use glib::variant::FromVariant;
        use glib::variant::ToVariant;

        let Some(expected): Option<ExclusiveZone> = 24i32.try_into().ok() else {
            return;
        };
        assert_eq!(ExclusiveZone::from_variant(&expected.to_variant()), Some(expected));
        assert_eq!(ExclusiveZone::from_variant(&"oops".to_variant()), None);
    }
}
