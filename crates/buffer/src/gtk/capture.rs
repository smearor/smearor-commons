//! Paintable → `PixelBuffer` capture — the offscreen render path for
//! board screenshots, launcher previews and test verification.
//!
//! [`PixelBuffer::from_paintable`] snapshots a
//! [`gdk::Paintable`](gtk4::gdk::Paintable) at a caller-chosen extent;
//! [`PixelBuffer::from_widget`] is the convenience form that wraps a
//! widget in a `WidgetPaintable` at its allocated size. Rendering
//! goes through `gsk::CairoRenderer`, so no surface or display
//! attachment is needed — unrealized widgets render as well.

use gtk4::WidgetPaintable;
use gtk4::Widget;
use gtk4::Snapshot;
use gtk4::gdk::Paintable;
use gtk4::graphene::Rect;
use gtk4::gsk::CairoRenderer;
use gtk4::gsk::prelude::GskRendererExt;
use gtk4::prelude::PaintableExt;
use gtk4::prelude::SnapshotExt;
use gtk4::prelude::WidgetExt;
use smearor_commons_geometry::Size;

use crate::PixelBuffer;
use crate::Rgba;
use crate::gtk::TextureError;

impl PixelBuffer<Rgba> {
    /// Renders `paintable` at `size` into a packed straight-alpha
    /// [`PixelBuffer<Rgba>`].
    ///
    /// `size` is the logical extent the paintable is laid out at —
    /// the caller picks it (e.g. a widget's allocated size for the
    /// on-screen look, a smaller extent for a preview).
    ///
    /// Fails when the paintable produces no render node
    /// ([`TextureError::EmptyScene`]) or the software renderer cannot
    /// be realized ([`TextureError::Realize`]).
    pub fn from_paintable(paintable: &impl AsRef<Paintable>, size: Size<f64>) -> Result<Self, TextureError> {
        let snapshot = Snapshot::new();
        paintable.as_ref().snapshot(&snapshot, size.x, size.y);
        let node = snapshot.to_node().ok_or(TextureError::EmptyScene)?;
        let renderer = CairoRenderer::new();
        renderer.realize(None).map_err(TextureError::Realize)?;
        let texture = renderer.render_texture(&node, Some(&Rect::new(0.0, 0.0, size.x as f32, size.y as f32)));
        renderer.unrealize();
        Ok(Self::from_texture(&texture))
    }

    /// Renders `widget` at its allocated size — wraps it in a
    /// [`WidgetPaintable`] and forwards to [`Self::from_paintable`].
    /// The canonical "screenshot this widget tree" entry point.
    pub fn from_widget(widget: &impl AsRef<Widget>) -> Result<Self, TextureError> {
        let widget = widget.as_ref();
        let paintable = WidgetPaintable::new(Some(widget));
        Self::from_paintable(&paintable, Size::new(f64::from(widget.width()), f64::from(widget.height())))
    }
}
