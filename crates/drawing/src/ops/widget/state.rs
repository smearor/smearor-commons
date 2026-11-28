//! The [`ControlState`] interaction state and the [`ControlColors`]
//! palette it derives from a single accent color.
//!
//! State transitions are consumer-driven: consumers map their
//! pointer/touch events onto states and the specs render whatever
//! they are handed — one frame at a time.

use serde::Deserialize;
use serde::Serialize;
use smearor_commons_color::Color;

/// The interaction state driving a control's derived colors.
///
/// Deliberately minimal — `Focused` (keyboard navigation) is
/// intentionally absent: the consumers are pointer- and touch-first,
/// and `Selected` covers visual emphasis. Adding a variant is a
/// breaking change for exhaustive matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ControlState {
    /// Idle, unfocused.
    #[default]
    Normal,
    /// Pointer over the control.
    Hovered,
    /// Actively pressed down.
    Pressed,
    /// Toggled on / chosen within its group.
    Selected,
    /// Non-interactive, visually dimmed.
    Disabled,
}

impl ControlState {
    /// Derives the working palette for this state from the one
    /// mandatory `accent` color slot — fills fade the accent over the
    /// control's surface, strokes stay close to the accent, `ink`
    /// lifts dark accents to a readable minimum luminance.
    ///
    /// The factors implement the table in `concepts/planned/WIDGETS.md`.
    pub fn derive(self, accent: Color<f64>) -> ControlColors {
        const INK_MIN_LUMINANCE: f64 = 0.55;
        match self {
            Self::Normal => ControlColors::new(accent.fade(0.14), accent, accent.with_min_luminance(INK_MIN_LUMINANCE)),
            Self::Hovered => ControlColors::new(accent.fade(0.24), accent.lighten(0.08), accent.lighten(0.08).with_min_luminance(INK_MIN_LUMINANCE)),
            Self::Pressed => ControlColors::new(accent.fade(0.38), accent.brighten(0.15).clamp(), accent.brighten(0.15).with_min_luminance(INK_MIN_LUMINANCE)),
            Self::Selected => ControlColors::new(accent.fade(0.55), accent, accent.with_min_luminance(INK_MIN_LUMINANCE)),
            Self::Disabled => ControlColors::new(accent.fade(0.06), accent.fade(0.35), accent.fade(0.35)),
        }
    }
}

/// The three resolved colors a control's default implementation
/// works with, derived by [`ControlState::derive`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ControlColors {
    /// State-tinted surface fill.
    pub fill: Color<f64>,
    /// Border and accent-track color.
    pub stroke: Color<f64>,
    /// Foreground label/glyph color — luminance-lifted to stay
    /// readable on the tinted fill.
    pub ink: Color<f64>,
}

impl ControlColors {
    /// Assembles a palette from already-resolved colors.
    pub const fn new(fill: Color<f64>, stroke: Color<f64>, ink: Color<f64>) -> Self {
        Self { fill, stroke, ink }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_color::Luminance;

    fn accent() -> Color<f64> {
        Color::<f64>::new(0.2, 0.5, 0.9)
    }

    #[test]
    fn normal_fill_is_faint_tint_and_stroke_is_accent() {
        let colors = ControlState::Normal.derive(accent());
        assert_eq!(colors.fill, accent().fade(0.14));
        assert_eq!(colors.stroke, accent());
    }

    #[test]
    fn hovered_stroke_is_lightened() {
        let colors = ControlState::Hovered.derive(accent());
        assert_eq!(colors.stroke, accent().lighten(0.08));
        assert_eq!(colors.fill, accent().fade(0.24));
    }

    #[test]
    fn pressed_brightens_more_than_hovered() {
        let pressed = ControlState::Pressed.derive(accent());
        let hovered = ControlState::Hovered.derive(accent());
        assert!(pressed.fill.a > hovered.fill.a);
    }

    #[test]
    fn disabled_fades_heavily() {
        let colors = ControlState::Disabled.derive(accent());
        assert!(colors.fill.a < ControlState::Normal.derive(accent()).fill.a);
        assert_eq!(colors.stroke, accent().fade(0.35));
    }

    #[test]
    fn dark_accent_ink_is_lifted_to_readable_luminance() {
        let dark = Color::<f64>::new(0.02, 0.02, 0.08);
        let ink = ControlState::Normal.derive(dark).ink;
        assert!(ink.luminance_709() >= Luminance::new(0.55));
    }
}
