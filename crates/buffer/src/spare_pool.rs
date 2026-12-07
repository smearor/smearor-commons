//! `SparePool` - a reuse pool for spent pixel-buffer owners.
//!
//! Raster pipelines hand finished buffers to a `Bytes`/texture
//! consumer and get them back on drop: the pool parks them by extent
//! so the next frame of the same size reuses the allocation instead
//! of freeing and reallocating. Generic over the owner type `T`
//! (`cairo::ImageSurfaceDataOwned`, `PixelBuffer`, SHM handles).

use crate::spare_entry::SpareEntry;
use smearor_commons_geometry::Size;
use std::sync::Arc;
use std::sync::Mutex;

/// A reuse pool for spent pixel-buffer owners, keyed by extent.
///
/// Cheap to clone - the raster worker and the drop-side consumer
/// share one `Arc` interior. Every operation silently no-ops on a
/// poisoned lock: a pool miss is always a valid answer.
pub struct SparePool<T> {
    /// The parked owners with their extents.
    entries: Arc<Mutex<Vec<SpareEntry<T>>>>,
}

impl<T> SparePool<T> {
    /// Creates an empty pool.
    pub fn new() -> Self {
        Self {
            entries: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// A parked owner of exactly `size`, if the pool holds one -
    /// otherwise `None` and the caller allocates.
    pub fn take(&self, size: Size<i32>) -> Option<T> {
        let mut guard = self.entries.lock().ok()?;
        let position = guard.iter().position(|entry| entry.size == size)?;
        Some(guard.swap_remove(position).data)
    }

    /// Parks `entry` for reuse at its extent.
    pub fn push(&self, entry: SpareEntry<T>) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.push(entry);
        }
    }

    /// Drops all parked owners.
    pub fn clear(&self) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.clear();
        }
    }

    /// The number of parked owners.
    pub fn len(&self) -> usize {
        self.entries.lock().map(|guard| guard.len()).unwrap_or(0)
    }

    /// Whether the pool holds no parked owners.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> Clone for SparePool<T> {
    fn clone(&self) -> Self {
        Self { entries: self.entries.clone() }
    }
}

impl<T> Default for SparePool<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_returns_a_matching_extent() {
        let pool = SparePool::new();
        pool.push(SpareEntry::new(vec![1u8, 2, 3, 4], Size::new(2, 2)));
        assert_eq!(pool.take(Size::new(2, 2)), Some(vec![1, 2, 3, 4]));
        assert!(pool.is_empty());
    }

    #[test]
    fn take_misses_other_extents() {
        let pool: SparePool<Vec<u8>> = SparePool::new();
        pool.push(SpareEntry::new(vec![1, 2, 3, 4], Size::new(2, 2)));
        assert!(pool.take(Size::new(2, 3)).is_none());
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn clones_share_the_pool() {
        let pool = SparePool::new();
        let clone = pool.clone();
        clone.push(SpareEntry::new(42u8, Size::new(1, 1)));
        assert_eq!(pool.take(Size::new(1, 1)), Some(42));
    }

    #[test]
    fn clear_drops_all_entries() {
        let pool = SparePool::new();
        pool.push(SpareEntry::new(1u8, Size::new(1, 1)));
        pool.push(SpareEntry::new(2u8, Size::new(2, 2)));
        pool.clear();
        assert!(pool.is_empty());
    }
}
