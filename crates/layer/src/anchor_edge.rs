use crate::ParseAnchorEdgeError;
use serde::Deserialize;
use serde::Serialize;
use std::str::FromStr;

/// The four screen edges a layer-shell surface can anchor to.
///
/// The vocabulary shared by `io.smearor.Presentation1`'s `Anchors`
/// and `Margins` properties and by [`crate::LayerConfig`]: the wire
/// names are the lowercase layer-shell spellings
/// (`"top"`/`"bottom"`/`"left"`/`"right"`), parsed via [`FromStr`]
/// and rendered via [`Display`](std::fmt::Display). With the
/// `gtk4-layer-shell` feature [`crate::apply_layer_shell`] converts
/// them into [`gtk4_layer_shell::Edge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum AnchorEdge {
    /// The top edge of the output.
    #[serde(alias = "Top", alias = "TOP")]
    Top,
    /// The bottom edge of the output.
    #[serde(alias = "Bottom", alias = "BOTTOM")]
    Bottom,
    /// The left edge of the output.
    #[serde(alias = "Left", alias = "LEFT")]
    Left,
    /// The right edge of the output.
    #[serde(alias = "Right", alias = "RIGHT")]
    Right,
}

impl AnchorEdge {
    /// All four edges in declaration order - the iteration consumers
    /// need to set/clear every edge (`set_anchor` per edge).
    pub const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    /// The lowercase wire spelling the contract
    /// (`io.smearor.Presentation1`), configuration files and CLI
    /// arguments share.
    pub fn wire_name(&self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

impl std::fmt::Display for AnchorEdge {
    /// The lowercase wire spelling - [`Self::wire_name`].
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.wire_name())
    }
}

impl FromStr for AnchorEdge {
    type Err = ParseAnchorEdgeError;

    /// Parses an edge name case-insensitively; unknown values are
    /// rejected.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "top" => Ok(Self::Top),
            "bottom" => Ok(Self::Bottom),
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            _ => Err(ParseAnchorEdgeError::new(s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AnchorEdge;

    /// Edge names parse case-insensitively in all four variants.
    #[test]
    fn parses_all_edges_case_insensitively() {
        assert_eq!("top".parse(), Ok(AnchorEdge::Top));
        assert_eq!("Bottom".parse(), Ok(AnchorEdge::Bottom));
        assert_eq!("LEFT".parse(), Ok(AnchorEdge::Left));
        assert_eq!("rIgHt".parse(), Ok(AnchorEdge::Right));
    }

    /// `FromStr` rejects unknown values.
    #[test]
    fn unknown_values_error() {
        assert!("corner".parse::<AnchorEdge>().is_err());
    }

    /// `ALL` yields the edges in declaration order - the ordering
    /// `Ord`-sorted sets and `supported_*` listings share.
    #[test]
    fn all_in_declaration_order() {
        assert_eq!(AnchorEdge::ALL, [AnchorEdge::Top, AnchorEdge::Bottom, AnchorEdge::Left, AnchorEdge::Right]);
    }
}
