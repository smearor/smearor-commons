//! `Contact` - one live input contact's identity.

use gtk4::gdk::EventSequence;

/// A contact's identity - a touch sequence or the button-driven
/// mouse.
///
/// Touch events carry an [`EventSequence`]; button and motion
/// events do not, so the mouse is tracked as a single extra
/// identity. Using one key type lets claim maps hold fingers and
/// the mouse uniformly.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Contact {
    /// A real touch sequence.
    Seq(EventSequence),
    /// The mouse - button events carry no claimable sequence.
    Mouse,
}

impl From<Option<EventSequence>> for Contact {
    /// Maps a GDK event's sequence onto a contact: touch events
    /// carry one, everything else (buttons, motion, keys) reports
    /// `None` and becomes the mouse.
    fn from(sequence: Option<EventSequence>) -> Self {
        sequence.map_or(Self::Mouse, Self::Seq)
    }
}
