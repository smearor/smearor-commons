use crate::error::DbusError;
use zbus::Array;
use zbus::OwnedObjectPath;
use zbus::OwnedStructure;
use zbus::Signature;
use zbus::Variant;
use zbus::message::Body;

/// Deserializes a method reply or signal body into its top-level values.
///
/// A `(…)` body — the shape zbus peers emit for any argument list — becomes the
/// structure's fields, a bare single-value body becomes one element and an empty
/// body becomes none.
pub(crate) fn body_variants(body: &Body) -> Result<Vec<Variant<'static>>, DbusError> {
    match body.signature() {
        Signature::Unit => Ok(Vec::new()),
        Signature::Structure(_) => Ok(body.deserialize::<OwnedStructure>()?.0.into_fields()),
        signature => Ok(vec![basic_variant(body, signature)?]),
    }
}

fn basic_variant(body: &Body, signature: &Signature) -> Result<Variant<'static>, DbusError> {
    let variant = match signature {
        Signature::Str => Variant::from(body.deserialize::<String>()?),
        Signature::ObjectPath => Variant::from(body.deserialize::<OwnedObjectPath>()?),
        Signature::Signature => Variant::from(body.deserialize::<Signature>()?),
        Signature::Bool => Variant::Bool(body.deserialize::<bool>()?),
        Signature::U8 => Variant::U8(body.deserialize::<u8>()?),
        Signature::U16 => Variant::U16(body.deserialize::<u16>()?),
        Signature::U32 => Variant::U32(body.deserialize::<u32>()?),
        Signature::U64 => Variant::U64(body.deserialize::<u64>()?),
        Signature::I16 => Variant::I16(body.deserialize::<i16>()?),
        Signature::I32 => Variant::I32(body.deserialize::<i32>()?),
        Signature::I64 => Variant::I64(body.deserialize::<i64>()?),
        Signature::F64 => Variant::F64(body.deserialize::<f64>()?),
        Signature::Array(_) => {
            let array = body.deserialize::<Array>()?;
            let mut elements: Vec<Variant> = Vec::with_capacity(array.len());
            for element in array.iter() {
                elements.push(element.try_to_owned()?.into());
            }
            Variant::from(elements)
        }
        #[cfg(unix)]
        Signature::Fd => Variant::Fd(body.deserialize::<zbus::Fd>()?.try_to_owned()?),
        signature => return Err(DbusError::UnsupportedSignature(signature.to_string())),
    };
    Ok(variant)
}
