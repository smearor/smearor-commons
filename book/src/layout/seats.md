# TableSides & Seats

The crate's core vocabulary: which edge of the table an item faces,
and where along that edge it belongs.

<figure class="diagram">
  <img src="img/seats.svg" alt="Tabletop diagram: four sides with items rotated to face their edge, seats along the perimeter">
  <figcaption>items rotate to face their side — upside down for the Top seat</figcaption>
</figure>

## `TableSide`

The four edges, tied to geometry's `QuarterTurn`: `Bottom` = `Deg0`,
`Left` = `Deg90`, `Top` = `Deg180`, `Right` = `Deg270` — each side owns
a 90° sector centered on its orientation.

```rust
use smearor_commons_layout::TableSide;
use smearor_commons_geometry::{RotationRad, Vec2};

TableSide::ALL;                          // [Bottom, Left, Top, Right] — clockwise
TableSide::Bottom.clockwise();           // Left
TableSide::Left.to_quarter_turn();       // QuarterTurn::Deg90
TableSide::Left.right_direction::<()>(); // Vec2(1.0, 0.0) — reading direction

// snap helpers — orientation and position variants
TableSide::nearest(RotationRad::new(0.6));            // Left (34° → 90° sector)
TableSide::nearest_edge(marker_pos, table_bounds);    // closest edge by distance
```

`nearest` resolves exact sector boundaries (45°/135°/…) to the
clockwise-next side; `nearest_edge` derives a side from a physical
position — ties resolve to `Bottom` first, in `ALL` order.
`anchor_weights()` translates a side into the matching
`AnchorWeights` corner for flow-style anchoring.

## `SideSet` — several sides at once

A non-empty bitmask set of `TableSide`s — `EdgeStripLayout` takes its
edge selection as a `SideSet` so "at least one side" is a type-level
invariant, not a convention:

```rust
use smearor_commons_layout::{SideSet, TableSide};

let sides = SideSet::try_from_sides([TableSide::Bottom, TableSide::Left])?;
sides.contains(TableSide::Left);   // true
sides.len();                       // 2 — always 1..=4
SideSet::ALL;                      // all four
```

Membership and `iter()` follow the clockwise `TableSide::ALL` order,
so iteration is deterministic regardless of construction order; serde
is a list of side names (`["bottom","left"]`). An empty selection
reports `LayoutError::EmptySides`.

## `TableCorner` — the four meeting points

```rust
use smearor_commons_layout::TableCorner;
use smearor_commons_geometry::{EighthTurn, Rect, Vec2};

TableCorner::ALL;                          // perimeter order: BottomRight → BottomLeft → TopLeft → TopRight
TableCorner::BottomLeft.diagonal();        // EighthTurn::Deg45 — facing into the surface
TableCorner::TopLeft.adjacent_sides();     // (TableSide::Left, TableSide::Top)
TableCorner::BottomRight.origin(bounds);   // the corner's point inside bounds
TableCorner::from_perimeter(1.0);          // BottomLeft — shared inverse of Seat::perimeter_position
```

Where `TableSide` says *which edge* a seat belongs to, `TableCorner`
says *which corner* — the meeting point of two adjacent sides
(`adjacent_sides()` returns them in perimeter order). Corners sit at
the integer perimeter positions `0.0..3.0` that
`Seat::perimeter_position` wraps at, and `diagonal()` is the
`EighthTurn` between the adjacent edges' quarter turns — the rotation
corner-anchored items snap to instead of an edge's `QuarterTurn`.

## `Seat` — anchor plus optional edge offset

```rust
use smearor_commons_layout::{Seat, TableAnchor, TableCorner, TableSide};
use smearor_commons_geometry::Fraction;

Seat::new(TableSide::Left);                      // side only — strategy distributes
Seat::at(TableSide::Bottom, Fraction::new(0.3)); // pinned 30% along the edge
Seat::center(TableSide::Top);                    // pinned at HALF
Seat::at_corner(TableCorner::BottomLeft);        // pinned to the corner point
```

A seat's `anchor` is a `TableAnchor` — `Side(TableSide)` or
`Corner(TableCorner)`. An edge seat reads its `offset` (`None` or
`Some(Fraction)`, `0.0` = edge start) along the edge axis; the `None`
case matters: it says *"assigned to this side, spread me with the
others"* rather than *"center me"*. A corner seat pins to the corner
point itself — `offset` is meaningless there — and faces diagonally
into the surface.

`TableAnchor::rotation()` is the one lookup for the reading rotation:
the edge's `QuarterTurn` or the corner's diagonal `EighthTurn`
(45°/135°/225°/315°). Serde is untagged (`"bottom"`, `"bottom_left"`),
so a `TableSide` wire slot upgrades to an anchor transparently.

### Corner helpers

```rust
seat.nearest_corner()                    // the corner nearer the seat's position
seat.corner_distance()                   // 0.0 pinned / 0.5 mid-edge (corner anchors: 0.0)
seat.corner_snapped(Fraction::new(0.1))  // Side → Corner inside the snap radius
```

`corner_snapped` is the conversion producers apply when a dragged or
position-derived seat enters a corner's snap radius — the *decision*
lives where the seat is derived, and every downstream consumer reads
the explicit anchor.

## Perimeter navigation

`perimeter_position()` maps a seat to `0.0..4.0` — the bottom edge
`0..1` (right-to-left), left `1..2` (bottom-to-top), top `2..3`
(left-to-right), right `3..4` (top-to-bottom). Corners sit on the
integer boundary positions, so `next_in`/`previous_in` walk a roster
clockwise and counter-clockwise, skipping empty sides.

## Placement in front of a seat

```rust
seat.placement(bounds, footprint, margin)
// centered on the seat's edge position, `margin` off the edge,
// rotated to the side's quarter turn

seat.fanned_placement(bounds, footprint, margin, &taken, gap)
// like placement(), but picks the free spot nearest the seat —
// reuses gaps in the edge lane, may land a row behind when the
// lane is full
```

Corner seats place on the diagonal lane towards the bounds' center —
`margin` insets along the corner's bisector, the rotation is the
corner's `EighthTurn`. Fanning runs along the same diagonal.

`margin`/`gap` take `impl Into<Distance<U>>` — a bare `f64` reads as
the `bounds` coordinate space, a `Distance<Millimeters>` carries its
unit into the call.

## `SeatPose` — a seat with a face

`Seat { anchor, offset }` says *where*; `SeatPose { seat, orientation:
RotationRad }` adds *which way the user faces* — a free angle, not
snapped to the anchor's rotation. It offers the same navigation
(`perimeter_position`, `next_in`, `placement`, `fanned_placement`), so
consumers that model users-as-poses get identical ergonomics.

```rust
// keep a pose's free facing, but let near-corner seats read
// diagonally — the shared "corner seat = 45°" heuristic:
pose.corner_snapped_orientation(Fraction::new(0.2))
// seat within 20% of the edge → nearest_corner().diagonal()
// further out → pose.orientation, unchanged
```

Wire note: `Seat`/`SeatPose` deliberately have no `zbus::Type` impl —
`Option<Fraction>` has no D-Bus signature. They travel as
`(TableAnchor, f64)` / `(TableAnchor, f64, f64)` triples with `NaN`
for the unpinned offset.
