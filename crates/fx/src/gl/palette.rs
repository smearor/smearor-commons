//! `Palette` - the named two-stop color ramps the effects share.
//!
//! The vocabulary is a `palette_definition!` enum (serde `palette =
//! "ocean"`, `slots()`/`name()` for completeness checks); the actual
//! stop colors live in `static_palette!` tables - `const`-built,
//! no allocation, complete-coverage verifiable via `is_complete()`.

use smearor_commons_color::Color;
use smearor_commons_color::PaletteDefinition;
use smearor_commons_color::StaticPalette;
use smearor_commons_color::palette_definition;
use smearor_commons_color::static_palette;

palette_definition! {
    /// A color ramp: dark `base` plus bright `peak`, interpolated
    /// in shader land by the effect's intensity.
    ///
    /// Per-variant `serde(rename)` keeps the wire names equal to
    /// the slot names - an enum-level `rename_all` would sit
    /// before the macro's generated derives (legacy_derive_helpers).
    pub enum Palette {
        /// Deep blue water tones.
        #[serde(rename = "ocean")]
        Ocean => "ocean",
        /// Matrix green on black.
        #[serde(rename = "terminal")]
        Terminal => "terminal",
        /// Warm ember tones.
        #[serde(rename = "inferno")]
        Inferno => "inferno",
        /// Cold indigo/violet space tones.
        #[serde(rename = "nebula")]
        Nebula => "nebula"
    }
}

/// The `base` (dark) stop of every ramp.
static BASES: StaticPalette<Palette, f32> = static_palette! {
    Palette::Ocean => Color::<f32>::new(0.02, 0.08, 0.16),
    Palette::Terminal => Color::<f32>::new(0.0, 0.05, 0.01),
    Palette::Inferno => Color::<f32>::new(0.08, 0.01, 0.0),
    Palette::Nebula => Color::<f32>::new(0.03, 0.02, 0.10),
};

/// The `peak` (bright) stop of every ramp.
static PEAKS: StaticPalette<Palette, f32> = static_palette! {
    Palette::Ocean => Color::<f32>::new(0.35, 0.75, 0.95),
    Palette::Terminal => Color::<f32>::new(0.35, 1.0, 0.45),
    Palette::Inferno => Color::<f32>::new(1.0, 0.55, 0.15),
    Palette::Nebula => Color::<f32>::new(0.55, 0.45, 0.95),
};

/// Black fallback for a missing table entry (`is_complete` tests
/// make this unreachable).
const MISSING: Color<f32> = Color::<f32>::new(0.0, 0.0, 0.0);

/// The palette names in `slots()` order - `ParamKind::Choice`
/// `options` for every effect's `palette` parameter.
pub const PALETTE_OPTIONS: &[&str] = &["ocean", "terminal", "inferno", "nebula"];

impl Palette {
    /// The `base` color stop (linear RGB).
    pub fn base(&self) -> [f32; 3] {
        rgb(BASES.get_or(self, MISSING))
    }

    /// The `peak` color stop (linear RGB).
    pub fn peak(&self) -> [f32; 3] {
        rgb(PEAKS.get_or(self, MISSING))
    }

    /// Index into `slots()` - the `ParamKind::Choice` currency.
    pub fn index(&self) -> usize {
        Self::slots().iter().position(|slot| slot == self).unwrap_or(0)
    }

    /// The `index`-th slot (`None` when out of range).
    pub fn at(index: usize) -> Option<Self> {
        Self::slots().get(index).copied()
    }
}

impl Default for Palette {
    /// `Ocean` - the house default.
    fn default() -> Self {
        Self::Ocean
    }
}

/// `Color<f32>` as a `[r, g, b]` uniform triple.
fn rgb(color: Color<f32>) -> [f32; 3] {
    [color.r, color.g, color.b]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slot_has_both_stops() {
        assert!(BASES.is_complete(), "missing base stops: {:?}", BASES.missing());
        assert!(PEAKS.is_complete(), "missing peak stops: {:?}", PEAKS.missing());
    }

    #[test]
    fn palette_options_match_slot_order() {
        let names: Vec<&str> = Palette::slots().iter().map(|slot| slot.name()).collect();
        assert_eq!(names, PALETTE_OPTIONS);
    }

    #[test]
    fn serde_names_match_palette_definition() {
        for slot in Palette::slots() {
            let json = serde_json::to_value(slot).expect("serialize");
            assert_eq!(json.as_str(), Some(slot.name()));
        }
    }
}
