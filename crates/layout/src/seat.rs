use crate::Placement;
use crate::TableAnchor;
use crate::TableCorner;
use crate::TableSide;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// A seat on a tabletop surface: which [`TableAnchor`] it attaches to
/// plus where along that anchor it sits.
///
/// A seat is more than a side - users can sit anywhere along an edge
/// (two on one long side, off-center), so the offset carries the
/// position along the edge axis. `offset` `None` means "assigned to
/// the side, a strategy may distribute the item along it";
/// `Some(fraction)` pins the item to that edge position
/// (`HALF` = centered). A corner seat (`anchor` =
/// [`TableAnchor::Corner`]) pins to the corner point itself - `offset`
/// is meaningless there - and faces diagonally into the surface (see
/// [`TableCorner::diagonal`]). Which *user* sits there stays consumer
/// domain.
///
/// No `zvariant::Type` impl: `Option<Fraction>` has no D-Bus signature
/// (the format knows no nullable) - wire consumers transport a seat as
/// a `(TableAnchor, f64)` pair with `NaN` for an unpinned offset.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject, async_graphql::InputObject))]
#[cfg_attr(feature = "async-graphql", graphql(input_name = "SeatInput"))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Seat {
    /// What the seat attaches to - a table edge or a table corner.
    /// Reads the legacy `side` spelling, writes `anchor` (untagged
    /// `TableAnchor`: `"bottom"` or `"bottom_left"`).
    #[serde(alias = "side")]
    pub anchor: TableAnchor,
    /// Position along the edge axis (`0.0` = edge start, `1.0` = edge
    /// end, `0.5` = centered). `None` leaves distribution along the
    /// side to the strategy - and is the only meaningful state for
    /// corner seats, which pin to a point.
    pub offset: Option<Fraction>,
}

impl Seat {
    /// A seat assigned to `side` without a pinned position - a
    /// strategy distributes the item along the edge.
    pub const fn new(side: TableSide) -> Self {
        Self {
            anchor: TableAnchor::Side(side),
            offset: None,
        }
    }

    /// A seat pinned to `offset` along the edge of `side`.
    pub const fn at(side: TableSide, offset: Fraction) -> Self {
        Self {
            anchor: TableAnchor::Side(side),
            offset: Some(offset),
        }
    }

    /// A seat centered on `side`'s edge.
    pub const fn center(side: TableSide) -> Self {
        Self::at(side, Fraction::HALF)
    }

    /// A seat pinned to `corner` - the corner point, diagonally
    /// facing.
    pub const fn at_corner(corner: TableCorner) -> Self {
        Self {
            anchor: TableAnchor::Corner(corner),
            offset: None,
        }
    }

    /// The edge this seat anchors to - `None` for corner seats.
    pub const fn side(&self) -> Option<TableSide> {
        self.anchor.side()
    }

    /// The corner this seat anchors to - `None` for edge seats.
    pub const fn corner(&self) -> Option<TableCorner> {
        self.anchor.corner()
    }

    /// The seat one step clockwise: a `Side` seat steps to the next
    /// side, a `Corner` seat onto the edge its corner leaves by (the
    /// second of [`TableCorner::adjacent_sides`]). `offset` keeps.
    pub fn clockwise(&self) -> Self {
        match self.anchor {
            TableAnchor::Side(side) => Self {
                anchor: TableAnchor::Side(side.clockwise()),
                ..*self
            },
            TableAnchor::Corner(corner) => Self {
                anchor: TableAnchor::Side(corner.adjacent_sides().1),
                ..*self
            },
        }
    }

    /// The seat one step counter-clockwise - the mirror of
    /// [`Self::clockwise`]: a `Corner` seat steps onto the edge its
    /// corner is arrived on (the first of
    /// [`TableCorner::adjacent_sides`]).
    pub fn counter_clockwise(&self) -> Self {
        match self.anchor {
            TableAnchor::Side(side) => Self {
                anchor: TableAnchor::Side(side.counter_clockwise()),
                ..*self
            },
            TableAnchor::Corner(corner) => Self {
                anchor: TableAnchor::Side(corner.adjacent_sides().0),
                ..*self
            },
        }
    }

    /// The centered seat nearest a (free) rotation - always
    /// side-anchored.
    pub fn nearest(rotation: RotationRad) -> Self {
        Self::center(TableSide::nearest(rotation))
    }

    /// The seat a position inside `bounds` marks: [`TableSide::nearest_edge`]
    /// picks the edge, `offset` is the position's projection onto that
    /// edge's axis, clamped to `0.0..=1.0` - the inverse of the anchor
    /// math in [`Self::placement`].
    ///
    /// Always produces side-anchored seats - apply
    /// [`Self::corner_snapped`] when positions near a corner should
    /// pin to it instead.
    ///
    /// Used to derive a seat from a physical marker position (see
    /// [`crate::SeatPose`]). Degenerate (zero-extent) bounds pin the
    /// seat to the edge's center.
    pub fn from_position<U>(position: Vec2<U>, bounds: Rect<U>) -> Self {
        let side = TableSide::nearest_edge(position, bounds);
        let (coordinate, start, extent) = match side {
            TableSide::Bottom | TableSide::Top => (position.x, bounds.min.x, bounds.size.x),
            TableSide::Left | TableSide::Right => (position.y, bounds.min.y, bounds.size.y),
        };
        let offset = if extent > 0.0 {
            Fraction::new((coordinate - start) / extent).clamped()
        } else {
            Fraction::HALF
        };
        Self::at(side, offset)
    }

