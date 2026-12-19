//! The JSON `params` bridge: a free-form `params` object mapped
//! onto an effect's [`ParamSpec`] table, strict on unknown keys
//! (the `deny_unknown_fields` equivalent) and kind-checked per
//! spec. Live values travel as [`ParamValue`]s in `params()` order.

use crate::ParamKind;
use crate::ParamSpec;
use crate::ParamValue;
use crate::gl::GlError;
use smearor_commons_geometry::Interval;

/// The reset currency: every spec's declared default, in order.
/// `set_params` on a missing/`null` `params` object restores
/// exactly this.
pub fn default_values(specs: &[ParamSpec]) -> Vec<ParamValue> {
    specs.iter().map(ParamSpec::default_value).collect()
}

/// Applies a JSON `params` object onto `values` (the live vector
/// in `specs` order). Every key must name a spec - unknown keys
/// fail strict ([`GlError::Param`] naming the key), and each value
/// is converted per the spec's [`ParamKind`]. `Value::Null` (a
/// missing `params` table) resets `values` to the spec defaults.
pub fn patch_values(specs: &[ParamSpec], values: &mut Vec<ParamValue>, params: &serde_json::Value) -> Result<(), GlError> {
    let object = match params {
        serde_json::Value::Null => {
            *values = default_values(specs);
            return Ok(());
        }
        serde_json::Value::Object(object) => object,
        other => {
            return Err(GlError::Param {
                field: String::new(),
                reason: format!("expected a params object, got {other}"),
            });
        }
    };
    for (key, json) in object {
        let Some(index) = specs.iter().position(|spec| spec.key == key) else {
            return Err(GlError::Param {
                field: key.clone(),
                reason: "unknown parameter".to_owned(),
            });
        };
        values[index] = value_to_param(key, &specs[index].kind, json)?;
    }
    Ok(())
}

/// Converts one JSON value into the [`ParamValue`] the spec's
/// kind expects (`Float` wants a number, `Choice` an option name,
/// ...).
fn value_to_param(key: &str, kind: &ParamKind, json: &serde_json::Value) -> Result<ParamValue, GlError> {
    let mismatch = |expected: &str| GlError::Param {
        field: key.to_owned(),
        reason: format!("expected {expected}, got {json}"),
    };
    match kind {
        ParamKind::Float { .. } => json.as_f64().map(ParamValue::Float).ok_or_else(|| mismatch("a number")),
        ParamKind::Int { .. } => json.as_i64().map(ParamValue::Int).ok_or_else(|| mismatch("an integer")),
        ParamKind::Toggle { .. } => json.as_bool().map(ParamValue::Bool).ok_or_else(|| mismatch("a boolean")),
        ParamKind::Color { .. } => serde_json::from_value(json.clone())
            .map(ParamValue::Color)
            .map_err(|_| mismatch("a color string")),
        ParamKind::Choice { options, .. } => json
            .as_str()
            .and_then(|name| options.iter().position(|option| *option == name))
            .map(ParamValue::Choice)
            .ok_or_else(|| mismatch(&format!("one of {}", options.join(", ")))),
        ParamKind::Text { .. } => json.as_str().map(|s| ParamValue::Text(s.to_owned())).ok_or_else(|| mismatch("a string")),
    }
}

/// `GlError::Param` for an index/kind mismatch against `specs` -
/// the shared message every `set_values` produces.
pub(crate) fn param_mismatch(specs: &[ParamSpec], index: usize) -> GlError {
    GlError::Param {
        field: specs.get(index).map(|spec| spec.key).unwrap_or("?").to_owned(),
        reason: "wrong parameter kind".to_owned(),
    }
}

/// `GlError::Param` for a `set_values` vector of the wrong length.
pub(crate) fn param_count(effect: &str, specs: &[ParamSpec], got: usize) -> GlError {
    GlError::Param {
        field: String::new(),
        reason: format!("{effect} takes {} parameters, got {got}", specs.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn specs() -> &'static [ParamSpec] {
        const SPECS: &[ParamSpec] = &[
            ParamSpec {
                key: "density",
                label: "Density",
                kind: ParamKind::Float {
                    range: Interval::new(0.0, 1.0),
                    step: 0.05,
                    default: 0.5,
                },
            },
            ParamSpec {
                key: "mode",
                label: "Mode",
                kind: ParamKind::Choice {
                    options: &["a", "b"],
                    default: 0,
                },
            },
        ];
        SPECS
    }

    #[test]
    fn object_patches_named_keys_only() {
        let mut values = default_values(specs());
        patch_values(specs(), &mut values, &json!({ "density": 0.9 })).expect("valid");
        assert_eq!(values[0], ParamValue::Float(0.9));
        assert_eq!(values[1], ParamValue::Choice(0));
    }

    #[test]
    fn unknown_key_is_rejected_strictly() {
        let mut values = default_values(specs());
        let error = patch_values(specs(), &mut values, &json!({ "nope": 1 })).expect_err("rejects");
        assert!(matches!(error, GlError::Param { field, .. } if field == "nope"));
    }

    #[test]
    fn null_resets_to_spec_defaults() {
        let mut values = vec![ParamValue::Float(0.99), ParamValue::Choice(1)];
        patch_values(specs(), &mut values, &serde_json::Value::Null).expect("valid");
        assert_eq!(values, default_values(specs()));
    }

    #[test]
    fn choice_accepts_option_names_only() {
        let mut values = default_values(specs());
        patch_values(specs(), &mut values, &json!({ "mode": "b" })).expect("valid");
        assert_eq!(values[1], ParamValue::Choice(1));
        assert!(patch_values(specs(), &mut values, &json!({ "mode": "c" })).is_err());
    }
}
