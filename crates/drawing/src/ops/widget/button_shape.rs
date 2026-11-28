//! The [`ButtonShape`] enum — icon-button chrome geometry.

/// The chrome shape an [`IconButton`](crate::IconButton) draws —
/// a disc for floating-action buttons, a rect for toolbar slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonShape {
    /// Circular chrome — the disc inscribed into `bounds`.
    Circle,
    /// Rectangular chrome — the full `bounds` (rounded via the
    /// button's `corner_radius`).
    Rect,
}
