use crate::InvalidInstanceSegment;

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// The maximum length of an instance segment in characters.
const MAX_LENGTH: usize = 64;

/// D-Bus object-path segment form of an instance id -
/// `[A-Za-z0-9_]` only, at most 64 characters.
///
/// The serving side (`ContractHost::with_instance`) and the
/// consuming side (the process manager's discovery/forwarding) must
/// map an `instance_id` to its path segment identically, so the
/// mapping lives here once: [`FromStr`] sanitizes deterministically
/// (every character outside the segment charset becomes `_`, the
/// result truncates at [`MAX_LENGTH`], and an empty result is
/// rejected). Collisions between distinct ids that sanitize alike
/// (`"my-id"` vs `"my_id"`) are the caller's business - the helper
/// stays dumb-deterministic and does not warn.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct InstanceSegment(String);

impl InstanceSegment {
    /// Sanitizes `id` into an instance segment - [`FromStr`]'s named
    /// form for the `instance_id -> segment` call sites.
    pub fn from_id(id: &str) -> Result<Self, InvalidInstanceSegment> {
        let segment = sanitize(id);
        if segment.is_empty() {
            return Err(InvalidInstanceSegment(id.to_string()));
        }
        Ok(Self(segment))
    }

    /// The object path of this instance under `base` (e.g.
    /// `/io/smearor/Surface/north`).
    pub fn object_path(&self, base: &str) -> String {
        format!("{base}/{}", self.0)
    }

    /// The segment as a plain string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consumes the newtype and returns the inner `String`.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl AsRef<str> for InstanceSegment {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Display for InstanceSegment {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for InstanceSegment {
    type Err = InvalidInstanceSegment;

    /// Sanitizes `text` the same way [`Self::from_id`] does -
    /// parsing an instance id is never strict, only emptiness
    /// rejects.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::from_id(text)
    }
}

impl serde::Serialize for InstanceSegment {
    /// Wire form is the bare segment string.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for InstanceSegment {
    /// Wire decode applies the same sanitize mapping as
    /// [`Self::from_id`] - both sides must agree on what an instance
    /// id means.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_id(&<String as serde::Deserialize>::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(InstanceSegment);

/// The deterministic `instance_id -> path segment` mapping shared by
/// both contract sides.
fn sanitize(id: &str) -> String {
    id.chars()
        .take(MAX_LENGTH)
        .map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' { ch } else { '_' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_ids_pass_through() {
        assert_eq!(InstanceSegment::from_id("north").unwrap().as_str(), "north");
        assert_eq!(InstanceSegment::from_id("Main_2").unwrap().as_str(), "Main_2");
    }

    #[test]
    fn non_segment_characters_become_underscores() {
        assert_eq!(InstanceSegment::from_id("main-left").unwrap().as_str(), "main_left");
        assert_eq!(InstanceSegment::from_id("card/42").unwrap().as_str(), "card_42");
        assert_eq!(InstanceSegment::from_id("a b.c:d").unwrap().as_str(), "a_b_c_d");
    }

    #[test]
    fn unicode_characters_become_underscores() {
        assert_eq!(InstanceSegment::from_id("über").unwrap().as_str(), "_ber");
    }

    #[test]
    fn empty_and_sanitized_empty_rejects() {
        assert!(InstanceSegment::from_id("").is_err());
    }

    #[test]
    fn overlong_ids_truncate() {
        let segment = InstanceSegment::from_id(&"x".repeat(70)).unwrap();
        assert_eq!(segment.as_str().len(), MAX_LENGTH);
    }

    #[test]
    fn object_path_joins_base_and_segment() {
        let segment = InstanceSegment::from_id("north").unwrap();
        assert_eq!(segment.object_path("/io/smearor/Surface"), "/io/smearor/Surface/north");
    }

    #[test]
    fn from_str_delegates_to_from_id() {
        assert_eq!("north-west".parse::<InstanceSegment>().unwrap().as_str(), "north_west");
    }

    #[test]
    fn serde_roundtrips_through_the_bare_string() {
        let segment = InstanceSegment::from_id("north").unwrap();
        assert_eq!(serde_json::to_string(&segment).unwrap(), "\"north\"");
        assert_eq!(serde_json::from_str::<InstanceSegment>("\"north-east\"").unwrap().as_str(), "north_east");
        assert!(serde_json::from_str::<InstanceSegment>("\"\"").is_err());
    }
}
