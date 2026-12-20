//! The [`ThumbShape`] enum — the handle a [`Slider`](crate::Slider)
//! draws on its track.

/// The handle shape a [`Slider`](crate::Slider) renders —
/// a round knob, or a grip pill like console faders and
/// organ drawbars carry. Render-only: `knob_center`,
/// `fraction_at` and `hit` are unaffected, so both shapes
/// handle identically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThumbShape {
    /// Circular knob — cross-axis quarter radius.
    #[default]
    Round,
    /// Rounded-rect grip with a groove line across the middle —
    /// the console-fader look.
    Grip,
}
