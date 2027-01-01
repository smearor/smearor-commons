use crate::InvalidBusName;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// A D-Bus well-known name (`io.smearor.ThemeManager`) a daemon owns
/// on the session bus - the `--dbus NAME`-style override of the
/// interface flags.
///
/// Validated at construction: `.`-separated elements of
/// `[A-Za-z0-9_]`, at least one dot, no leading digit per element,
/// at most 255 bytes (the D-Bus spec's well-known name rules minus
/// the reserved `:`-prefix of unique names). Serialized as a bare
/// string via `#[serde(transparent)]` - the wire keeps plain strings.
///
/// Distinct from `smearor-commons-contract`'s `DBusPropertyName`,
/// which validates *member* names (methods, properties, signals -
/// no dots allowed).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct BusName(String);

impl BusName {
    /// Creates a validated well-known name; syntax violations map to
    /// [`InvalidBusName`].
    pub fn new(name: impl Into<String>) -> Result<Self, InvalidBusName> {
        let name = name.into();
        let valid = name.len() <= 255
            && name.contains('.')
            && name.split('.').all(|element| {
                !element.is_empty()
                    && element.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                    && !element.bytes().next().is_some_and(|byte| byte.is_ascii_digit())
            });
        if valid { Ok(Self(name)) } else { Err(InvalidBusName(name)) }
    }

    /// The name as a `&str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consumes the newtype and returns the inner `String`.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl Display for BusName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl AsRef<str> for BusName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for BusName {
    type Err = InvalidBusName;

    /// Parses through [`Self::new`] - same validation.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl<'de> Deserialize<'de> for BusName {
    /// Deserializes through `new` - the validation applies to files
    /// and payloads, not just constructors.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::BusName;

    #[test]
    fn accepts_well_formed_names() {
        for name in ["io.smearor.ThemeManager", "org.freedesktop.Notifications", "a.b", "x.Y_9.z"] {
            assert!(BusName::new(name).is_ok(), "{name} should parse");
        }
    }

    #[test]
    fn rejects_malformed_names() {
        for name in [
            "",
            "nodot",
            "io..smearor",
            ".io.smearor",
            "1io.smearor",
            "io.smearor-x.y",
            "io.smearor.9lives",
            "io. smearor",
        ] {
            assert!(BusName::new(name).is_err(), "{name} should be rejected");
        }
    }

    #[test]
    fn display_from_str_round_trip() {
        let name = BusName::new("io.smearor.ThemeManager").expect("name");
        assert_eq!(name.to_string(), "io.smearor.ThemeManager");
        assert_eq!(name.as_str(), "io.smearor.ThemeManager");
        assert_eq!("io.smearor.ThemeManager".parse::<BusName>(), Ok(name));
    }
}
