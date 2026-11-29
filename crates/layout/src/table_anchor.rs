use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rotation;
use std::fmt;
use std::str::FromStr;

use crate::TableCorner;
use crate::TableSide;

/// What a [`Seat`](crate::Seat) anchors to on a rectangular surface:
/// one of the four edges or one of the four corners.
///
/// Where [`TableSide`] says *which edge* a seat belongs to and
/// [`TableCorner`] *which corner*, `TableAnchor` carries either. An
/// edge seat reads its `offset` along the edge axis; a corner seat
/// pins to the corner point itself and faces diagonally into the
/// surface (see [`TableCorner::diagonal`]) instead of along an edge.
///
/// Serde is `untagged`: the anchor serializes as the inner value's
/// spelling (`"bottom"`, `"bottom_left"`), so wire formats that carry
/// a `TableSide` keep their shape while corner anchors extend them
/// transparently. `Display`/`FromStr` share the same spellings -
/// `FromStr` tries `TableSide` first, then `TableCorner`.
///
/// No `zvariant::Type` impl: `Seat` travels D-Bus as a tuple anyway -
/// the anchor's string form keeps wire mirrors trivial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum TableAnchor {
    /// An edge seat - [`Seat::offset`](crate::Seat::offset) marks the
    /// position along the edge.
    Side(TableSide),
    /// A corner seat - pinned to the corner point; the seat's
    /// `offset` is unused.
    Corner(TableCorner),
}

impl Default for TableAnchor {
    /// The bottom edge - matching [`Seat::default`](crate::Seat::default).
    fn default() -> Self {
        Self::Side(TableSide::default())
    }
}

impl TableAnchor {
    /// The reading rotation this anchor imposes on items in front of
    /// it: the edge's [`Rotation::QuarterTurn`] on a side, the corner's
    /// diagonal [`Rotation::EighthTurn`] on a corner - the one lookup
    /// pass-to-seat operations rotate to.
    pub fn rotation(&self) -> Rotation {
        match self {
            Self::Side(side) => Rotation::QuarterTurn(side.to_quarter_turn()),
            Self::Corner(corner) => Rotation::EighthTurn(corner.diagonal()),
        }
    }

    /// The edge this anchor names - `None` for corner seats.
    pub const fn side(&self) -> Option<TableSide> {
        match self {
            Self::Side(side) => Some(*side),
            Self::Corner(_) => None,
        }
    }

    /// The corner this anchor names - `None` for edge seats.
    pub const fn corner(&self) -> Option<TableCorner> {
        match self {
            Self::Side(_) => None,
            Self::Corner(corner) => Some(*corner),
        }
    }
}

impl fmt::Display for TableAnchor {
    /// The inner value's `snake_case` spelling - `"bottom"` or
    /// `"bottom_left"`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Side(side) => side.fmt(f),
            Self::Corner(corner) => corner.fmt(f),
        }
    }
}

impl FromStr for TableAnchor {
    type Err = String;

    /// Accepts every `TableSide` or `TableCorner` spelling
    /// (case-insensitive) - sides are tried first.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(side) = TableSide::from_str(s) {
            return Ok(Self::Side(side));
        }
        TableCorner::from_str(s).map(Self::Corner)
    }
}

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(TableAnchor);

#[cfg(test)]
mod tests {
    use super::TableAnchor;
    use crate::TableCorner;
    use crate::TableSide;
    use smearor_commons_geometry::EighthTurn;
    use smearor_commons_geometry::QuarterTurn;
    use smearor_commons_geometry::Rotation;
    use std::str::FromStr;

    /// `rotation` maps sides to their quarter turn and corners to
    /// their diagonal eighth turn.
    #[test]
    fn rotation_matches_anchor_kind() {
        assert_eq!(TableAnchor::Side(TableSide::Left).rotation(), Rotation::QuarterTurn(QuarterTurn::Deg90));
        assert_eq!(TableAnchor::Corner(TableCorner::TopLeft).rotation(), Rotation::EighthTurn(EighthTurn::Deg135));
    }

    /// `side`/`corner` project the payload of the matching variant.
    #[test]
    fn accessors_project_the_payload() {
        assert_eq!(TableAnchor::Side(TableSide::Top).side(), Some(TableSide::Top));
        assert_eq!(TableAnchor::Side(TableSide::Top).corner(), None);
        assert_eq!(TableAnchor::Corner(TableCorner::BottomRight).corner(), Some(TableCorner::BottomRight));
        assert_eq!(TableAnchor::Corner(TableCorner::BottomRight).side(), None);
    }

    /// Untagged serde emits the inner spelling, so a `TableSide`
    /// payload and a `TableAnchor::Side` share wire shape.
    #[test]
    fn serde_untagged_matches_inner_spelling() {
        let side = serde_json::to_string(&TableAnchor::Side(TableSide::Bottom)).expect("serialize");
        assert_eq!(side, "\"bottom\"");
        let corner = serde_json::to_string(&TableAnchor::Corner(TableCorner::TopRight)).expect("serialize");
        assert_eq!(corner, "\"top_right\"");
        for anchor in [TableAnchor::Side(TableSide::Left), TableAnchor::Corner(TableCorner::BottomLeft)] {
            let json = serde_json::to_string(&anchor).expect("serialize");
            assert_eq!(serde_json::from_str::<TableAnchor>(&json).expect("deserialize"), anchor);
        }
    }

    /// `Display`/`FromStr` round-trip side and corner spellings.
    #[test]
    fn display_from_str_roundtrip() {
        for anchor in [TableAnchor::Side(TableSide::Right), TableAnchor::Corner(TableCorner::TopLeft)] {
            assert_eq!(TableAnchor::from_str(&anchor.to_string()).unwrap(), anchor);
        }
    }

    /// The default anchor is the bottom edge - `Seat::default`
    /// compatible.
    #[test]
    fn default_is_bottom_side() {
        assert_eq!(TableAnchor::default(), TableAnchor::Side(TableSide::Bottom));
    }
}
