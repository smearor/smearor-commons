//! An exclusive toggle-button group: a linked row of buttons where
//! exactly one is active - the touch-first replacement for combo
//! boxes and radio menus.

mod state;

use crate::toggle_group::state::GroupState;
use gtk4::Box as GtkBox;
use gtk4::Orientation;
use gtk4::ToggleButton;
use gtk4::prelude::*;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// An exclusive segmented toggle group - one button is always
/// active. Styling is the app's job via CSS (`linked` +
/// `toggle-group` classes).
#[derive(Clone)]
pub struct ToggleGroup {
    /// The widget to pack into layouts.
    pub widget: GtkBox,
    /// The shared state.
    state: Rc<GroupState>,
}

impl ToggleGroup {
    /// Creates a horizontal group from labels.
    pub fn new(labels: &[&str]) -> Self {
        Self::with_orientation(labels, Orientation::Horizontal)
    }

    /// Creates a group with a given orientation.
    pub fn with_orientation(labels: &[&str], orientation: Orientation) -> Self {
        let widget = GtkBox::new(orientation, 0);
        widget.add_css_class("linked");
        widget.add_css_class("toggle-group");
        let buttons: Vec<ToggleButton> = labels.iter().map(|label| ToggleButton::with_label(label)).collect();
        for button in &buttons {
            widget.append(button);
        }
        let group = Self {
            widget,
            state: Rc::new(GroupState {
                buttons,
                selected: Cell::new(0),
                syncing: Cell::new(false),
                callback: RefCell::new(None),
            }),
        };
        group.connect_buttons();
        group.sync_buttons();
        group
    }

    /// The selected index.
    pub fn selected(&self) -> usize {
        self.state.selected.get()
    }

    /// Selects an index without invoking the callback.
    pub fn set_selected(&self, index: usize) {
        if index < self.state.buttons.len() {
            self.state.selected.set(index);
            self.sync_buttons();
        }
    }

    /// Connects the change callback - replaces the previous one.
    pub fn connect_change(&self, callback: impl Fn(usize) + 'static) {
        *self.state.callback.borrow_mut() = Some(std::boxed::Box::new(callback));
    }

    /// Wires each button's `toggled` signal to exclusive selection.
    fn connect_buttons(&self) {
        for (index, button) in self.state.buttons.iter().enumerate() {
            let group = self.clone();
            button.connect_toggled(move |button| {
                if group.state.syncing.get() {
                    return;
                }
                if button.is_active() {
                    group.state.selected.set(index);
                    group.sync_buttons();
                    if let Some(callback) = group.state.callback.borrow().as_ref() {
                        callback(index);
                    }
                } else if group.state.selected.get() == index {
                    // Re-pressing the active button: keep the
                    // selection exclusive.
                    group.sync_buttons();
                }
            });
        }
    }

    /// Pushes `selected` onto the buttons.
    fn sync_buttons(&self) {
        self.state.syncing.set(true);
        for (index, button) in self.state.buttons.iter().enumerate() {
            button.set_active(index == self.state.selected.get());
        }
        self.state.syncing.set(false);
    }
}
