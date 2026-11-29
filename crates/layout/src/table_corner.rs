use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::EighthTurn;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;
use std::fmt;
use std::str::FromStr;

use crate::TableSide;

/// One of the four corners of a rectangular surface - the meeting
/// point of two adjacent [`TableSide`]s.
///
/// Where `TableSide` says *which edge* a seat or item belongs to,
/// `TableCorner` says *which corner* - seats near a corner face
/// diagonally into the surface (see [`Seat::nearest_corner`] and
/// [`Seat::corner_distance`]), and corners are natural spawn or
/// target regions for things that begin or end at the table's rim.
///
/// The declaration order follows the [`Seat`](crate::Seat) perimeter
/// walk: `BottomRight -> BottomLeft -> TopLeft -> TopRight` at
/// perimeter positions `0.0`, `1.0`, `2.0`, `3.0`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "snake_case")]
pub enum TableCorner {
    /// Bottom-right corner - where the right edge meets the bottom
    /// edge, perimeter position `0.0`.
    #[default]
    BottomRight,
    /// Bottom-left corner - where the bottom edge meets the left
    /// edge, perimeter position `1.0`.
    BottomLeft,
    /// Top-left corner - where the left edge meets the top edge,
    /// perimeter position `2.0`.
    TopLeft,
    /// Top-right corner - where the top edge meets the right edge,
    /// perimeter position `3.0`.
    TopRight,
}

impl TableCorner {
    /// All corners in perimeter order - the iteration list for
    /// spawning one thing per corner.
    pub const ALL: [Self; 4] = [Self::BottomRight, Self::BottomLeft, Self::TopLeft, Self::TopRight];

    /// The corner one step along the perimeter walk
    /// (`BottomRight -> BottomLeft -> TopLeft -> TopRight ->
    /// BottomRight`). Exhaustive `match`: a new variant becomes a
    /// compile error instead of silently wrong indexing.
    pub fn clockwise(&self) -> Self {
        match self {
            Self::BottomRight => Self::BottomLeft,
            Self::BottomLeft => Self::TopLeft,
            Self::TopLeft => Self::TopRight,
            Self::TopRight => Self::BottomRight,
        }
    }

    /// The corner one step against the perimeter walk.
    pub fn counter_clockwise(&self) -> Self {
        match self {
            Self::BottomRight => Self::TopRight,
            Self::TopRight => Self::TopLeft,
            Self::TopLeft => Self::BottomLeft,
            Self::BottomLeft => Self::BottomRight,
        }
    }

    /// The two edges meeting at this corner as `(before, after)` in
    /// perimeter order - the edge the perimeter arrives on and the
    /// edge it leaves by.
    pub const fn adjacent_sides(&self) -> (TableSide, TableSide) {
        match self {
            Self::BottomRight => (TableSide::Right, TableSide::Bottom),
            Self::BottomLeft => (TableSide::Bottom, TableSide::Left),
            Self::TopLeft => (TableSide::Left, TableSide::Top),
            Self::TopRight => (TableSide::Top, TableSide::Right),
        }
    }

    /// The corner's position along the table perimeter - `0.0` through
    /// `3.0`, the boundaries [`Seat::perimeter_position`](crate::Seat::perimeter_position)
    /// wraps at.
    pub const fn perimeter_position(&self) -> f64 {
        match self {
            Self::BottomRight => 0.0,
            Self::BottomLeft => 1.0,
            Self::TopLeft => 2.0,
            Self::TopRight => 3.0,
        }
    }

    /// The corner nearest a perimeter position - the shared inverse
    /// of [`Seat::perimeter_position`](crate::Seat::perimeter_position),
    /// so corner snapping agrees with seat ordering wherever the
    /// position came from.
    pub fn from_perimeter(position: f64) -> Self {
        match position.rem_euclid(4.0).round() as i32 % 4 {
            0 => Self::BottomRight,
            1 => Self::BottomLeft,
            2 => Self::TopLeft,
            _ => Self::TopRight,
        }
    }

    /// The facing direction of a user or item in this corner, as an
    /// [`EighthTurn`]: the diagonal between the two adjacent edges'
    /// quarter turns. `BottomLeft` reads `Deg45`, `TopLeft` `Deg135`,
    /// `TopRight` `Deg225` and `BottomRight` `Deg315` - the rotation
    /// corner seats snap to instead of an edge's `QuarterTurn`.
    pub const fn diagonal(&self) -> EighthTurn {
        match self {
            Self::BottomLeft => EighthTurn::Deg45,
            Self::TopLeft => EighthTurn::Deg135,
            Self::TopRight => EighthTurn::Deg225,
            Self::BottomRight => EighthTurn::Deg315,
        }
    }

    /// The corner's point inside `bounds`.
    pub fn origin<U>(&self, bounds: Rect<U>) -> Vec2<U> {
        let max = bounds.max();
        match self {
            Self::BottomRight => max,
            Self::BottomLeft => Vec2::new(bounds.min.x, max.y),
            Self::TopLeft => bounds.min,
            Self::TopRight => Vec2::new(max.x, bounds.min.y),
        }
    }
}

