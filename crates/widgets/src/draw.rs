//! Shared draw helpers - font selection, text emission and the
//! rounded-clip idiom.

use cairo::Context;
use cairo::FontSlant;
use cairo::FontWeight;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::ClipOps;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polyline;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;

/// The widgets' display font.
pub(crate) const FONT: &str = "Metropolis";

/// The bottom label strip's height.
pub(crate) const LABEL_HEIGHT: Pixels = Pixels::new(16.0);

/// A two-point [`Polyline`] - a straight stroke segment for the
/// `StrokePolyline` spec.
pub(crate) fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> Polyline<Pixels> {
    Segment::new(Vec2::<Pixels>::new(x0, y0), Vec2::<Pixels>::new(x1, y1)).into()
}

/// Selects [`FONT`] at `size` with `weight`.
pub(crate) fn font(ctx: &Context, size: f64, weight: FontWeight) {
    ctx.select_font_face(FONT, FontSlant::Normal, weight);
    ctx.set_font_size(size);
}

/// Shows `text` centered on `center` - optical center via extents.
pub(crate) fn text_centered(ctx: &Context, text: &str, center: Vec2<Pixels>) {
    if let Ok(extents) = ctx.text_extents(text) {
        ctx.move_to(center.x - extents.width() / 2.0 - extents.x_bearing(), center.y + extents.height() / 2.0);
        let _ = ctx.show_text(text);
    }
}

/// Shows `text` horizontally centered on `cx`, baseline at `y`.
pub(crate) fn text_centered_x(ctx: &Context, text: &str, cx: f64, y: f64) {
    if let Ok(extents) = ctx.text_extents(text) {
        ctx.move_to(cx - extents.width() / 2.0, y);
        let _ = ctx.show_text(text);
    }
}

/// Shows `text` left-aligned at `x`, vertically centered on `cy`.
pub(crate) fn text_left(ctx: &Context, text: &str, x: f64, cy: f64) {
    if let Ok(extents) = ctx.text_extents(text) {
        ctx.move_to(x, cy + extents.height() / 2.0);
        let _ = ctx.show_text(text);
    }
}

/// Runs `draw` clipped to the rounded rect - pairing
/// `push_rounded_clip`/`pop_clip` ([`ClipOps`] covers only sharp
/// rects).
pub(crate) fn with_rounded_clip(target: &mut CairoTarget, rect: Rect<Pixels>, radius: Pixels, draw: impl FnOnce(&mut CairoTarget)) {
    let _ = target.push_rounded_clip(rect, radius);
    draw(target);
    let _ = target.pop_clip();
}