    /// The seat's position along the table perimeter, clockwise in
    /// edge-length units `0.0..4.0`: the bottom edge spans `0..1`
    /// (right-to-left, `offset` decreases), the left edge `1..2`
    /// (bottom-to-top), the top edge `2..3` (left-to-right), the right
    /// edge `3..4` (top-to-bottom) - continuous at the corners, so
    /// seats on neighboring sides compare directly. An unpinned
    /// `offset` resolves to `HALF`, like [`Self::placement`]. Corner
    /// seats sit at the integer boundary positions (see
    /// [`TableCorner::perimeter_position`]).
    ///
    /// The coordinate orders seats for "pass to the next occupied
    /// seat" and lets consumers position seat indicators around the
    /// table.
    pub fn perimeter_position(&self) -> f64 {
        match self.anchor {
            TableAnchor::Side(side) => {
                let offset = self.offset.unwrap_or(Fraction::HALF).as_f64();
                match side {
                    TableSide::Bottom => 1.0 - offset,
                    TableSide::Left => 2.0 - offset,
                    TableSide::Top => 2.0 + offset,
                    TableSide::Right => 3.0 + offset,
                }
            }
            TableAnchor::Corner(corner) => corner.perimeter_position(),
        }
    }

    /// The [`TableCorner`] nearer this seat's position: a corner seat
    /// resolves to itself; an edge seat with an `offset` below `HALF`
    /// resolves to the corner the edge starts from in the perimeter
    /// walk, at or above `HALF` to the corner it ends at - so a seat
    /// pinned to a shared corner agrees with its neighbor side's
    /// answer, matching `perimeter_position`.
    ///
    /// An unpinned `offset` resolves to `HALF`, like
    /// [`Self::placement`] - the edge's end corner.
    pub fn nearest_corner(&self) -> TableCorner {
        match self.anchor {
            TableAnchor::Corner(corner) => corner,
            TableAnchor::Side(side) => {
                let start_half = self.offset.unwrap_or(Fraction::HALF) < Fraction::HALF;
                match (side, start_half) {
                    (TableSide::Bottom, true) => TableCorner::BottomLeft,
                    (TableSide::Bottom, false) => TableCorner::BottomRight,
                    (TableSide::Left, true) => TableCorner::TopLeft,
                    (TableSide::Left, false) => TableCorner::BottomLeft,
                    (TableSide::Top, true) => TableCorner::TopLeft,
                    (TableSide::Top, false) => TableCorner::TopRight,
                    (TableSide::Right, true) => TableCorner::TopRight,
                    (TableSide::Right, false) => TableCorner::BottomRight,
                }
            }
        }
    }

    /// The distance along the edge to the nearer corner: `0.0` pinned
    /// to a corner (always the case for corner-anchored seats), `0.5`
    /// mid-edge. Consumers threshold this to decide when a seat counts
    /// as a corner seat (diagonal facing, corner regions) instead of
    /// an edge seat - see [`Self::corner_snapped`].
    ///
    /// An unpinned `offset` resolves to `HALF` - mid-edge, the
    /// maximum distance.
    pub fn corner_distance(&self) -> Fraction {
        match self.anchor {
            TableAnchor::Corner(_) => Fraction::ZERO,
            TableAnchor::Side(_) => {
                let offset = self.offset.unwrap_or(Fraction::HALF).as_f64();
                Fraction::new(offset.min(1.0 - offset))
            }
        }
    }

    /// The seat re-anchored to the nearer corner when it sits within
    /// `max_distance` of it ([`Self::corner_distance`]): the conversion
    /// producers apply when a dragged or derived seat enters a
    /// corner's snap radius. Corner-anchored seats and seats beyond
    /// the threshold come back unchanged - the call is idempotent.
    pub fn corner_snapped(&self, max_distance: Fraction) -> Self {
        if self.corner_distance() <= max_distance {
            Self::at_corner(self.nearest_corner())
        } else {
            *self
        }
    }

    /// The occupied seat one step clockwise along the table perimeter:
    /// the roster seat with the smallest positive distance in
    /// [`Self::perimeter_position`]. Empty sides are skipped, several
    /// seats on one side are visited in order, and a seat at this
    /// seat's own position does not count.
    ///
    /// Returns `None` when `roster` is empty or holds no position
    /// other than this seat's.
    pub fn next_in(&self, roster: &[Seat]) -> Option<Seat> {
        self.step_in(roster, true)
    }

    /// The occupied seat one step counter-clockwise - the mirror of
    /// [`Self::next_in`].
    pub fn previous_in(&self, roster: &[Seat]) -> Option<Seat> {
        self.step_in(roster, false)
    }

    /// Shared walk of `next_in`/`previous_in`: picks the roster seat
    /// with the smallest strictly-positive perimeter distance in the
    /// chosen direction.
    fn step_in(&self, roster: &[Seat], clockwise: bool) -> Option<Seat> {
        let here = self.perimeter_position();
        let mut best: Option<(Seat, f64)> = None;
        for seat in roster {
            let position = seat.perimeter_position();
            let distance = if clockwise { position - here } else { here - position }.rem_euclid(4.0);
            if distance <= f64::EPSILON {
                continue;
            }
            if best.is_none_or(|(_, shortest)| distance < shortest) {
                best = Some((*seat, distance));
            }
        }
        best.map(|(seat, _)| seat)
    }

