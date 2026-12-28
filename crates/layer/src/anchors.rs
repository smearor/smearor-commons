use crate::AnchorEdge;
use crate::ParseAnchorEdgeError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// The set of screen edges a layer-shell surface anchors to -
/// sorted, deduplicated [`AnchorEdge`]s.
///
/// The empty set means "not anchored": a layer surface with no
/// anchors floats freely (the compositor positions it). The wire
/// form is `top;bottom;left` ([`Display`]/[`FromStr`]); the D-Bus
/// `as` form decodes through the `zbus`-gated [`TryFrom`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Anchors(Vec<AnchorEdge>);

impl Anchors {
    /// The edge set, sorted by [`AnchorEdge`]'s declaration order.
    pub fn as_slice(&self) -> &[AnchorEdge] {
        &self.0
    }

    /// Consumes the newtype and returns the edge list.
    pub fn into_vec(self) -> Vec<AnchorEdge> {
        self.0
    }

    /// Whether the surface anchors to `edge`.
    pub fn contains(&self, edge: AnchorEdge) -> bool {
        self.0.contains(&edge)
    }

    /// Whether no edge is anchored - the free-floating state.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<Vec<AnchorEdge>> for Anchors {
    /// Sorts and deduplicates - the constructor keeps the invariant.
    fn from(edges: Vec<AnchorEdge>) -> Self {
        let mut edges = edges;
        edges.sort_unstable();
        edges.dedup();
        Self(edges)
    }
}

impl From<Anchors> for Vec<AnchorEdge> {
    fn from(anchors: Anchors) -> Self {
        anchors.0
    }
}

impl FromIterator<AnchorEdge> for Anchors {
    /// Collects into the sorted, deduplicated set.
    fn from_iter<I: IntoIterator<Item = AnchorEdge>>(iter: I) -> Self {
        Self::from(iter.into_iter().collect::<Vec<_>>())
    }
}

impl fmt::Display for Anchors {
    /// `top;bottom;left` - no trailing `;`; the empty set formats to
    /// the empty string.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = self.0.iter().map(AnchorEdge::wire_name).collect::<Vec<_>>().join(";");
        formatter.write_str(&joined)
    }
}

impl FromStr for Anchors {
    type Err = ParseAnchorEdgeError;

    /// Parses the `Display` form; empty segments are skipped, an
    /// empty string parses to the empty set. The first segment that
    /// is not a valid edge name fails the whole parse.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        raw.split(';')
            .filter(|segment| !segment.is_empty())
            .map(AnchorEdge::from_str)
            .collect::<Result<Vec<_>, _>>()
            .map(Self::from)
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::Variant<'_>> for Anchors {
    type Error = zbus::Error;

    /// An `as` variant of edge wire names - the first name that is
    /// not a valid edge fails the whole decode.
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        let array = value.downcast_ref::<&zbus::Array>()?;
        let mut edges = Vec::new();
        for element in array.iter() {
            let name: &str = element.try_into()?;
            edges.push(name.parse().map_err(|_: ParseAnchorEdgeError| zbus::Error::IncorrectType)?);
        }
        Ok(Self::from(edges))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for Anchors {
    type Error = zbus::Error;

    /// The `OwnedVariant` counterpart - delegates to the
    /// [`zbus::Variant`]-level decode.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        Self::try_from(&**value)
    }
}

#[cfg(test)]
mod tests {
    use super::AnchorEdge;
    use super::Anchors;
    use std::str::FromStr;

    /// `Display` and `FromStr` round-trip sorted, deduplicated.
    #[test]
    fn display_and_from_str_round_trip() {
        let anchors = Anchors::from(vec![AnchorEdge::Left, AnchorEdge::Top, AnchorEdge::Top]);
        assert_eq!(anchors.to_string(), "top;left");
        assert_eq!(Anchors::from_str(&anchors.to_string()), Ok(anchors));
    }

    /// The empty string parses to the free-floating set.
    #[test]
    fn empty_input_is_empty_set() {
        let anchors = Anchors::from_str("").expect("parses");
        assert!(anchors.is_empty());
        assert_eq!(anchors.to_string(), "");
    }

    /// An invalid segment fails the whole parse.
    #[test]
    fn invalid_segment_rejects() {
        assert!(Anchors::from_str("top;corner").is_err());
    }

    /// `contains` answers per edge.
    #[test]
    fn contains_reports_membership() {
        let anchors = Anchors::from(vec![AnchorEdge::Left, AnchorEdge::Top]);
        assert!(anchors.contains(AnchorEdge::Top));
        assert!(!anchors.contains(AnchorEdge::Bottom));
    }
}
