//! `TouchPhase` - where a contact event sits in its lifecycle.

/// The lifecycle phase one contact event belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TouchPhase {
    /// The contact landed - this event carries its first position.
    Begin,
    /// The contact moved - it stays claimed wherever it was.
    Update,
    /// The contact lifted or was cancelled - its claim ends.
    End,
}
