//! `WidgetPixelBufferExt` - offscreen widget capture for
//! screenshots, previews and test verification.
//!
//! Import the trait to call [`WidgetPixelBufferExt::capture`] on any
//! widget; [`WidgetPixelBufferExt::capture_at`] renders at a
//! caller-chosen extent (thumbnails, scaled previews). Rendering goes
//! through `gsk::CairoRenderer`, so no surface or display attachment
//! is needed - unrealized widgets render as well.

use gtk4::Widget;
use gtk4::WidgetPaintable;
use gtk4::prelude::Cast;
use gtk4::prelude::IsA;
use gtk4::prelude::WidgetExt;
use smearor_commons_geometry::Size;
#[cfg(feature = "screenshot")]
use smearor_commons_xdg::AppName;

use crate::PixelBuffer;
use crate::Rgba;
use crate::gtk::TextureError;

/// Offscreen capture for `gtk4::Widget`s - renders the widget tree
/// into a packed straight-alpha [`PixelBuffer<Rgba>`].
pub trait WidgetPixelBufferExt {
    /// Renders the widget at its allocated size - the canonical
    /// "screenshot this widget tree" call.
    fn capture(&self) -> Result<PixelBuffer<Rgba>, TextureError>;

    /// Renders the widget at `size` - the paintable is laid out at
    /// the given logical extent instead of the allocation (scaled
    /// previews, thumbnails).
    ///
    /// Fails when the widget produces no render node
    /// ([`TextureError::EmptyScene`]) or the software renderer cannot
    /// be realized ([`TextureError::Realize`]).
    fn capture_at(&self, size: Size<f64>) -> Result<PixelBuffer<Rgba>, TextureError>;

    /// Captures the widget and writes it as `<app>-<stamp>.png`
    /// under `~/Pictures/<app>` on a worker thread - the written
    /// path on success, `None` on failure.
    #[cfg(feature = "screenshot")]
    fn take_screenshot(&self, app_name: impl Into<AppName>) -> impl std::future::Future<Output = Option<std::path::PathBuf>>;
}

impl<W: IsA<Widget>> WidgetPixelBufferExt for W {
    fn capture(&self) -> Result<PixelBuffer<Rgba>, TextureError> {
        let widget = self.upcast_ref::<Widget>();
        self.capture_at(Size::new(f64::from(widget.width()), f64::from(widget.height())))
    }

    fn capture_at(&self, size: Size<f64>) -> Result<PixelBuffer<Rgba>, TextureError> {
        PixelBuffer::<Rgba>::from_paintable(&WidgetPaintable::new(Some(self.upcast_ref::<Widget>())), size)
    }

    #[cfg(feature = "screenshot")]
    fn take_screenshot(&self, app_name: impl Into<AppName>) -> impl std::future::Future<Output = Option<std::path::PathBuf>> {
        crate::screenshot::take(self.upcast_ref::<Widget>(), app_name)
    }
}