    /// Places `footprint` in front of this seat: `margin` (scalar in
    /// the space of `bounds`) off the anchor, positioned along the
    /// edge at `offset` (unpinned offsets resolve to `HALF`) or on the
    /// corner point's diagonal lane, rotated so a user sitting there
    /// reads it correctly ([`TableAnchor::rotation`]).
    ///
    /// `footprint` is the item's extent *as displayed at the seat's
    /// rotation* - compute it with [`crate::footprint_for`] or
    /// [`Vec2::rotated_bounds`] when the placement changes orientation.
    pub fn placement<U>(&self, bounds: Rect<U>, footprint: Vec2<U>, margin: impl Into<Distance<U>>) -> Placement<U> {
        let margin = margin.into().as_f64();
        let offset = self.offset.unwrap_or(Fraction::HALF).as_f64();
        let center = match self.anchor {
            TableAnchor::Side(side) => match side {
                TableSide::Bottom => Vec2::new(bounds.min.x + bounds.size.x * offset, bounds.min.y + bounds.size.y - margin - footprint.y / 2.0),
                TableSide::Left => Vec2::new(bounds.min.x + margin + footprint.x / 2.0, bounds.min.y + bounds.size.y * offset),
                TableSide::Top => Vec2::new(bounds.min.x + bounds.size.x * offset, bounds.min.y + margin + footprint.y / 2.0),
                TableSide::Right => Vec2::new(bounds.min.x + bounds.size.x - margin - footprint.x / 2.0, bounds.min.y + bounds.size.y * offset),
            },
            TableAnchor::Corner(corner) => {
                let origin = corner.origin(bounds);
                let inward = (bounds.center() - origin).normalized();
                // The footprint's half-extent along the inward diagonal.
                let half = self.perpendicular_extent(footprint, inward) / 2.0;
                origin + inward * (margin + half)
            }
        };
        Placement::new(center, self.anchor.rotation(), footprint)
    }

    /// Places the item in the best free spot nearest this seat: like
    /// [`Self::placement`], but `taken` items are treated as physical
    /// obstacles and the item slips into the closest free lateral gap
    /// instead of stacking on them.
    ///
    /// `taken` holds each occupying item as `(center, footprint)` -
    /// its live center and displayed extent; *every* item near the
    /// seat counts, regardless of any seat assignment. Spots are
    /// evaluated as lanes perpendicular to the anchor: lane 0 is the
    /// edge lane at `margin` inset (the preferred position), deeper
    /// lanes stack behind it; corner seats fan out along the corner's
    /// diagonal towards the bounds' center. Within a lane the free
    /// center with the smallest lateral distance wins, so slots freed
    /// by removed items are reused and a bigger item only takes a
    /// middle slot when it actually fits between its neighbors with
    /// `gap` clearance. Candidates are scored by seat-space distance
    /// `hypot(offset, ROW_JUMP_WEIGHT * depth)`, so a card may leave
    /// the edge lane when the queue there reaches notably farther
    /// from the seat than a spot behind the first row.
    pub fn fanned_placement<U>(
        &self,
        bounds: Rect<U>,
        footprint: Vec2<U>,
        margin: impl Into<Distance<U>>,
        taken: &[(Vec2<U>, Vec2<U>)],
        gap: impl Into<Distance<U>>,
    ) -> Placement<U> {
        let margin = margin.into().as_f64();
        let gap = gap.into().as_f64();
        /// Perpendicular depth counts this much when scoring lanes -
        /// staying on the edge is preferred unless the queue there is
        /// notably farther from the seat.
        const ROW_JUMP_WEIGHT: f64 = 2.0;

        let mut placement = self.placement(bounds, footprint, margin);
        let (right, inward) = self.lane_frame(bounds);
        let lane_anchor = placement.center;
        let own_t = self.tangential_extent(footprint, right) / 2.0;
        let own_p = self.perpendicular_extent(footprint, inward) / 2.0;
        let anchor_inset = margin + own_p;

        let (mut best_offset, mut best_depth, mut best_score) = (0.0, 0.0, f64::MAX);
        let mut lane_inset = anchor_inset;
        loop {
            let mut blocked = Vec::new();
            let mut inner_edge = lane_inset;
            for &(center, item_footprint) in taken {
                let item_inset = self.inset_of(center, bounds);
                let item_p = self.perpendicular_extent(item_footprint, inward) / 2.0;
                if (item_inset - lane_inset).abs() >= item_p + own_p + gap {
                    continue;
                }
                inner_edge = inner_edge.max(item_inset + item_p);
                let delta = center - lane_anchor;
                let offset = delta.x * right.x + delta.y * right.y;
                let item_t = self.tangential_extent(item_footprint, right) / 2.0;
                blocked.push((offset - item_t - gap - own_t, offset + item_t + gap + own_t));
            }
            let depth = lane_inset - anchor_inset;
            let offset = nearest_free_slot(&mut blocked);
            let weighted = ROW_JUMP_WEIGHT * depth;
            let score = (offset * offset + weighted * weighted).sqrt();
            if score < best_score {
                (best_offset, best_depth, best_score) = (offset, depth, score);
            }
            // An empty lane has no inner edge to stack the next lane
            // behind; deeper lanes only score worse once their depth
            // alone already beats the best candidate.
            if blocked.is_empty() || weighted >= best_score {
                break;
            }
            lane_inset = inner_edge + gap + own_p;
        }
        placement.center += right * best_offset + inward * best_depth;
        placement
    }

