use super::ParamKind;

use smearor_commons_color::Color;
use smearor_commons_geometry::Interval;
use smearor_commons_geometry::Step;

/// How one parameter is declared - keys match serde field names.
///
/// `params()` metadata drives everything downstream: GTK control rows
/// (phase 3 experimenter), serde defaults, `emit` codegen.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ParamSpec {
    /// The serde/JSON key, e.g. `"scale"`.
    pub key: &'static str,
    /// The control label, e.g. `"Scale"`.
    pub label: &'static str,
    /// Widget + default information.
    pub kind: ParamKind,
}

impl ParamSpec {
    /// A spec of `kind` — the escape hatch for hand-built kinds.
    pub const fn new(key: &'static str, label: &'static str, kind: ParamKind) -> Self {
        Self { key, label, kind }
    }

    /// A float-slider spec: `range`, `step`, `default`.
    pub const fn float(key: &'static str, label: &'static str, range: Interval, step: Step, default: f64) -> Self {
        Self::new(key, label, ParamKind::Float { range, step, default })
    }

    /// An integer-spin spec: `range`, `default`.
    pub const fn int(key: &'static str, label: &'static str, range: Interval<i64>, default: i64) -> Self {
        Self::new(key, label, ParamKind::Int { range, default })
    }

    /// A toggle spec.
    pub const fn toggle(key: &'static str, label: &'static str, default: bool) -> Self {
        Self::new(key, label, ParamKind::Toggle { default })
    }

    /// A color-picker spec.
    pub const fn color(key: &'static str, label: &'static str, default: Color<f64>) -> Self {
        Self::new(key, label, ParamKind::Color { default })
    }

    /// A dropdown spec: `options` in index order, `default` the index.
    pub const fn choice(key: &'static str, label: &'static str, options: &'static [&'static str], default: usize) -> Self {
        Self::new(key, label, ParamKind::Choice { options, default })
    }

    /// A free-text spec.
    pub const fn text(key: &'static str, label: &'static str, default: &'static str) -> Self {
        Self::new(key, label, ParamKind::Text { default })
    }

    /// The spec's declared default as a [`crate::ParamValue`] - the
    /// reset currency for `set_params` on an empty/`null` params
    /// object.
    pub fn default_value(&self) -> crate::ParamValue {
        match &self.kind {
            ParamKind::Float { default, .. } => crate::ParamValue::Float(*default),
            ParamKind::Int { default, .. } => crate::ParamValue::Int(*default),
            ParamKind::Toggle { default } => crate::ParamValue::Bool(*default),
            ParamKind::Color { default } => crate::ParamValue::Color(*default),
            ParamKind::Choice { default, .. } => crate::ParamValue::Choice(*default),
            ParamKind::Text { default } => crate::ParamValue::Text((*default).to_owned()),
        }
    }
}
