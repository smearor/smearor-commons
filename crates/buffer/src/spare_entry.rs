//! `SpareEntry` - one parked owner inside a [`SparePool`].
//!
//! The extent is the pool's match key: [`SparePool::take`] hands the
//! owner back only on an exact `size` hit.
//!
//! [`SparePool`]: crate::SparePool
//! [`SparePool::take`]: crate::SparePool::take

use smearor_commons_geometry::Size;

/// A spent pixel-buffer owner parked for reuse, with its extent.
#[derive(Debug)]
pub struct SpareEntry<T> {
    /// The parked owner.
    pub data: T,
    /// The pixel extent the owner was parked at.
    pub size: Size<i32>,
}

impl<T> SpareEntry<T> {
    /// Creates an entry for `data` at `size`.
    pub fn new(data: T, size: Size<i32>) -> Self {
        Self { data, size }
    }
}