    /// The seat's lane frame: `right` is the lateral direction along
    /// the seat's edge (a corner's diagonal normal), `inward` the
    /// perpendicular direction into the surface (the corner's diagonal
    /// towards the bounds' center).
    fn lane_frame<U>(&self, bounds: Rect<U>) -> (Vec2<U>, Vec2<U>) {
        match self.anchor {
            TableAnchor::Side(side) => {
                let right: Vec2<U> = side.right_direction();
                (right, Vec2::new(right.y, -right.x))
            }
            TableAnchor::Corner(corner) => {
                let inward = (bounds.center() - corner.origin(bounds)).normalized();
                (Vec2::new(-inward.y, inward.x), inward)
            }
        }
    }

    /// The item's extent along the lane's lateral axis - x/y by edge
    /// for side seats, the box's projection onto `right` for corner
    /// seats (axis-aligned `right` makes the projection exact there).
    fn tangential_extent<U>(&self, footprint: Vec2<U>, right: Vec2<U>) -> f64 {
        footprint.x * right.x.abs() + footprint.y * right.y.abs()
    }

    /// The item's extent along the lane's inward axis - y/x by edge
    /// for side seats, the box's projection onto `inward` for corner
    /// seats.
    fn perpendicular_extent<U>(&self, footprint: Vec2<U>, inward: Vec2<U>) -> f64 {
        footprint.x * inward.x.abs() + footprint.y * inward.y.abs()
    }

    /// The distance of a center point inward from this seat's anchor -
    /// off the edge for side seats, along the diagonal off the corner
    /// point for corner seats.
    fn inset_of<U>(&self, center: Vec2<U>, bounds: Rect<U>) -> f64 {
        match self.anchor {
            TableAnchor::Side(side) => match side {
                TableSide::Bottom => bounds.min.y + bounds.size.y - center.y,
                TableSide::Top => center.y - bounds.min.y,
                TableSide::Left => center.x - bounds.min.x,
                TableSide::Right => bounds.min.x + bounds.size.x - center.x,
            },
            TableAnchor::Corner(corner) => {
                let inward = (bounds.center() - corner.origin(bounds)).normalized();
                (center - corner.origin(bounds)).dot::<f64>(&inward)
            }
        }
    }
}

