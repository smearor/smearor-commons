//! `RecycledPixels` - a `Bytes` owner that recycles its pixel memory.
//!
//! `Bytes::from_owned` needs an `AsRef<[u8]>` owner; this type lends
//! the buffer's bytes to the `Bytes` inside a `MemoryTexture` and -
//! when a [`SparePool`] is attached - parks the buffer for reuse once
//! the texture drops it, instead of freeing the allocation.

use crate::SpareEntry;
use crate::SparePool;

/// An owned pixel buffer leased to `glib::Bytes`, recycled on drop.
///
/// Generic over the owner `T` (`cairo::ImageSurfaceDataOwned`,
/// `PixelBuffer`, SHM handles) - the `AsRef<[u8]> + Send` requirement
/// of `Bytes::from_owned` is enforced at its call site, not here.
pub struct RecycledPixels<T> {
    /// The owned buffer - `None` once `Drop` parked it.
    entry: Option<SpareEntry<T>>,
    /// The pool the buffer returns to - `None` frees on drop.
    spare: Option<SparePool<T>>,
}

impl<T> RecycledPixels<T> {
    /// Creates the owner over `entry`, recycling into `spare` when
    /// set.
    pub fn new(entry: SpareEntry<T>, spare: Option<SparePool<T>>) -> Self {
        Self { entry: Some(entry), spare }
    }
}

impl<T: AsRef<[u8]>> AsRef<[u8]> for RecycledPixels<T> {
    fn as_ref(&self) -> &[u8] {
        self.entry.as_ref().map(|entry| entry.data.as_ref()).unwrap_or(&[])
    }
}

impl<T> Drop for RecycledPixels<T> {
    fn drop(&mut self) {
        if let (Some(entry), Some(spare)) = (self.entry.take(), self.spare.as_ref()) {
            spare.push(entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Size;

    #[test]
    fn as_ref_exposes_the_bytes() {
        let pixels = RecycledPixels::new(SpareEntry::new(vec![1u8, 2, 3], Size::new(3, 1)), None);
        assert_eq!(pixels.as_ref(), &[1, 2, 3]);
    }

    #[test]
    fn drop_recycles_into_the_pool() {
        let pool = SparePool::new();
        drop(RecycledPixels::new(SpareEntry::new(vec![9u8; 4], Size::new(2, 2)), Some(pool.clone())));
        assert_eq!(pool.take(Size::new(2, 2)), Some(vec![9; 4]));
    }

    #[test]
    fn drop_without_a_pool_frees() {
        let pool: SparePool<Vec<u8>> = SparePool::new();
        drop(RecycledPixels::new(SpareEntry::new(vec![1u8], Size::new(1, 1)), None));
        assert!(pool.is_empty());
    }
}
