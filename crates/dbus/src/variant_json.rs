use crate::error::DbusError;
use serde_json::Map;
use serde_json::Number;
use serde_json::Value as JsonValue;
use zbus::Variant;

/// Converts a D-Bus value to its JSON equivalent.
///
/// Strings, object paths and signatures become strings, numbers and booleans their
/// JSON counterparts, structures and arrays become arrays, dict entries become
/// objects and empty `maybe` values `null`. File descriptors cannot be represented
/// and produce [`DbusError::JsonConversion`].
pub fn variant_to_json(value: &Variant) -> Result<JsonValue, DbusError> {
    match value {
        Variant::Str(value) => Ok(JsonValue::String(value.to_string())),
        Variant::ObjectPath(value) => Ok(JsonValue::String(value.to_string())),
        Variant::Signature(value) => Ok(JsonValue::String(value.to_string())),
        Variant::Bool(value) => Ok(JsonValue::Bool(*value)),
        Variant::U8(value) => Ok(JsonValue::from(*value)),
        Variant::U16(value) => Ok(JsonValue::from(*value)),
        Variant::U32(value) => Ok(JsonValue::from(*value)),
        Variant::U64(value) => Ok(JsonValue::from(*value)),
        Variant::I16(value) => Ok(JsonValue::from(*value)),
        Variant::I32(value) => Ok(JsonValue::from(*value)),
        Variant::I64(value) => Ok(JsonValue::from(*value)),
        Variant::F64(value) => Number::from_f64(*value)
            .map(JsonValue::Number)
            .ok_or(DbusError::JsonConversion("non-finite f64")),
        Variant::Structure(structure) => structure
            .fields()
            .iter()
            .map(variant_to_json)
            .collect::<Result<Vec<_>, _>>()
            .map(JsonValue::Array),
        Variant::Array(array) => array.iter().map(variant_to_json).collect::<Result<Vec<_>, _>>().map(JsonValue::Array),
        Variant::Dict(dict) => {
            let mut map = Map::new();
            for (key, value) in dict.iter() {
                map.insert(key.to_string(), variant_to_json(value)?);
            }
            Ok(JsonValue::Object(map))
        }
        Variant::Variant(inner) => variant_to_json(inner),
        #[cfg(unix)]
        Variant::Fd(_) => Err(DbusError::JsonConversion("file descriptor")),
    }
}

/// Converts the top-level values of a reply or signal body to a single JSON value:
/// `null` for an empty body, the bare value for a single value and an array for
/// several.
pub(crate) fn variants_to_json(variants: &[Variant]) -> Result<JsonValue, DbusError> {
    match variants {
        [] => Ok(JsonValue::Null),
        [single] => variant_to_json(single),
        many => many.iter().map(variant_to_json).collect::<Result<Vec<_>, _>>().map(JsonValue::Array),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_variant_becomes_json_string() {
        let json = variant_to_json(&Variant::from("ok".to_string())).expect("string should convert");
        assert_eq!(json, serde_json::json!("ok"));
    }

    #[test]
    fn structure_becomes_json_array() {
        let structure = zbus::Structure::builder()
            .add_field(1.0_f64)
            .add_field(2.0_f64)
            .build()
            .expect("structure should build");
        let json = variant_to_json(&Variant::Structure(structure)).expect("structure should convert");
        assert_eq!(json, serde_json::json!([1.0, 2.0]));
    }
}
