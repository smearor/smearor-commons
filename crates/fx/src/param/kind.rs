use smearor_commons_color::Color;
use smearor_commons_geometry::Interval;
use smearor_commons_geometry::Step;

/// The widget/kind of a parameter, carrying the schema default.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum ParamKind {
    /// Float slider - GSettings schema `d`.
    Float {
        /// The slider's `[min, max]` value range.
        range: Interval,
        /// Step granularity (drives slider digits).
        step: Step,
        /// The schema default.
        default: f64,
    },
    /// Integer spin - GSettings schema `i`.
    Int {
        /// The spin's `[min, max]` value range.
        range: Interval<i64>,
        /// The schema default.
        default: i64,
    },
    /// Toggle - GSettings schema `b`.
    Toggle {
        /// The schema default.
        default: bool,
    },
    /// Color picker - GSettings schema `s` `rgba(...)`.
    /// `Color<f64>` serializes as a string (`"rgba(76, 51, 25, 0.0)"`,
    /// `#fc0`) - byte-identical to BMW's color keys.
    Color {
        /// The schema default.
        default: Color<f64>,
    },
    /// Dropdown - enum-ish params (Morph's `uStyle` etc.).
    Choice {
        /// The dropdown entries in index order.
        options: &'static [&'static str],
        /// The schema default index.
        default: usize,
    },
    /// Free-text entry (paths, font names) - GSettings schema `s`.
    Text {
        /// The schema default.
        default: &'static str,
    },
}
