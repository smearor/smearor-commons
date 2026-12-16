//! `TouchEvent` - one classified input event.

use crate::contact::Contact;
use crate::touch_phase::TouchPhase;
use gtk4::gdk::Event;
use gtk4::gdk::EventType;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// A GDK event classified into a contact, a lifecycle phase and a
/// widget-space position.
///
/// `TouchBegin`/`TouchUpdate`/`TouchEnd`/`TouchCancel` become the
/// [`Contact::Seq`] phases; `ButtonPress`, `MotionNotify` and
/// `ButtonRelease` become the [`Contact::Mouse`] phases. Any other
/// event type is not a touch event.
#[derive(Debug, Clone)]
pub struct TouchEvent {
    /// Which contact produced the event.
    pub contact: Contact,
    /// Where in the contact's lifecycle it sits.
    pub phase: TouchPhase,
    /// The widget-space position the event carries, if any.
    pub position: Option<Vec2<Pixels>>,
}

impl TouchEvent {
    /// Classifies a raw GDK [`Event`] - `None` for event types
    /// that are not finger or pointer input.
    pub fn from_gdk(event: &Event) -> Option<Self> {
        let position = || event.position().map(|(x, y)| Vec2::<Pixels>::new(x, y));
        let (contact, phase) = match event.event_type() {
            EventType::TouchBegin => (Contact::Seq(event.event_sequence()), TouchPhase::Begin),
            EventType::TouchUpdate => (Contact::Seq(event.event_sequence()), TouchPhase::Update),
            EventType::TouchEnd | EventType::TouchCancel => (Contact::Seq(event.event_sequence()), TouchPhase::End),
            EventType::ButtonPress => (Contact::Mouse, TouchPhase::Begin),
            EventType::MotionNotify => (Contact::Mouse, TouchPhase::Update),
            EventType::ButtonRelease => (Contact::Mouse, TouchPhase::End),
            _ => return None,
        };
        Some(Self {
            contact,
            phase,
            position: position(),
        })
    }
}
