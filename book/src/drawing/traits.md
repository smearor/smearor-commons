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
method for a fused pass.

## Utility capabilities

Three optional traits sit deliberately **outside** the `DrawOps`
umbrella — no widget default depends on them:

- `SnapshotOps` (feature `png`) — `snapshot_png`/`dump_png` reads the
  target's pixels back as a PNG, raster via the `png` crate, cairo via
  `write_to_png`.
- `ClipOps` — `push_clip`/`pop_clip` scissor stacks: an integer
  scissor on the raster views, `save`/`clip`/`restore` on cairo.
- `BlitOps` — `draw_buffer(&PixelBuffer, dest)` composites a rastered
  buffer back into the target (nearest-neighbor + blend on raster,
  `set_source_surface` + scale on cairo).

`DrawTextOps::text_extent` measures a run's `(advance, height)` so
consumers can size widget bounds before rendering.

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
