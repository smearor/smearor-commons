use super::ParamKind;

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
