# Indicators

`DrawIndicatorOps` is the read-only display family — value visualizations
that carry no interaction state. It bundles the two migrated
`DrawProgressOps` methods (kept reachable through a deprecated alias)
with the new indicator specs; composed indicators ship a default
implementation over the primitive ops, so backends inherit a working
render and may override for a fused or prettier pass.

<figure class="diagram">
  <img src="img/progress.svg" alt="ProgressBar bottom-anchored strip and Gauge ring anatomy">
  <figcaption>bar = bottom strip; gauge = ring around a center</figcaption>
</figure>

```rust
use smearor_commons_drawing::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_geometry::{Fraction, Pixels, Vec2};

// full-width strip, anchored 2 px above the target's bottom edge
target.draw_progress_bar(ProgressBar::new(
    Fraction::new(0.68), Color::new_rgba(0.0, 0.63, 0.89, 1.0), Pixels::new(5.0),
))?;

// ring gauge: center, centerline radius, stroke, fraction
target.draw_gauge(Gauge::new(
    Vec2::<Pixels, f32>::new(50.0, 50.0), Pixels::new(30.0), Pixels::new(6.0),
    Fraction::new(0.68), Color::new_rgba(0.96, 0.72, 0.0, 1.0), Color::new_rgba(0.2, 0.25, 0.35, 1.0),
))?;
```

- `ProgressBar` — `value: Fraction` (clamped to `[0,1]` by the
  backends), `color`, `height`. The unfilled rest of the strip renders
  **at a third of the color**; the strip sits
  `PROGRESS_BAR_BOTTOM_MARGIN` (2 px) above the bottom edge.
- `Gauge` — `center`, `radius` (centerline — the ring occupies
  `radius ± line_width/2`), `line_width`, `value`, `color` for the
  filled arc, `track` for the unfilled ring.
- `SegmentGauge` — the discrete variant of `Gauge`: an `Annulus` +
  `Arc` partitioned into `count` segments; `value` lights
  `round(value·count)` of them over the `track` band.
- `Meter` — the linear counterpart: `bounds` split into `segments`
  cells along `orientation`, `value` lights the cell prefix.
- `Spinner` — an indeterminate arc sweeping `head` of a turn starting
  at `angle`; the consumer rotates `angle` per frame.
- `StatusDot` — a filled disc with an optional `halo` ring for
  activity pulses.
- `PageDots` — a centered dot row inside `bounds`, the `index` dot
  lit; `dot_center`/`dot_at` are the hit-test source.
- `Badge` — a counter disc (`FillCircle` plus centered label) for
  "3 unread"-style anchors.
- `Sparkline` — `samples` mapped into `bounds` as a `StrokePolyline`
  with optional baseline-closed `FillPolygon` fill; the value range
  auto-derives with a flat guard, `with_range` pins it.

All `value` fields are unclamped `Fraction`s — specs document the
clamp, backends enforce it, and degenerate inputs (`count == 0`,
zero-sized bounds) render as no-ops rather than panicking.
