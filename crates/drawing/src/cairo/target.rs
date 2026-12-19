//! The cairo render target: an owned [`cairo::Context`] handle plus a
//! declared pixel extent.

use crate::ops::DrawBackend;
use cairo::Context;
use cairo::LineCap;
use cairo::LineJoin;
use cairo::Surface;
use smearor_commons_color::Color;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

/// A cairo render target: owns a [`cairo::Context`] handle plus the
/// pixel extent it draws to.
///
/// Cloning a `Context` is a refcount bump — `CairoTarget` is a value
/// type, deliberately not a borrow wrapper. GTK callbacks hand out
/// `&Context`; [`new`](Self::new) clones that handle, so a target can be
/// constructed inside `snapshot`/`set_draw_func` callbacks without
/// ceremony, and [`RenderContext`](crate::RenderContext) can own it like
/// `BufferViewMut`.
///
/// The extent is *declared*, not read back: not every surface type
/// reports one (recording surfaces are unbounded), and `DrawTarget`
/// needs a reliable `size()`.
///
/// Use [`context`](Self::context) for backend-specific operations that
/// are not part of the shared vocabulary — `save`/`restore`,
/// transforms, patterns, surface sources.
pub struct CairoTarget {
    pub(crate) ctx: Context,
    size: Size<u32>,
}

impl CairoTarget {
    /// Wraps `ctx`, declaring `size` as the drawable pixel extent.
    /// Clones the handle (refcount bump only).
    pub fn new(ctx: &Context, size: impl Into<Size<u32>>) -> Self {
        Self {
            ctx: ctx.clone(),
            size: size.into(),
        }
    }

    /// The wrapped context, for backend-specific operations outside the
    /// shared vocabulary (transforms, `save`/`restore`, patterns).
    pub fn context(&self) -> &Context {
        &self.ctx
    }

    /// The declared drawable pixel extent.
    pub fn size(&self) -> Size<u32> {
        self.size
    }

    /// The deferred cairo status of the wrapped context.
    ///
    /// cairo reports errors lazily: once a surface or context fails,
    /// every subsequent operation is a no-op and `status()` keeps
    /// reporting the sticky error. Draw methods already propagate
    /// `Self::Error`; this is the optional end-of-pass check.
    pub fn status(&self) -> Result<(), cairo::Error> {
        self.ctx.status()
    }

    /// `arc`'s sweep around `center` appended to the current path -
    /// forwards to cairo `arc` with the typed directions unwrapped:
    /// `start` to the un-normalized `start + width` end, so a full-turn
    /// arc (`Arc::FULL`) keeps its sweep. `radius` accepts the scalar
    /// convention `Circle::radius` carries or a typed `Pixels`.
    pub fn arc(&self, center: impl Into<Vec2<Pixels>>, radius: impl Into<Pixels<f64>>, arc: Arc) {
        let center = center.into();
        self.ctx
            .arc(center.x, center.y, radius.into().as_raw(), arc.start.as_f64(), (arc.start + arc.width).as_f64());
    }

    /// `arc`'s span swept back - cairo `arc_negative` from the
    /// un-normalized `start + width` end to `start`, the return path
    /// an annulus sector's inner rim needs.
    pub fn arc_negative(&self, center: impl Into<Vec2<Pixels>>, radius: impl Into<Pixels<f64>>, arc: Arc) {
        let center = center.into();
        self.ctx
            .arc_negative(center.x, center.y, radius.into().as_f64(), (arc.start + arc.width).as_f64(), arc.start.as_f64());
    }

    /// The stroke width for subsequent strokes - accepts a spec's
    /// `Pixels<f64>`/`Pixels<f32>` (widened) or a bare `f64` scalar.
    pub fn set_line_width(&self, line_width: impl Into<Pixels<f64>>) {
        self.ctx.set_line_width(line_width.into().as_raw());
    }

    /// `color` as the opaque cairo source - forwards to
    /// `set_source_rgb`, the color's own alpha channel ignored.
    /// Accepts `Color<u8>`/`Color<f32>` via widening.
    pub fn set_source_rgb(&self, color: impl Into<Color<f64>>) {
        let color = color.into();
        self.ctx.set_source_rgb(color.r, color.g, color.b);
    }

    /// The stroke end style - the `set_line_cap` erasure, taking the
    /// ops-level `Cap` (or any `Into<LineCap>`).
    pub fn set_line_cap(&self, cap: impl Into<LineCap>) {
        self.ctx.set_line_cap(cap.into());
    }

    /// The stroke join style - the `set_line_join` erasure.
    pub fn set_line_join(&self, join: LineJoin) {
        self.ctx.set_line_join(join);
    }

    /// Scale the coordinate system per axis - the `scale` erasure.
    /// The factors are dimensionless ratios (`Vec2<()>`), e.g.
    /// `dest / source` extents - not pixel lengths.
    pub fn scale(&self, factor: Vec2<()>) {
        self.ctx.scale(factor.x, factor.y);
    }

    /// Translate the coordinate system by `offset` - the `translate`
    /// erasure, taking the offset in surface pixels.
    pub fn translate(&self, offset: impl Into<Vec2<Pixels>>) {
        let offset = offset.into();
        self.ctx.translate(offset.x, offset.y);
    }

    /// Move the pen to `point` - the `move_to` erasure, taking the
    /// position in surface pixels.
    pub fn move_to(&self, point: impl Into<Vec2<Pixels>>) {
        let point = point.into();
        self.ctx.move_to(point.x, point.y);
    }

    /// Line the path to `point` - the `line_to` erasure.
    pub fn line_to(&self, point: impl Into<Vec2<Pixels>>) {
        let point = point.into();
        self.ctx.line_to(point.x, point.y);
    }

    /// Cubic Bezier curve to `point` via control points `c1`, `c2` -
    /// the `curve_to` erasure.
    pub fn curve_to(&self, c1: impl Into<Vec2<Pixels>>, c2: impl Into<Vec2<Pixels>>, point: impl Into<Vec2<Pixels>>) {
        let (c1, c2, point) = (c1.into(), c2.into(), point.into());
        self.ctx.curve_to(c1.x, c1.y, c2.x, c2.y, point.x, point.y);
    }

    /// `rect` appended to the current path - forwards to cairo
    /// `rectangle` with the typed bounds unwrapped.
    pub fn rectangle(&self, rect: Rect<Pixels>) {
        self.ctx.rectangle(rect.min.x, rect.min.y, rect.width(), rect.height());
    }

    /// `surface` as the paint source anchored at `origin` - the
    /// `set_source_surface` erasure.
    pub fn set_source_surface(&self, surface: &Surface, origin: impl Into<Vec2<Pixels>>) -> Result<(), cairo::Error> {
        let origin = origin.into();
        self.ctx.set_source_surface(surface, origin.x, origin.y)
    }

    /// `color` as the cairo source including its own alpha channel -
    /// forwards to `set_source_rgba`. For an alpha override compose
    /// upstream: `set_source_rgba(color.with_alpha(alpha))`.
    pub fn set_source_rgba(&self, color: impl Into<Color<f64>>) {
        let color = color.into();
        self.ctx.set_source_rgba(color.r, color.g, color.b, color.a);
    }
}

impl DrawBackend for CairoTarget {
    /// cairo errors — deferred/sticky by cairo's own error model.
    type Error = cairo::Error;
}
