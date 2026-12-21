use serde::Deserialize;
use serde::Serialize;

/// An explicitly chosen D-Bus signature type for a [`crate::DbusArg`].
///
/// Untyped JSON arguments infer `s`, `b`, `x`, `d` and `t`; use a typed argument
/// whenever the target method declares another integer width or an object path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DbusType {
    /// A UTF-8 string (`s`).
    String,
    /// A D-Bus object path (`o`).
    #[serde(rename = "object_path")]
    ObjectPath,
    /// A boolean (`b`).
    Bool,
    /// An 8-bit unsigned integer (`y`).
    Byte,
    /// A 16-bit signed integer (`n`).
    Int16,
    /// A 32-bit signed integer (`i`).
    Int32,
    /// A 64-bit signed integer (`x`).
    Int64,
    /// A 16-bit unsigned integer (`q`).
    UInt16,
    /// A 32-bit unsigned integer (`u`).
    UInt32,
    /// A 64-bit unsigned integer (`t`).
    UInt64,
    /// A 64-bit float (`d`).
    Double,
}
