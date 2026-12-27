//! `Milliseconds` — the wall-clock duration newtype.
//!
//! Configuration surfaces and property protocols talk about plain
//! millisecond counts; wrapping `u64` keeps a duration apart from any
//! other integer quantity at the signature level. The wire and serde
//! form stays the bare number (`#[serde(transparent)]`), so stored
//! profiles and `u64` D-Bus properties keep their shape.

use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;
use std::time::Duration;

/// A duration in whole milliseconds — see the module docs.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Milliseconds(pub u64);

impl Milliseconds {
    /// A duration of `n` milliseconds.
    pub const fn new(n: u64) -> Self {
        Self(n)
    }

    /// The duration as a plain millisecond count.
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// The duration as `std::time::Duration`.
    pub const fn as_duration(self) -> Duration {
        Duration::from_millis(self.0)
    }
}

impl From<u64> for Milliseconds {
    /// `Milliseconds::new`.
    fn from(n: u64) -> Self {
        Self(n)
    }
}

impl From<Milliseconds> for u64 {
    /// `Milliseconds::as_u64`.
    fn from(milliseconds: Milliseconds) -> Self {
        milliseconds.as_u64()
    }
}

impl From<Duration> for Milliseconds {
    /// Whole milliseconds, truncating sub-millisecond precision.
    fn from(duration: Duration) -> Self {
        Self(duration.as_millis() as u64)
    }
}

impl fmt::Display for Milliseconds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Milliseconds {
    type Err = std::num::ParseIntError;

    /// Parses the canonical `u64` millisecond count.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(s.trim().parse()?))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::Variant<'_>> for Milliseconds {
    type Error = zbus::Error;

    /// A `t` variant (`u64` milliseconds).
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        value.downcast_ref::<u64>().map(Milliseconds::new)
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for Milliseconds {
    type Error = zbus::Error;

    /// An `a{sv}` property entry carrying the value - delegates to
    /// the [`zbus::Variant`]-level decode.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        Self::try_from(&**value)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::StaticVariantType for Milliseconds {
    fn static_variant_type() -> std::borrow::Cow<'static, glib::VariantTy> {
        <u64 as glib::variant::StaticVariantType>::static_variant_type()
    }
}

#[cfg(feature = "glib")]
impl glib::variant::FromVariant for Milliseconds {
    /// A `t` variant (`u64` milliseconds).
    fn from_variant(value: &glib::Variant) -> Option<Self> {
        value.get::<u64>().map(Milliseconds::new)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::ToVariant for Milliseconds {
    /// Encoded as `t`.
    fn to_variant(&self) -> glib::Variant {
        self.as_u64().to_variant()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_round_trip() {
        let milliseconds = Milliseconds::new(250);
        assert_eq!(milliseconds.to_string(), "250");
        assert_eq!("250".parse::<Milliseconds>().unwrap(), milliseconds);
    }

    #[test]
    fn duration_conversion() {
        assert_eq!(Milliseconds::new(1500).as_duration(), Duration::from_millis(1500));
        assert_eq!(Milliseconds::from(Duration::from_millis(1500)), Milliseconds::new(1500));
    }

    #[test]
    #[cfg(feature = "glib")]
    fn milliseconds_glib_variant_round_trip() {
        use glib::variant::FromVariant;
        use glib::variant::ToVariant;

        let expected: Milliseconds = Milliseconds::new(200);
        assert_eq!(Milliseconds::from_variant(&expected.to_variant()), Some(expected));
        assert_eq!(Milliseconds::from_variant(&"oops".to_variant()), None);
    }
}
