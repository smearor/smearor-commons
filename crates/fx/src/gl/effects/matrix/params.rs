//! `MatrixParams` - the typed parameter state of the matrix effect.

use crate::ParamKind;
use crate::ParamSpec;
use crate::gl::Palette;
use crate::gl::palette::PALETTE_OPTIONS;
use smearor_commons_geometry::Interval;
use smearor_commons_timing::FrameRate;

/// Which glyph repertoire fills the atlas.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum GlyphSet {
    /// ASCII letters and digits.
    #[default]
    Ascii,
    /// Halfwidth katakana - the classic look.
    Katakana,
}

/// The glyph-set names in enum order - `ParamKind::Choice`
/// `options`.
pub const GLYPH_SET_OPTIONS: &[&str] = &["ascii", "katakana"];

impl GlyphSet {
    /// Index into `GLYPH_SET_OPTIONS` - the `Choice` currency.
    pub fn index(&self) -> usize {
        match self {
            Self::Ascii => 0,
            Self::Katakana => 1,
        }
    }

    /// The `index`-th glyph set (`None` out of range).
    pub fn at(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Ascii),
            1 => Some(Self::Katakana),
            _ => None,
        }
    }
}

/// The `params()` spec table - keys, labels, widget bounds and
/// defaults in [`MatrixParams`] field order. The default-parity
/// test guards this against the `Default` impl.
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "glyph_set",
        label: "Glyph Set",
        kind: ParamKind::Choice {
            options: GLYPH_SET_OPTIONS,
            default: 0,
        },
    },
    ParamSpec {
        key: "density",
        label: "Column Density",
        kind: ParamKind::Float {
            range: Interval::new(0.1, 5.0),
            step: 0.1,
            default: 1.0,
        },
    },
    ParamSpec {
        key: "speed",
        label: "Fall Speed",
        kind: ParamKind::Float {
            range: Interval::new(0.0, 5.0),
            step: 0.05,
            default: 0.25,
        },
    },
    ParamSpec {
        key: "palette",
        label: "Palette",
        kind: ParamKind::Choice {
            options: PALETTE_OPTIONS,
            default: 1,
        },
    },
    ParamSpec {
        key: "max_fps",
        label: "Max FPS",
        kind: ParamKind::Float {
            range: Interval::new(1.0, 240.0),
            step: 5.0,
            default: 30.0,
        },
    },
    ParamSpec {
        key: "font",
        label: "Font Path",
        kind: ParamKind::Text { default: "" },
    },
    ParamSpec {
        key: "rows",
        label: "Rows",
        kind: ParamKind::Float {
            range: Interval::new(4.0, 96.0),
            step: 1.0,
            default: 24.0,
        },
    },
];

/// Tunables of [`crate::gl::Matrix`]; keys and defaults live in
/// `PARAMS` - this struct is the typed storage `values()` and
/// `set_values()` read and write.
#[derive(Debug, Clone)]
pub struct MatrixParams {
    /// Glyph repertoire (`ascii` or `katakana`).
    pub glyph_set: GlyphSet,
    /// Number of rain columns per screen width unit (~columns / 10).
    pub density: f64,
    /// Fall speed multiplier.
    pub speed: f64,
    /// Color ramp (`terminal` is the classic green).
    pub palette: Palette,
    /// Frame-rate cap for the render loop.
    pub max_fps: FrameRate,
    /// TTF/OTF path for the glyph atlas - empty picks a bundled
    /// fallback pattern set (atlas still works without a font).
    pub font: String,
    /// Rows per screen height unit.
    pub rows: f64,
}

impl Default for MatrixParams {
    fn default() -> Self {
        Self {
            glyph_set: GlyphSet::default(),
            density: 1.0,
            speed: 0.25,
            palette: Palette::Terminal,
            font: String::new(),
            rows: 24.0,
            max_fps: FrameRate::new(30.0),
        }
    }
}
