# Controls

![Widget specs gallery](img/widgets.svg)

`DrawControlOps` is the interactive widget family — specs carry a
`ControlState` and every method composes its chrome over the
primitive ops (plus text/icons where a spec is labeled). Backends
inherit the default composition and may override individual widgets
for a fused pass.

## State & colors

`ControlState` (`Normal`, `Hovered`, `Pressed`, `Selected`,
`Disabled`) is the spec's only interaction input — pointer plumbing
stays consumer-side. `state.derive(accent)` produces the
`ControlColors { fill, stroke, ink }` trio the defaults paint with:
`Normal` tints the accent faintly for `fill`, uses the accent itself
for `stroke`, and lifts `ink` to a readable luminance; `Hovered` and
`Pressed` lighten/brighten in steps; `Disabled` fades hard.

## Specs

- `Panel` — the shared chrome rect: `fill` plus optional
  `corner_radius` (faceted on raster, round on cairo) and `border`.
- `Button` — labeled panel; `label` renders centered via `DrawTextOps`,
  optional `icon` via `DrawIconOps`. `hit(point)` is the geometry
  source of truth for pointer routing.
- `Toggle` — a pill plus traveling knob; `position: Fraction` makes
  the switch animatable, `knob_center` locates the handle.
- `Slider` — track plus knob; `knob_center`, `fraction_at(point)` and
  `hit` define render and drag math in one place.
- `Dial` — rotary control on `Circle` + `Arc`; `angle_for` /
  `value_at` invert each other, `hit` tests the disc.
- `SectorButton` — an `Annulus` sector with a `label` on the bisector
  (`label_anchor`); `hit` requires annulus *and* arc membership —
  the bridge into radial `OrbitLayout` menus.
- `Checkbox` — a box plus a three-point check `Polyline`; `checked:
  Fraction` drives the check's alpha so toggling animates.
- `SegmentedControl` — `labels` partition `bounds` into equal cells
  (the same `segment_rects` split `Meter` uses); `selected` lights
  one cell, `segment_at`/`cells` route the pointer.
- `Stepper` — `− value +` composite; `minus_bounds`/`plus_bounds`/
  `label_bounds` plus `minus_hit`/`plus_hit` define the sub-geometry.
- `Callout` — a rounded bubble plus a triangular stem aiming at
  `tip`; `stem_side` derives from the dominant axis delta, no layout
  dependency.
- `ScrollBar` — track plus sized thumb; `position`/`visible`
  fractions drive `thumb_bounds`, `offset_at` inverts it for drags.
- `IconButton` — glyph-only button: `ButtonShape::Circle` disc or
  `Rect` chrome, `IconInput::Named` (consumer resolver) or
  `Codepoint`.

Every labeled spec takes `label: &str` plus `font: Option<&FontVec>`;
the font size derives from the bounds (`height·0.4`, min 8 px) and
truncation keeps labels inside their chrome. Hit-test helpers live on
the specs — consumers never re-derive widget geometry.
