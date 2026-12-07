//! Zero-copy `MemoryTexture` construction over owned pixel buffers.
//!
//! [`memory_texture_from_owned`] hands the pixel ownership to the
//! `Bytes` inside the texture - no copy. With a [`SparePool`]
//! attached, the owner parks in the pool once the texture drops it
//! (paintable swap, GC) instead of freeing; the producer reuses the
//! allocation for its next frame.

use crate::RecycledPixels;
use crate::SpareEntry;
use crate::SparePool;
use crate::Stride;
use gtk4::gdk::MemoryFormat;
use gtk4::gdk::MemoryTexture;
use gtk4::glib;

/// Uploads owned pixel memory as a [`MemoryTexture`] without copying.
///
/// `entry` bundles any `AsRef<[u8]> + Send` owner - cairo's
/// `ImageSurfaceDataOwned`, a [`PixelBuffer`](crate::PixelBuffer), an
/// SHM handle - with its extent. With `spare` set the owner parks in
/// the pool on drop; with `None` the pixels die with the texture.
pub fn memory_texture_from_owned<T>(entry: SpareEntry<T>, stride: Stride, format: MemoryFormat, spare: Option<SparePool<T>>) -> MemoryTexture
where
    T: AsRef<[u8]> + Send + 'static,
{
    let size = entry.size;
    let bytes = glib::Bytes::from_owned(RecycledPixels::new(entry, spare));
    MemoryTexture::new(size.x, size.y, format, &bytes, stride.as_usize())
}