/// The center coordinate on a 1D lane nearest `0` where `blocked`
/// intervals (in newcomer-center space, already expanded by gap and
/// own half-extent) leave room. Interval boundaries count as free -
/// landing exactly on a boundary means exactly `gap` clearance.
/// Prefers the positive direction on ties.
fn nearest_free_slot(blocked: &mut [(f64, f64)]) -> f64 {
    blocked.sort_by(|left, right| left.0.partial_cmp(&right.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut merged: Vec<(f64, f64)> = Vec::with_capacity(blocked.len());
    for &(left, right) in blocked.iter() {
        match merged.last_mut() {
            Some((_, merged_right)) if left <= *merged_right => *merged_right = merged_right.max(right),
            _ => merged.push((left, right)),
        }
    }
    let is_free = |candidate: f64| merged.iter().all(|&(left, right)| candidate <= left || candidate >= right);
    std::iter::once(0.0)
        .chain(merged.iter().flat_map(|&(left, right)| [left, right]))
        .filter(|&candidate| is_free(candidate))
        .min_by(|left, right| {
            left.abs()
                .partial_cmp(&right.abs())
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(right.partial_cmp(left).unwrap_or(std::cmp::Ordering::Equal))
        })
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::Seat;
    use crate::TableCorner;
    use crate::TableSide;
    use smearor_commons_geometry::EighthTurn;
    use smearor_commons_geometry::Fraction;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::QuarterTurn;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::Rotation;
    use smearor_commons_geometry::RotationRad;
    use smearor_commons_geometry::Vec2;

    fn bounds() -> Rect<Pixels> {
        Rect {
            min: Vec2::new(0.0, 0.0),
            size: Vec2::new(400.0, 300.0),
        }
    }

    /// `perimeter_position` is continuous at the corners: a seat pinned
    /// to a shared corner agrees with its neighbor side's value - and
    /// with the corner-anchored seat's.
    #[test]
    fn perimeter_is_continuous_at_corners() {
        assert_eq!(Seat::at(TableSide::Bottom, Fraction::new(0.0)).perimeter_position(), 1.0);
        assert_eq!(Seat::at(TableSide::Left, Fraction::new(1.0)).perimeter_position(), 1.0);
        assert_eq!(Seat::at(TableSide::Left, Fraction::new(0.0)).perimeter_position(), 2.0);
        assert_eq!(Seat::at(TableSide::Top, Fraction::new(0.0)).perimeter_position(), 2.0);
        assert_eq!(Seat::at(TableSide::Top, Fraction::new(1.0)).perimeter_position(), 3.0);
        assert_eq!(Seat::at(TableSide::Right, Fraction::new(0.0)).perimeter_position(), 3.0);
        for corner in TableCorner::ALL {
            assert_eq!(Seat::at_corner(corner).perimeter_position(), corner.perimeter_position());
        }
    }

    /// `nearest_corner` agrees with `perimeter_position`: a seat
    /// pinned to a shared corner resolves to that corner from both
    /// neighbor sides - and from the corner anchor itself.
    #[test]
    fn nearest_corner_is_continuous_at_corners() {
        assert_eq!(Seat::at(TableSide::Bottom, Fraction::new(0.0)).nearest_corner(), TableCorner::BottomLeft);
        assert_eq!(Seat::at(TableSide::Left, Fraction::new(1.0)).nearest_corner(), TableCorner::BottomLeft);
        assert_eq!(Seat::at(TableSide::Left, Fraction::new(0.0)).nearest_corner(), TableCorner::TopLeft);
        assert_eq!(Seat::at(TableSide::Top, Fraction::new(0.0)).nearest_corner(), TableCorner::TopLeft);
        assert_eq!(Seat::at(TableSide::Top, Fraction::new(1.0)).nearest_corner(), TableCorner::TopRight);
        assert_eq!(Seat::at(TableSide::Right, Fraction::new(0.0)).nearest_corner(), TableCorner::TopRight);
        assert_eq!(Seat::at(TableSide::Right, Fraction::new(1.0)).nearest_corner(), TableCorner::BottomRight);
        assert_eq!(Seat::at(TableSide::Bottom, Fraction::new(1.0)).nearest_corner(), TableCorner::BottomRight);
        for corner in TableCorner::ALL {
            assert_eq!(Seat::at_corner(corner).nearest_corner(), corner);
        }
    }

    /// `corner_distance` measures to the nearer corner: `0.0` pinned
    /// (edge ends and corner anchors alike), `0.5` mid-edge, and an
    /// unpinned offset reads as mid-edge.
    #[test]
    fn corner_distance_measures_to_nearer_corner() {
        assert_eq!(Seat::at(TableSide::Bottom, Fraction::new(0.0)).corner_distance(), Fraction::ZERO);
        assert_eq!(Seat::at(TableSide::Bottom, Fraction::new(1.0)).corner_distance(), Fraction::ZERO);
        assert_eq!(Seat::at(TableSide::Bottom, Fraction::new(0.25)).corner_distance(), Fraction::new(0.25));
        assert_eq!(Seat::at(TableSide::Bottom, Fraction::new(0.75)).corner_distance(), Fraction::new(0.25));
        assert_eq!(Seat::center(TableSide::Bottom).corner_distance(), Fraction::HALF);
        assert_eq!(Seat::new(TableSide::Bottom).corner_distance(), Fraction::HALF);
        assert_eq!(Seat::at_corner(TableCorner::TopLeft).corner_distance(), Fraction::ZERO);
    }

    /// `corner_snapped` re-anchors a near-corner seat to its corner,
    /// leaves mid-edge seats alone and is idempotent.
    #[test]
    fn corner_snapped_reanchors_near_corners() {
        let snap = Fraction::new(0.1);
        assert_eq!(
            Seat::at(TableSide::Bottom, Fraction::new(0.05)).corner_snapped(snap),
            Seat::at_corner(TableCorner::BottomLeft)
        );
        assert_eq!(
            Seat::at(TableSide::Right, Fraction::new(0.95)).corner_snapped(snap),
            Seat::at_corner(TableCorner::BottomRight)
        );
        // Beyond the threshold the seat keeps its side anchor.
        let mid = Seat::at(TableSide::Bottom, Fraction::new(0.2));
        assert_eq!(mid.corner_snapped(snap), mid);
        // Idempotent on corner-anchored seats.
        let corner = Seat::at_corner(TableCorner::TopRight);
        assert_eq!(corner.corner_snapped(snap), corner);
    }

    /// `next_in` skips empty sides and visits two seats on one side in
    /// order; `previous_in` is its exact inverse.
    #[test]
    fn next_in_visits_occupied_seats_only() {
        let roster = [
            Seat::center(TableSide::Bottom),
            Seat::center(TableSide::Right),
            Seat::at(TableSide::Top, Fraction::new(0.25)),
            Seat::at(TableSide::Top, Fraction::new(0.75)),
        ];
        let [a, b, c, d] = roster;
        // Clockwise A (bottom) -> C (top-left) -> D (top-right) -> B (right) -> A.
        assert_eq!(a.next_in(&roster), Some(c));
        assert_eq!(c.next_in(&roster), Some(d));
        assert_eq!(d.next_in(&roster), Some(b));
        assert_eq!(b.next_in(&roster), Some(a));
        // Counter-clockwise runs the tour backwards.
        assert_eq!(a.previous_in(&roster), Some(b));
        assert_eq!(c.previous_in(&roster), Some(a));
    }

    /// Corner seats walk the roster by their integer perimeter
    /// position like any seat.
    #[test]
    fn next_in_visits_corner_seats() {
        let roster = [Seat::center(TableSide::Bottom), Seat::at_corner(TableCorner::TopLeft)];
        assert_eq!(roster[0].next_in(&roster), Some(roster[1]));
        assert_eq!(roster[1].next_in(&roster), Some(roster[0]));
    }

    /// An unpinned seat resolves to `HALF` for ordering, like
    /// `placement` does for positioning.
    #[test]
    fn next_in_treats_unpinned_as_centered() {
        let roster = [Seat::new(TableSide::Bottom), Seat::new(TableSide::Top)];
        assert_eq!(Seat::center(TableSide::Bottom).next_in(&roster), Some(roster[1]));
    }

    /// No roster or only the own position means there is no next seat.
    #[test]
    fn next_in_without_other_seats_is_none() {
        let me = Seat::center(TableSide::Bottom);
        assert_eq!(me.next_in(&[]), None);
        assert_eq!(me.next_in(&[me]), None);
    }

    /// A seat outside the roster still finds the next occupied seat
    /// after its own perimeter position.
    #[test]
    fn next_in_from_unlisted_position() {
        let roster = [Seat::center(TableSide::Right), Seat::center(TableSide::Bottom)];
        assert_eq!(Seat::center(TableSide::Top).next_in(&roster), Some(roster[0]));
    }

    /// Items queueing at a seat fan out beside each other: the second
    /// to the seated user's right, the third to their left, each with
    /// `gap` clearance - nothing overlaps.
    #[test]
    fn fanned_placement_alternates_right_then_left() {
        let seat = Seat::center(TableSide::Bottom);
        let footprint = Vec2::new(100.0, 50.0);
        let margin = 10.0;
        // Bottom-center anchor: (200, 300 - 10 - 25) = (200, 265).
        let first = seat.fanned_placement(bounds(), footprint, margin, &[], margin);
        assert_eq!(first.center, Vec2::new(200.0, 265.0));

        let second = seat.fanned_placement(bounds(), footprint, margin, &[(first.center, footprint)], margin);
        // Right of the seated user is +x: 50 + 10 + 50 beyond the anchor.
        assert_eq!(second.center, Vec2::new(310.0, 265.0));

        let taken = [(first.center, footprint), (second.center, footprint)];
        let third = seat.fanned_placement(bounds(), footprint, margin, &taken, margin);
        assert_eq!(third.center, Vec2::new(90.0, 265.0));
    }

    /// "Right" is relative to the seated user: at the top edge they
    /// face down the board, so their right is screen-left (-x).
    #[test]
    fn fanned_placement_right_is_user_relative() {
        let seat = Seat::at(TableSide::Top, Fraction::new(0.25));
        let footprint = Vec2::new(100.0, 50.0);
        let first = seat.fanned_placement(bounds(), footprint, 10.0, &[], 10.0);
        // Top edge at offset 0.25: (400 * 0.25, 10 + 25) = (100, 35).
        assert_eq!(first.center, Vec2::new(100.0, 35.0));

        let second = seat.fanned_placement(bounds(), footprint, 10.0, &[(first.center, footprint)], 10.0);
        // The user's right is -x: 100 - (50 + 10 + 50) = -10.
        assert_eq!(second.center, Vec2::new(-10.0, 35.0));
    }

    /// Occupancy is physical: an item merely near the seat's lateral
    /// column but off the edge lane reserves no space - the newcomer
    /// still lands at the anchor.
    #[test]
    fn fanned_placement_ignores_items_off_the_lane() {
        let seat = Seat::center(TableSide::Bottom);
        let footprint = Vec2::new(100.0, 50.0);
        // Floating mid-table (inset 150, the lane sits at 35).
        let off_lane = (Vec2::new(200.0, 150.0), footprint);
        let placement = seat.fanned_placement(bounds(), footprint, 10.0, &[off_lane], 10.0);
        assert_eq!(placement.center, Vec2::new(200.0, 265.0));
    }

    /// Freed slots are reused: a gap between two items is filled at
    /// the position nearest the seat when the item fits with `gap`
    /// clearance on both sides.
    #[test]
    fn fanned_placement_reuses_freed_slot() {
        let seat = Seat::center(TableSide::Bottom);
        let footprint = Vec2::new(100.0, 50.0);
        let taken = [(Vec2::new(200.0, 265.0), footprint), (Vec2::new(510.0, 265.0), footprint)];
        // The free lane point nearest the anchor is +110.
        let placement = seat.fanned_placement(bounds(), footprint, 10.0, &taken, 10.0);
        assert_eq!(placement.center, Vec2::new(310.0, 265.0));
    }

    /// A wider item only takes a middle slot when it fits between the
    /// neighbors with `gap` clearance.
    #[test]
    fn fanned_placement_wide_item_checks_clearance() {
        let seat = Seat::center(TableSide::Bottom);
        let slim = Vec2::new(100.0, 50.0);
        let wide = Vec2::new(300.0, 50.0);
        // The gap between the two slim items is 210 wide - too narrow
        // for the wide item (300 + 2*10). The nearest free spot is
        // behind the row (depth 60, weighted 120 < 210 lateral).
        let narrow_gap = [(Vec2::new(200.0, 265.0), slim), (Vec2::new(510.0, 265.0), slim)];
        let placement = seat.fanned_placement(bounds(), wide, 10.0, &narrow_gap, 10.0);
        assert_eq!(placement.center, Vec2::new(200.0, 205.0));

        // With the right neighbor farther out the middle gap would
        // fit, but the lane behind the anchor is closer - unless that
        // lane is occupied too: then the clearance check decides and
        // the wide item takes the middle slot.
        let occupied_behind = (Vec2::new(200.0, 205.0), slim);
        let wide_gap = [(Vec2::new(200.0, 265.0), slim), (Vec2::new(710.0, 265.0), slim), occupied_behind];
        let placement = seat.fanned_placement(bounds(), wide, 10.0, &wide_gap, 10.0);
        assert_eq!(placement.center, Vec2::new(410.0, 265.0));
    }

    /// A long edge queue lets the card leave the edge lane: a spot
    /// behind the first row is closer to the seat than the far end.
    #[test]
    fn fanned_placement_escapes_behind_the_edge_row() {
        let seat = Seat::center(TableSide::Bottom);
        let footprint = Vec2::new(100.0, 50.0);
        let taken: Vec<(Vec2<Pixels>, Vec2<Pixels>)> = [0.0, 110.0, -110.0, 220.0, 330.0]
            .iter()
            .map(|offset| (Vec2::new(200.0 + offset, 265.0), footprint))
            .collect();
        // The edge candidate sits at o = -220; the lane behind the row
        // (depth 60, weighted 120) is closer to the seat.
        let placement = seat.fanned_placement(bounds(), footprint, 10.0, &taken, 10.0);
        assert_eq!(placement.center, Vec2::new(200.0, 205.0));
    }

    /// `placement` puts the footprint against the correct edge,
    /// `margin` off it, centered on the edge axis, rotated for
    /// the side.
    #[test]
    fn placement_attaches_to_each_edge() {
        let footprint = Vec2::new(100.0, 50.0);
        let cases = [
            (TableSide::Bottom, 200.0, 300.0 - 24.0 - 25.0, QuarterTurn::Deg0),
            (TableSide::Left, 24.0 + 50.0, 150.0, QuarterTurn::Deg90),
            (TableSide::Top, 200.0, 24.0 + 25.0, QuarterTurn::Deg180),
            (TableSide::Right, 400.0 - 24.0 - 50.0, 150.0, QuarterTurn::Deg270),
        ];
        for (side, x, y, turn) in cases {
            let placement = Seat::center(side).placement(bounds(), footprint, 24.0);
            assert!((placement.center.x - x).abs() < 1e-9, "{side:?} x");
            assert!((placement.center.y - y).abs() < 1e-9, "{side:?} y");
            assert_eq!(placement.rotation, Rotation::QuarterTurn(turn));
        }
    }

    /// A corner seat places its footprint on the diagonal lane
    /// towards the bounds' center, rotated to the corner's eighth
    /// turn.
    #[test]
    fn placement_attaches_to_each_corner() {
        let footprint = Vec2::new(50.0, 50.0);
        let cases = [
            (TableCorner::BottomLeft, EighthTurn::Deg45),
            (TableCorner::TopLeft, EighthTurn::Deg135),
            (TableCorner::TopRight, EighthTurn::Deg225),
            (TableCorner::BottomRight, EighthTurn::Deg315),
        ];
        for (corner, turn) in cases {
            let placement = Seat::at_corner(corner).placement(bounds(), footprint, 24.0);
            let origin = corner.origin(bounds());
            let inward = (bounds().center() - origin).normalized();
            let half = (footprint.x * inward.x.abs() + footprint.y * inward.y.abs()) / 2.0;
            let expected = origin + inward * (24.0 + half);
            assert!((placement.center.x - expected.x).abs() < 1e-9, "{corner:?} x");
            assert!((placement.center.y - expected.y).abs() < 1e-9, "{corner:?} y");
            assert_eq!(placement.rotation, Rotation::EighthTurn(turn));
        }
    }

    /// A corner seat's fan-out runs along the corner's diagonal: a
    /// second item slips beside the first on the same lane.
    #[test]
    fn fanned_placement_at_corner_stays_on_the_diagonal() {
        let seat = Seat::at_corner(TableCorner::BottomRight);
        let footprint = Vec2::new(50.0, 50.0);
        let first = seat.fanned_placement(bounds(), footprint, 10.0, &[], 10.0);
        let second = seat.fanned_placement(bounds(), footprint, 10.0, &[(first.center, footprint)], 10.0);
        // Both centers sit on the same diagonal lane (equal inset
        // along the bisector); the second slips laterally off it.
        let inward = (bounds().center() - TableCorner::BottomRight.origin(bounds())).normalized();
        let right = Vec2::new(-inward.y, inward.x);
        let inset_first: f64 = (first.center - TableCorner::BottomRight.origin(bounds())).dot::<f64>(&inward);
        let inset_second: f64 = (second.center - TableCorner::BottomRight.origin(bounds())).dot::<f64>(&inward);
        assert!((inset_first - inset_second).abs() < 1e-9);
        let lateral: f64 = (second.center - first.center).dot::<f64>(&right).abs();
        assert!(lateral >= 50.0 + 10.0);
    }

    /// A pinned offset positions the footprint along the edge axis.
    #[test]
    fn offset_moves_along_the_edge() {
        let footprint = Vec2::new(50.0, 50.0);
        let quarter = Seat::at(TableSide::Bottom, Fraction::new(0.25)).placement(bounds(), footprint, 0.0);
        assert!((quarter.center.x - 100.0).abs() < 1e-9);
        let top = Seat::at(TableSide::Left, Fraction::new(0.75)).placement(bounds(), footprint, 0.0);
        assert!((top.center.y - 225.0).abs() < 1e-9);
    }

    /// Stepping keeps the offset while the side moves.
    #[test]
    fn clockwise_keeps_offset() {
        let seat = Seat::at(TableSide::Bottom, Fraction::new(0.25));
        assert_eq!(seat.clockwise(), Seat::at(TableSide::Left, Fraction::new(0.25)));
        assert_eq!(seat.counter_clockwise(), Seat::at(TableSide::Right, Fraction::new(0.25)));
    }

    /// A corner seat steps onto the edge its corner leaves by - the
    /// walk `Bottom -> Left` arriving at `BottomLeft` continues onto
    /// `Left`, backwards onto `Bottom`.
    #[test]
    fn clockwise_from_corner_steps_onto_the_leaving_edge() {
        let seat = Seat::at_corner(TableCorner::BottomLeft);
        assert_eq!(seat.clockwise(), Seat::new(TableSide::Left));
        assert_eq!(seat.counter_clockwise(), Seat::new(TableSide::Bottom));
        let seat = Seat::at_corner(TableCorner::TopRight);
        assert_eq!(seat.clockwise(), Seat::new(TableSide::Right));
        assert_eq!(seat.counter_clockwise(), Seat::new(TableSide::Top));
    }

    /// `nearest` yields the centered seat of the nearest side.
    #[test]
    fn nearest_is_centered() {
        assert_eq!(Seat::nearest(RotationRad::from_degrees(100.0)), Seat::center(TableSide::Left));
    }

    /// `from_position` derives side and offset from a marker position -
    /// the inverse of `placement`'s edge anchoring.
    #[test]
    fn from_position_derives_seat() {
        let cases = [
            // Quarter along the bottom edge, near it -> Bottom at 0.25.
            (Vec2::new(100.0, 290.0), Seat::at(TableSide::Bottom, Fraction::new(0.25))),
            // Three-quarters down the left edge -> Left at 0.75.
            (Vec2::new(10.0, 225.0), Seat::at(TableSide::Left, Fraction::new(0.75))),
            // Edge centers.
            (Vec2::new(200.0, 10.0), Seat::at(TableSide::Top, Fraction::new(0.5))),
            (Vec2::new(395.0, 150.0), Seat::at(TableSide::Right, Fraction::new(0.5))),
        ];
        for (position, expected) in cases {
            assert_eq!(Seat::from_position(position, bounds()), expected, "{position:?}");
        }
    }

    /// Positions projecting past an edge's end clamp the offset into
    /// `0.0..=1.0` instead of extrapolating. `nearest_edge` picks a
    /// side whose span contains the projection, so clamping only
    /// bites on outside-corner ties and barely-outside positions.
    #[test]
    fn from_position_clamps_offset() {
        // Left of and above the corner: Left wins the Left/Top
        // distance tie (ALL order), the y-projection past the edge
        // start clamps to 0.
        assert_eq!(Seat::from_position(Vec2::new(-1.0, -1.0), bounds()), Seat::at(TableSide::Left, Fraction::ZERO));
        // Outside-corner tie: Bottom and Right equally near - Bottom
        // wins ALL order, the x-projection past the edge end clamps
        // to 1.
        assert_eq!(Seat::from_position(Vec2::new(450.0, 350.0), bounds()), Seat::at(TableSide::Bottom, Fraction::ONE));
    }

    /// Zero-extent bounds cannot divide - the seat pins to the
    /// nearest edge's center (Left wins the Left/Right distance tie
    /// by `ALL` order) instead of producing `NaN`.
    #[test]
    fn from_position_handles_degenerate_bounds() {
        let flat: Rect<Pixels> = Rect {
            min: Vec2::new(0.0, 0.0),
            size: Vec2::new(0.0, 300.0),
        };
        assert_eq!(Seat::from_position(Vec2::new(0.0, 150.0), flat), Seat::at(TableSide::Left, Fraction::HALF));
    }

    /// Serde round-trips side- and corner-anchored seats, with and
    /// without a pinned offset.
    #[test]
    fn serde_round_trip() {
        for seat in [
            Seat::new(TableSide::Top),
            Seat::center(TableSide::Bottom),
            Seat::at(TableSide::Left, Fraction::new(0.3)),
            Seat::at_corner(TableCorner::TopLeft),
        ] {
            let json = serde_json::to_string(&seat).expect("serialize");
            assert_eq!(serde_json::from_str::<Seat>(&json).expect("deserialize"), seat);
        }
    }

    /// Layouts written with the legacy `side` field name still parse -
    /// the alias keeps the stored anchor.
    #[test]
    fn serde_reads_legacy_side_field() {
        let json = r#"{"side":"left","offset":0.5}"#;
        assert_eq!(serde_json::from_str::<Seat>(json).expect("deserialize"), Seat::center(TableSide::Left));
    }

    #[cfg(feature = "schemars")]
    #[test]
    fn json_schema_has_anchor_and_offset() {
        let schema = serde_json::to_value(schemars::schema_for!(Seat)).unwrap();
        let text = schema.to_string();
        assert!(text.contains("\"anchor\"") && text.contains("\"offset\""));
    }

    #[cfg(feature = "async-graphql")]
    #[test]
    fn seat_in_schema_sdl() {
        struct Query;

        #[async_graphql::Object]
        impl Query {
            async fn seat(&self) -> Seat {
                Seat::center(TableSide::Bottom)
            }
        }

        struct Mutation;

        #[async_graphql::Object]
        impl Mutation {
            async fn assign_seat(&self, _seat: Seat) -> bool {
                true
            }
        }

        let sdl = async_graphql::Schema::build(Query, Mutation, async_graphql::EmptySubscription).finish().sdl();
        assert!(sdl.contains("type Seat"));
        assert!(sdl.contains("input SeatInput"));
    }
}