impl fmt::Display for TableCorner {
    /// The `snake_case` spelling accepted by [`FromStr`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BottomRight => "bottom_right",
            Self::BottomLeft => "bottom_left",
            Self::TopLeft => "top_left",
            Self::TopRight => "top_right",
        })
    }
}

impl FromStr for TableCorner {
    type Err = String;

    /// Accepts `bottom_right`, `bottom_left`, `top_left` or
    /// `top_right` (case-insensitive).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "bottom_right" => Ok(Self::BottomRight),
            "bottom_left" => Ok(Self::BottomLeft),
            "top_left" => Ok(Self::TopLeft),
            "top_right" => Ok(Self::TopRight),
            _ => Err(format!("invalid table corner '{s}' - use bottom_right, bottom_left, top_left or top_right")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TableCorner;
    use crate::TableSide;
    use smearor_commons_geometry::EighthTurn;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::Vec2;
    use std::str::FromStr;

    fn bounds() -> Rect<Pixels> {
        Rect::new(Vec2::new(10.0, 20.0), Vec2::new(600.0, 400.0))
    }

    /// Four steps along the perimeter return to the start and visit
    /// every corner.
    #[test]
    fn clockwise_cycles_through_all_corners() {
        let mut corner = TableCorner::BottomRight;
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(corner);
            corner = corner.clockwise();
        }
        assert_eq!(corner, TableCorner::BottomRight);
        assert_eq!(seen, TableCorner::ALL.to_vec());
    }

    /// `clockwise`/`counter_clockwise` are mutual inverses.
    #[test]
    fn counter_clockwise_inverts_clockwise() {
        for corner in TableCorner::ALL {
            assert_eq!(corner.clockwise().counter_clockwise(), corner);
        }
    }

    /// Each corner pairs the two edges that meet there, in perimeter
    /// order.
    #[test]
    fn adjacent_sides_pairs_perimeter_neighbors() {
        assert_eq!(TableCorner::BottomRight.adjacent_sides(), (TableSide::Right, TableSide::Bottom));
        assert_eq!(TableCorner::BottomLeft.adjacent_sides(), (TableSide::Bottom, TableSide::Left));
        assert_eq!(TableCorner::TopLeft.adjacent_sides(), (TableSide::Left, TableSide::Top));
        assert_eq!(TableCorner::TopRight.adjacent_sides(), (TableSide::Top, TableSide::Right));
    }

    /// Corners sit at the whole-number perimeter positions
    /// `Seat::perimeter_position` wraps at.
    #[test]
    fn perimeter_positions_mark_edge_boundaries() {
        for (i, corner) in TableCorner::ALL.iter().enumerate() {
            assert_eq!(corner.perimeter_position(), i as f64);
            assert_eq!(TableCorner::from_perimeter(i as f64), *corner);
        }
        // The perimeter wraps: 4.0 is BottomRight again.
        assert_eq!(TableCorner::from_perimeter(4.0), TableCorner::BottomRight);
    }

    /// A position between corners snaps to the nearer one.
    #[test]
    fn from_perimeter_snaps_to_nearest() {
        assert_eq!(TableCorner::from_perimeter(0.4), TableCorner::BottomRight);
        assert_eq!(TableCorner::from_perimeter(0.6), TableCorner::BottomLeft);
        assert_eq!(TableCorner::from_perimeter(3.7), TableCorner::BottomRight);
    }

    /// The diagonal is the eighth turn between the adjacent edges'
    /// quarter turns.
    #[test]
    fn diagonal_faces_into_the_surface() {
        assert_eq!(TableCorner::BottomLeft.diagonal(), EighthTurn::Deg45);
        assert_eq!(TableCorner::TopLeft.diagonal(), EighthTurn::Deg135);
        assert_eq!(TableCorner::TopRight.diagonal(), EighthTurn::Deg225);
        assert_eq!(TableCorner::BottomRight.diagonal(), EighthTurn::Deg315);
    }

    /// `origin` returns each corner's point in bounds.
    #[test]
    fn origin_returns_the_corner_point() {
        assert_eq!(TableCorner::BottomRight.origin(bounds()), Vec2::new(610.0, 420.0));
        assert_eq!(TableCorner::BottomLeft.origin(bounds()), Vec2::new(10.0, 420.0));
        assert_eq!(TableCorner::TopLeft.origin(bounds()), Vec2::new(10.0, 20.0));
        assert_eq!(TableCorner::TopRight.origin(bounds()), Vec2::new(610.0, 20.0));
    }

    /// `Display`/`FromStr` round-trip the snake_case spellings.
    #[test]
    fn display_from_str_roundtrip() {
        for corner in TableCorner::ALL {
            assert_eq!(TableCorner::from_str(&corner.to_string()).unwrap(), corner);
        }
    }
}
