//! Paintable → `PixelBuffer` capture — the offscreen render path for
//! board screenshots, launcher previews and test verification.
//!
//! [`PixelBuffer::from_paintable`] snapshots a
//! [`gdk::Paintable`](gtk4::gdk::Paintable) at a caller-chosen extent.
//! The widget-facing half is [`WidgetPixelBufferExt`](super::WidgetPixelBufferExt);
//! rendering goes through `gsk::CairoRenderer`, so no surface or
//! display attachment is needed — unrealized widgets render as well.

use crate::PixelBuffer;
use crate::Rgba;
use crate::gtk::TextureError;
use gdk::Paintable;
use graphene::Rect;
use gsk::CairoRenderer;
use gtk4::Snapshot;
use gtk4::gdk;
use gtk4::graphene;
use gtk4::gsk;
use gtk4::gsk::prelude::GskRendererExt;
use gtk4::prelude::PaintableExt;
use gtk4::prelude::SnapshotExt;
use smearor_commons_geometry::Size;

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
}
