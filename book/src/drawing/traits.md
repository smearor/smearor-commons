# Traits

The crate's public surface is a **capability vocabulary** — four
traits, each covering one kind of rendering. Backends implement them
incrementally; consumers bound on exactly what they need.

<figure class="diagram">
  <img src="img/architecture.svg" alt="Internal layering: ops vocabulary traits, tech adapters, buffer raster and cairo backends, RenderContext facade">
  <figcaption>one vocabulary, two backends — specs in, Result out</figcaption>
</figure>

## `DrawBackend` — one error type per target

The base trait carries a single associated `Error`. That makes error
handling a **property of the target**, not a tax on every call site:

- the software raster (`BufferViewMut<Rgba>`, `PixelBuffer`) uses
  `core::convert::Infallible` — slice writes cannot fail
- `CairoTarget` uses `cairo::Error`, preserving cairo's *deferred*
  error semantics: a failed surface reports the same sticky error on
  every subsequent call

## The capability traits

| Trait | Methods | Paints |
|---|---|---|
| `DrawPrimitiveOps` | `fill_background`, `fill_rect`, `stroke_rect`, `fill_circle`, `fill_polygon`, `stroke_polyline`, `fill_sector` | surfaces & shapes |
| `DrawIconOps` | `draw_icon`, `draw_icon_placeholder`, `draw_codepoint`, `draw_icon_grid` | font glyphs as icons |
| `DrawTextOps` | `draw_label`, `draw_text_centered`, `draw_text` | text runs |
| `DrawIndicatorOps` | `draw_progress_bar`, `draw_gauge`, `draw_segment_gauge`, `draw_meter`, `draw_spinner`, `draw_status_dot` | indicators |
| `DrawControlOps` | `draw_panel`, `draw_button`, `draw_toggle`, `draw_slider`, `draw_dial`, `draw_sector_button` | interactive widgets |

`DrawIndicatorOps` absorbed `DrawProgressOps` — the old name stays
reachable as a deprecated alias. Indicator and control methods that
compose over the primitives ship default implementations, so a
backend implementing `DrawPrimitiveOps` (and `DrawTextOps`/`DrawIconOps`
for labeled controls) inherits a working render and may override any
method for a fused pass. `SnapshotOps` (feature `png`) is the optional
read-side counterpart — PNG snapshots of any backend, deliberately
outside the `DrawOps` umbrella.

`DrawOps` is the umbrella supertrait (blanket-implemented) — bound on
it when a consumer wants the whole vocabulary. `DrawTarget` adds
`size()` plus `default_text_color(is_active)` — the single anchor for
the crate's color policy, and `status()` for sticky-error backends.

## `&mut T` composes

Every capability trait is also implemented for `&mut T` — so
`&mut PixelBuffer` can itself serve as a `DrawTarget` without ceremony.

## `prelude`

Method calls need the declaring trait in scope.
`use smearor_commons_drawing::prelude::*;` brings in all traits plus
the spec structs at once — the intended consumer import.
