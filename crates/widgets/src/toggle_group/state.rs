use crate::Change;
use gtk4::ToggleButton;
use std::cell::Cell;

/// The shared group state.
pub(super) struct GroupState {
    /// The buttons in order.
    pub buttons: Vec<ToggleButton>,
    /// The selected index.
    pub selected: Cell<usize>,
    /// Guard against re-entrant toggled signals.
    pub syncing: Cell<bool>,
    /// The change callback.
    pub callback: Change<usize>,
}
