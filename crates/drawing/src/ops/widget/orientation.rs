//! The [`Orientation`] axis enum shared by track-like widget specs.

/// The reading direction of a track-like widget — slider and
/// scrollbar tracks, meter and segmented strips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Orientation {
    /// Runs along the x axis, minimum on the left.
    #[default]
    Horizontal,
    /// Runs along the y axis, minimum on top.
    Vertical,
}
