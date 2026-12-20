//! The live dashboard state and the pointer hit vocabulary.

use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;

use crate::model::ACCENT_SLOTS;
use crate::model::DemoColor;
use crate::model::PAGES;
use crate::model::color;

/// Which dashboard element the pointer is over — the hit-test result
/// that maps onto `ControlState` and click actions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    Apply,
    Play,
    Toggle,
    Check,
    Minus,
    Plus,
    Slider,
    Dial,
    Fader,
    Drawbar,
    Wheel,
}

/// The live dashboard state — pointer status plus the values the
/// widgets and indicators share.
#[derive(Clone, Copy)]
pub struct Demo {
    /// Slider value driving meter, gauge, scrollbar and sparkline.
    pub slider: Fraction,
    /// Dial value driving the segment gauge.
    pub dial: Fraction,
    /// Console fader value.
    pub fader: Fraction,
    /// Drawbar value — snapped to `0..=8` steps.
    pub drawbar: Fraction,
    /// Wheel value — springs back to center when released.
    pub wheel: Fraction,
    /// Eased toggle position, moving toward `toggle_on`.
    pub toggle: Fraction,
    /// Whether the toggle is switched on — `toggle` eases toward it.
    pub toggle_on: bool,
    /// Eased checkbox fraction, moving toward `check_on`.
    pub checked: Fraction,
    /// Whether the checkbox is checked — `checked` eases toward it.
    pub check_on: bool,
    /// Selected accent in the segmented control.
    pub accent: DemoColor,
    /// Stepper counter — pages the dots and feeds the badge.
    pub pages: i64,
    /// Status dot enabled via the play button.
    pub status_on: bool,
    /// The element under the pointer — drives the hover `ControlState`.
    pub hover: Option<Hit>,
    /// The element held down — press highlight and drag target.
    pub pressed: Option<Hit>,
}

impl Demo {
    /// The color of the currently selected accent slot.
    pub fn accent(&self) -> Color<f64> {
        color(self.accent)
    }
    /// The segmented index of the selected accent slot.
    pub fn accent_index(&self) -> usize {
        ACCENT_SLOTS.iter().position(|&slot| slot == self.accent).unwrap_or(0)
    }
    /// The stepper counter wrapped into page-dot range.
    pub fn page(&self) -> usize {
        self.pages.rem_euclid(PAGES as i64) as usize
    }
}
