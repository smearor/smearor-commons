//! [`ContactKind`] — the lifecycle of a contact across steps.

use serde::Deserialize;
use serde::Serialize;

/// Lifecycle of a contact over the steps.
///
/// `Persisted` and `Ended` require the contact cache (P3) — until
/// then [`crate::World::contacts`] reports every hit as `Began`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum ContactKind {
    /// The pair touched for the first time.
    Began,
    /// The pair keeps touching across steps.
    Persisted,
    /// The pair separated (or a member was removed).
    Ended,
}
