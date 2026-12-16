//! Touch-input bookkeeping for Smearor's multitouch surfaces.
//!
//! GTK reports every finger as an [`EventSequence`]-tagged event
//! and the mouse as button/motion events *without* a usable
//! sequence. The [`Contact`] identity unifies both into one claim
//! key, [`TouchEvent`] classifies raw GDK events into
//! `begin`/`update`/`end` phases and [`TouchClaims`] tracks which
//! live contact holds which claim (a grabbed piece, a mallet slot,
//! a drawn route). What a contact may claim stays in the consumer.
//!
//! Pure `std` core; the GDK-facing types live behind `gtk4`
//! (`dep:gtk4`, plus `smearor-commons-geometry` for positions).
//!
//! Distinct from `smearor_commons_fx::gl::ContactEvent`, which is a
//! normalized, sequence-free feed for GL effects.

#[cfg(feature = "gtk4")]
mod contact;
#[cfg(feature = "gtk4")]
mod touch_claims;
#[cfg(feature = "gtk4")]
mod touch_event;
mod touch_phase;

#[cfg(feature = "gtk4")]
pub use contact::Contact;
#[cfg(feature = "gtk4")]
pub use touch_claims::TouchClaims;
#[cfg(feature = "gtk4")]
pub use touch_event::TouchEvent;
pub use touch_phase::TouchPhase;
