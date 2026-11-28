//! The dashboard palette — semantic slots and their colors.

use smearor_commons_color::Color;
use smearor_commons_color::StaticPalette;
use smearor_commons_color::palette_definition;
use smearor_commons_color::static_palette;

/// The segment labels matching [`ACCENT_SLOTS`].
pub const ACCENT_LABELS: [&str; 3] = ["Blue", "Green", "Amber"];

palette_definition! {
    /// The semantic color slots of the dashboard — the three accents
    /// double as the segmented-control options.
    pub enum DemoColor {
        /// Primary accent (segment "Blue").
        Blue => "blue",
        /// Alternate accent (segment "Green").
        Green => "green",
        /// Warm accent (segment "Amber").
        Amber => "amber",
        /// Unfilled track behind interactive fills.
        Track => "track",
        /// Canvas background.
        Background => "background",
        /// Panel surface.
        Panel => "panel",
        /// Panel border.
        PanelBorder => "panel border",
        /// Widget tag ink.
        Label => "label",
        /// Section caption ink.
        Caption => "caption",
        /// Foreground on top of a solid accent fill.
        OnAccent => "on accent",
        /// Sector fill accent.
        Pink => "pink",
        /// Sector fill accent.
        Teal => "teal"
    }
}

/// The dashboard palette — `static_palette!` keeps it allocation-free.
pub static PALETTE: StaticPalette<DemoColor, f64> = static_palette! {
    DemoColor::Blue => Color::<f64>::new(0.25, 0.55, 0.95),
    DemoColor::Green => Color::<f64>::new(0.15, 0.75, 0.45),
    DemoColor::Amber => Color::<f64>::new(0.95, 0.65, 0.15),
    DemoColor::Track => Color::<f64>::new(0.16, 0.18, 0.22),
    DemoColor::Background => Color::<f64>::new(0.05, 0.06, 0.09),
    DemoColor::Panel => Color::<f64>::new(0.08, 0.10, 0.14),
    DemoColor::PanelBorder => Color::<f64>::new(0.20, 0.23, 0.30),
    DemoColor::Label => Color::<f64>::new(0.49, 0.53, 0.61),
    DemoColor::Caption => Color::<f64>::new(0.63, 0.67, 0.76),
    DemoColor::OnAccent => Color::<f64>::new(1.0, 1.0, 1.0),
    DemoColor::Pink => Color::<f64>::new(0.85, 0.25, 0.50),
    DemoColor::Teal => Color::<f64>::new(0.30, 0.80, 0.80),
};

/// The accent slot order the segmented control indexes into.
pub const ACCENT_SLOTS: [DemoColor; 3] = [DemoColor::Blue, DemoColor::Green, DemoColor::Amber];

/// Palette lookup — the palette is complete by construction; the
/// fallback keeps `get_or` non-panicking if a slot is ever dropped.
pub fn color(slot: DemoColor) -> Color<f64> {
    PALETTE.get_or(&slot, Color::<f64>::BLACK)
}
