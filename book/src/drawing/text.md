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
