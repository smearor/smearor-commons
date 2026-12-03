//! `ContactKind` - what happened to a surface contact.

/// The phase of a pointer/tangible contact on the effect surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactKind {
    /// A contact appeared (touch down, tangible placed).
    Down,
    /// An existing contact moved.
    Move,
    /// A contact ended (touch up, tangible lifted).
    Up,
}
