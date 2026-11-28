//! The capability trait implementations for the commons buffer types.
//!
//! One directory module per capability: each holds the `BufferViewMut`
//! impl, the `PixelBuffer` delegation impl and the tests for that
//! capability. `raster` holds the internal software-raster machinery
//! that the capability impls share.

mod blit_ops;
mod clip_ops;
mod icon_ops;
mod indicator_ops;
mod primitive_ops;
mod raster;
#[cfg(feature = "png")]
mod snapshot_ops;
mod text_ops;
mod widget_ops;

use crate::ops::DrawBackend;
use crate::ops::DrawTarget;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_geometry::Size;

impl DrawBackend for BufferViewMut<'_, Rgba> {
    /// Slice writes cannot fail — the raster backend is infallible.
    type Error = std::convert::Infallible;
}

impl DrawTarget for BufferViewMut<'_, Rgba> {
    fn size(&self) -> Size<u32> {
        BufferViewMut::size(self)
    }
}

impl DrawBackend for PixelBuffer<Rgba> {
    /// Delegates to the packed view — infallible.
    type Error = std::convert::Infallible;
}

impl DrawTarget for PixelBuffer<Rgba> {
    fn size(&self) -> Size<u32> {
        PixelBuffer::size(self)
    }
}
