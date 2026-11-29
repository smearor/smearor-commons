//! Contact types — the narrowphase reports and their lifecycle.

mod cache;
mod contact;
mod contact_kind;
mod penetration_depth;

pub(crate) use cache::ContactCache;
pub use contact::Contact;
pub use contact_kind::ContactKind;
pub use penetration_depth::PenetrationDepth;
