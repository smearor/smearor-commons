# Text

`DrawTextOps` covers the text vocabulary — labels, centered and
positioned text runs.

## Text

All three methods take the font as `Option<&FontVec>`; a `None` font
falls back on the raster backend to its **built-in bitmap renderer**.
Cairo deliberately has no bitmap fallback (fixed raster glyphs would
contradict the vector pipeline): `draw_label`/`draw_text_centered`
become no-ops with a `debug!` note, while `draw_text` still draws via
the toy text API with system `Sans` — free text is exactly where the
toy path has a consumer. Text rendering never hard-fails on a missing
font.

```rust
use smearor_commons_geometry::{Pixels, Vec2};

// bottom-anchored label — the tile convention
target.draw_label(Some(&font), "Launcher", true, None)?;

// horizontally centered on a baseline
target.draw_text_centered(Some(&font), "42", Pixels::new(80.0), Pixels::new(28.0), color)?;

// baseline at an exact position
target.draw_text(Some(&font), Vec2::<Pixels, f32>::new(8.0, 24.0), "smearor", Pixels::new(14.0), color)?;
```

`draw_label`'s `is_active` flag and `text_color_override` route
through the target's `default_text_color(is_active)` — one anchor for
the crate's color policy, overridable per call or per target.

## Measuring

`text_extent(font, text, font_size)` returns the run's `(advance,
height)` — the layout counterpart of the draw methods: consumers can
size widget bounds to a label *before* rendering instead of handing
the renderer a fixed box and hoping the text fits.

With a `FontVec` both backends measure the injected font — raster sums
`ab_glyph` scaled advances, cairo does the same via `as_scaled`.
With `None` cairo falls back to the toy API's `text_extents` on
system `Sans`; raster uses its bitmap-glyph metrics estimate. As with
the draw methods, cairo's `show_text` is an implementation detail —
it only ever runs inside `draw_text`, never as part of this crate's
vocabulary.

```rust
// size a button around its label before drawing
let extent = target.text_extent(Some(&font), label, Pixels::new(14.0))?;
let bounds = Rect::new(position, Vec2::<Pixels>::new(extent.x + 24.0, extent.y + 16.0));
```
