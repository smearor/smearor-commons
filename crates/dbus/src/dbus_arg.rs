use crate::dbus_type::DbusType;
use crate::error::DbusError;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value as JsonValue;
use zbus::ObjectPath;
use zbus::Variant;

/// A single argument of a [`crate::DbusCall`].
///
/// Scalar JSON values infer their signature: strings become `s`, booleans `b`,
/// integers `x` (`t` past the `i64` range) and floats `d`. An object of the form
/// `{ "type": "uint64", "value": 42 }` forces a specific signature for targets
/// such as `u`, `t` or `o`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DbusArg {
    /// A `{ "type": …, "value": … }` pair forcing an explicit signature.
    Typed {
        /// The D-Bus signature type to marshal the value as.
        #[serde(rename = "type")]
        dbus_type: DbusType,
        /// The JSON scalar to convert.
        value: JsonValue,
    },
    /// A plain JSON scalar whose signature is inferred.
    Scalar(JsonValue),
}

impl From<JsonValue> for DbusArg {
    /// Mirrors the untagged `Deserialize` path: a `{ "type": …, "value": … }`
    /// object with a valid [`DbusType`] becomes a typed argument, anything else
    /// a scalar.
    fn from(value: JsonValue) -> Self {
        if matches!(&value, JsonValue::Object(map) if map.contains_key("type") && map.contains_key("value"))
            && let Ok(arg @ DbusArg::Typed { .. }) = serde_json::from_value(value.clone())
        {
            return arg;
        }
        DbusArg::Scalar(value)
    }
}

impl DbusArg {
    /// Converts the argument to a `zbus::Variant` for marshalling into the call body.
    ///
    /// `index` is the argument's position in the call, used for error reporting.
    pub fn to_variant(&self, index: usize) -> Result<Variant<'static>, DbusError> {
        match self {
            DbusArg::Scalar(value) => scalar_to_variant(value, index),
            DbusArg::Typed { dbus_type, value } => typed_to_variant(*dbus_type, value, index),
        }
    }
}

fn scalar_to_variant(value: &JsonValue, index: usize) -> Result<Variant<'static>, DbusError> {
    match value {
        JsonValue::Bool(value) => Ok(Variant::Bool(*value)),
        JsonValue::Number(number) => {
            if let Some(value) = number.as_i64() {
                Ok(Variant::I64(value))
            } else if let Some(value) = number.as_u64() {
                Ok(Variant::U64(value))
            } else if let Some(value) = number.as_f64() {
                Ok(Variant::F64(value))
            } else {
                Err(invalid(index, "unsupported number"))
            }
        }
        JsonValue::String(value) => Ok(Variant::from(value.clone())),
        _ => Err(invalid(index, "only JSON scalars are supported as arguments")),
    }
}

fn typed_to_variant(dbus_type: DbusType, value: &JsonValue, index: usize) -> Result<Variant<'static>, DbusError> {
    match dbus_type {
        DbusType::String => Ok(Variant::from(required_string(value, index)?.to_owned())),
        DbusType::ObjectPath => Ok(Variant::from(ObjectPath::try_from(required_string(value, index)?.to_owned())?)),
        DbusType::Bool => value.as_bool().map(Variant::Bool).ok_or_else(|| invalid(index, "expected a boolean")),
        DbusType::Byte => integer::<u8>(value, index).map(Variant::U8),
        DbusType::Int16 => integer::<i16>(value, index).map(Variant::I16),
        DbusType::Int32 => integer::<i32>(value, index).map(Variant::I32),
        DbusType::Int64 => integer::<i64>(value, index).map(Variant::I64),
        DbusType::UInt16 => integer::<u16>(value, index).map(Variant::U16),
        DbusType::UInt32 => integer::<u32>(value, index).map(Variant::U32),
        DbusType::UInt64 => integer::<u64>(value, index).map(Variant::U64),
        DbusType::Double => value.as_f64().map(Variant::F64).ok_or_else(|| invalid(index, "expected a number")),
    }
}

fn required_string(value: &JsonValue, index: usize) -> Result<&str, DbusError> {
    value.as_str().ok_or_else(|| invalid(index, "expected a string"))
}

fn integer<T>(value: &JsonValue, index: usize) -> Result<T, DbusError>
where
    T: TryFrom<i64> + TryFrom<u64>,
{
    if let Some(value) = value.as_i64() {
        T::try_from(value).map_err(|_| invalid(index, "integer out of range"))
    } else if let Some(value) = value.as_u64() {
        T::try_from(value).map_err(|_| invalid(index, "integer out of range"))
    } else {
        Err(invalid(index, "expected an integer"))
    }
}

fn invalid(index: usize, reason: &str) -> DbusError {
    DbusError::InvalidArgument {
        index,
        reason: reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signature_of(arg: DbusArg) -> String {
        arg.to_variant(0).expect("argument should convert").value_signature().to_string()
    }

    #[test]
    fn scalar_string_becomes_s() {
        assert_eq!(signature_of(DbusArg::Scalar(serde_json::json!("togglefloating"))), "s");
    }

    #[test]
    fn scalar_bool_becomes_b() {
        assert_eq!(signature_of(DbusArg::Scalar(serde_json::json!(true))), "b");
    }

    #[test]
    fn scalar_integer_becomes_x() {
        assert_eq!(signature_of(DbusArg::Scalar(serde_json::json!(-1))), "x");
    }

    #[test]
    fn scalar_float_becomes_d() {
        assert_eq!(signature_of(DbusArg::Scalar(serde_json::json!(0.5))), "d");
    }

    #[test]
    fn scalar_large_uint_becomes_t() {
        assert_eq!(signature_of(DbusArg::Scalar(serde_json::json!(u64::MAX))), "t");
    }

    #[test]
    fn typed_arg_forces_signature() {
        let arg = DbusArg::Typed {
            dbus_type: DbusType::UInt32,
            value: serde_json::json!(1),
        };
        assert_eq!(signature_of(arg), "u");
    }

    #[test]
    fn typed_arg_rejects_mismatched_json() {
        let arg = DbusArg::Typed {
            dbus_type: DbusType::Bool,
            value: serde_json::json!("yes"),
        };
        assert!(arg.to_variant(0).is_err());
    }

    #[test]
    fn scalar_object_is_rejected() {
        assert!(DbusArg::Scalar(serde_json::json!({"a": 1})).to_variant(0).is_err());
    }

    #[test]
    fn typed_object_deserializes() {
        let arg: DbusArg = serde_json::from_str(r#"{"type": "uint64", "value": 42}"#).expect("typed arg should deserialize");
        assert_eq!(signature_of(arg), "t");
    }
}
