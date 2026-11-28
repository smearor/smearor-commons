//! The `draw_func` raster path — a reusable frame cache (buffer plus
//! uploaded surface) gated by the `FrameLimiter`.

use std::time::Duration;

use cairo::Context;
use cairo::ImageSurface;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_drawing::image_surface_from_buffer;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use smearor_commons_timing::FrameLimiter;

use crate::model::CANVAS;
use crate::model::Demo;
use crate::scene::SceneInput;
use crate::scene::scene;

/// A rasterized frame kept for re-blit — reused buffer, its uploaded
/// surface and the zoom it was rendered for.
pub struct RasterFrame {
    /// The device-resolution pixels, reused while its size stays valid.
    pub buffer: PixelBuffer<Rgba>,
    /// The buffer's last upload — `None` until the first render.
    pub surface: Option<ImageSurface>,
    /// The zoom this frame was rendered at; a change forces a re-render.
    pub zoom: ScaleFactor,
    /// The inputs that produced `buffer` — diffed against the next
    /// frame for dirty-region clipping; `None` until first render.
    pub prev: Option<SceneInput>,
}

impl RasterFrame {
    /// An empty frame for the device-resolution `device`.
    pub fn new(device: Size<u32>) -> Self {
        Self {
            buffer: PixelBuffer::new(device),
            surface: None,
            zoom: ScaleFactor::ONE,
            prev: None,
        }
    }
}

/// The per-draw raster inputs bundled for `draw_raster`.
pub struct RasterDraw<'a> {
    /// The frame cache — taken, re-rendered and re-stored on a due frame.
    pub cache: &'a mut Option<RasterFrame>,
    /// The dashboard state to render.
    pub demo: &'a Demo,
    /// The rate cap gating re-renders; bypassed frames re-blit `cache`.
    pub limiter: &'a FrameLimiter,
    /// Elapsed demo time — animation progress.
    pub secs: Duration,
    /// The scene scale — the buffer renders `CANVAS × zoom`.
    pub zoom: ScaleFactor,
    /// Letterbox offset of the canvas inside the widget, in widget pixels.
    pub offset: Vec2<Pixels>,
}

impl RasterDraw<'_> {
    /// The `draw_func` raster path: renders at device resolution, but
    /// only when a new frame is due under the limiter or the zoom
    /// changed — otherwise re-blits the cached surface. The
    /// `PixelBuffer` itself is reused while its size stays valid, so a
    /// limit cycle costs no allocation.
    pub fn draw(&mut self, ctx: &Context) {
        let device = Size::new((f64::from(CANVAS.x) * self.zoom.as_f64()) as u32, (f64::from(CANVAS.y) * self.zoom.as_f64()) as u32);
        if self.cache.as_ref().is_none_or(|f| f.zoom != self.zoom) {
            self.limiter.invalidate();
        }
        if self.limiter.acquire() {
            let mut frame = match self.cache.take() {
                Some(f) if f.buffer.size() == device => f,
                _ => RasterFrame::new(device),
            };
            frame.zoom = self.zoom;
            let rendered = scene(&mut frame.buffer, self.demo, self.secs, self.zoom, frame.prev.as_ref()).unwrap_or(true);
            frame.prev = Some(SceneInput {
                demo: *self.demo,
                secs: self.secs,
                z: self.zoom,
            });
            if rendered {
                frame.surface = image_surface_from_buffer(&frame.buffer).ok();
            }
            *self.cache = Some(frame);
        }
        if let Some(surface) = self.cache.as_ref().and_then(|f| f.surface.as_ref())
            && ctx.set_source_surface(surface, self.offset.x, self.offset.y).is_ok()
        {
            let _ = ctx.paint();
        }
    }
}
