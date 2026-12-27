use smearor_commons_geometry::Rectangle;
use std::collections::BTreeMap;
use std::str::FromStr;
use zbus::Array;
use zbus::Dict;
use zbus::OwnedVariant;

/// Typed reads off an [`OwnedVariant`] the way contract interfaces'
/// `org.freedesktop.DBus.Properties` `GetAll`/`PropertiesChanged`
/// `a{sv}` payloads carry values.
///
/// Every method yields `None` on signature mismatch instead of
/// panicking: unknown or mistyped values are meant to be skipped, not
/// to fail a whole decode pass.
pub trait VariantExt {
    /// A `b` variant.
    fn flag(&self) -> Option<bool>;
    /// A `y` variant (`u8`).
    fn byte(&self) -> Option<u8>;
    /// An `i` variant (`i32`).
    fn integer(&self) -> Option<i32>;
    /// A `u` variant (`u32`).
    fn uint32(&self) -> Option<u32>;
    /// An `x` variant (`i64`).
    fn int64(&self) -> Option<i64>;
    /// A `t` variant (`u64`).
    fn unsigned(&self) -> Option<u64>;
    /// A `d` variant.
    fn float(&self) -> Option<f64>;
    /// An `s` variant as owned text.
    fn text(&self) -> Option<String>;
    /// An `s` variant parsed through [`FromStr`].
    fn parsed<T: FromStr>(&self) -> Option<T>;
    /// An `s` variant where the empty string is the contract's
    /// "unset" spelling: `""` decodes to `Some(None)`, other text
    /// parses through [`FromStr`].
    fn optional_parsed<T: FromStr>(&self) -> Option<Option<T>>;
    /// An `o` variant (object path).
    fn object_path(&self) -> Option<&zbus::ObjectPath<'_>>;
    /// An `a{ss}` variant as a string map.
    fn string_map(&self) -> Option<BTreeMap<String, String>>;
    /// An `a{sv}` variant as a variant map - the shape `GetAll` and
    /// `PropertiesChanged` nest their `(name, value)` pairs in.
    fn variant_map(&self) -> Option<BTreeMap<String, OwnedVariant>>;
    /// A single `(...)` structure decoded into `T` - `T`'s own
    /// `TryFrom` knows its field layout (e.g. `(iiii)` →
    /// [`Rectangle`]).
    fn structure<T>(&self) -> Option<T>
    where
        for<'a> T: TryFrom<&'a zbus::Variant<'a>>;
    /// An array variant decoded element-wise - `a(...)` for any
    /// `T` that a single [`zbus::Variant`] decodes into.
    fn values<T>(&self) -> Option<Vec<T>>
    where
        for<'a> T: TryFrom<&'a zbus::Variant<'a>>;
    /// An `as` variant - [`Self::values`] specialized for strings.
    fn strings(&self) -> Option<Vec<String>> {
        self.values()
    }
    /// An `a(iiii)` variant as a rectangle list (`x, y, width,
    /// height` per entry) - [`Rectangle`] decodes one `(iiii)`
    /// structure itself, so this is [`Self::values`] specialized.
    fn rects(&self) -> Option<Vec<Rectangle<i32>>> {
        self.values()
    }
}

impl VariantExt for OwnedVariant {
    fn flag(&self) -> Option<bool> {
        self.downcast_ref::<bool>().ok()
    }

    fn byte(&self) -> Option<u8> {
        self.downcast_ref::<u8>().ok()
    }

    fn integer(&self) -> Option<i32> {
        self.downcast_ref::<i32>().ok()
    }

    fn uint32(&self) -> Option<u32> {
        self.downcast_ref::<u32>().ok()
    }

    fn int64(&self) -> Option<i64> {
        self.downcast_ref::<i64>().ok()
    }

    fn unsigned(&self) -> Option<u64> {
        self.downcast_ref::<u64>().ok()
    }

    fn float(&self) -> Option<f64> {
        self.downcast_ref::<f64>().ok()
    }

    fn text(&self) -> Option<String> {
        self.downcast_ref::<&str>().ok().map(ToString::to_string)
    }

    fn parsed<T: FromStr>(&self) -> Option<T> {
        self.text()?.parse().ok()
    }

    fn optional_parsed<T: FromStr>(&self) -> Option<Option<T>> {
        match self.text()?.as_str() {
            "" => Some(None),
            text => text.parse::<T>().ok().map(Some),
        }
    }

    fn object_path(&self) -> Option<&zbus::ObjectPath<'_>> {
        self.downcast_ref::<&zbus::ObjectPath>().ok()
    }

    fn structure<T>(&self) -> Option<T>
    where
        for<'a> T: TryFrom<&'a zbus::Variant<'a>>,
    {
        T::try_from(&**self).ok()
    }

    fn values<T>(&self) -> Option<Vec<T>>
    where
        for<'a> T: TryFrom<&'a zbus::Variant<'a>>,
    {
        let array = self.downcast_ref::<&Array>().ok()?;
        array.iter().map(|element| T::try_from(element).ok()).collect()
    }

    fn string_map(&self) -> Option<BTreeMap<String, String>> {
        let dict = self.downcast_ref::<&Dict>().ok()?;
        dict.iter()
            .map(|(key, value)| {
                let key: &str = key.try_into().ok()?;
                let value: &str = value.try_into().ok()?;
                Some((key.to_string(), value.to_string()))
            })
            .collect()
    }

    fn variant_map(&self) -> Option<BTreeMap<String, OwnedVariant>> {
        let dict = self.downcast_ref::<&Dict>().ok()?;
        dict.iter()
            .map(|(key, value)| {
                let key: &str = key.try_into().ok()?;
                let value = OwnedVariant::try_from(value.clone()).ok()?;
                Some((key.to_string(), value))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::Variant;

    fn owned<T>(value: T) -> OwnedVariant
    where
        T: Into<Variant<'static>>,
    {
        value.into().try_into().expect("owned variant")
    }

    #[test]
    fn scalars_decode_by_signature() {
        assert_eq!(owned(true).flag(), Some(true));
        assert_eq!(owned(7_u8).byte(), Some(7));
        assert_eq!(owned(24_i32).integer(), Some(24));
        assert_eq!(owned(24_u32).uint32(), Some(24));
        assert_eq!(owned(-24_i64).int64(), Some(-24));
        assert_eq!(owned(800_u64).unsigned(), Some(800));
        assert_eq!(owned(2.5).float(), Some(2.5));
        assert_eq!(owned("dark").text().as_deref(), Some("dark"));
    }

    #[test]
    fn signature_mismatch_yields_none() {
        assert_eq!(owned("true").flag(), None);
        assert_eq!(owned(1.0).flag(), None);
        assert_eq!(owned(24_i32).float(), None);
        assert_eq!(owned(800_u64).text(), None);
        assert_eq!(owned(24_u32).int64(), None);
    }

    #[test]
    fn containers_decode() {
        let signature = zbus::Signature::try_from("s").expect("signature");
        let mut map = zbus::Dict::new(&signature, &signature);
        map.add("accent", "#ff0000").expect("entry");
        let variant = OwnedVariant::try_from(Variant::Dict(map)).expect("dict variant");
        assert_eq!(variant.string_map().expect("map").get("accent"), Some(&"#ff0000".to_string()));

        let rects = owned(vec![(3_i32, -7_i32, 40_i32, 12_i32)]);
        assert_eq!(rects.rects(), Some(vec![Rectangle::from_xywh(3, -7, 40, 12)]));

        assert_eq!(owned(vec!["a", "b"]).strings(), Some(vec!["a".to_string(), "b".to_string()]));
    }

    #[test]
    fn structures_decode_through_the_type() {
        let rect = owned((3_i32, -7_i32, 40_i32, 12_i32));
        assert_eq!(rect.structure::<Rectangle<i32>>(), Some(Rectangle::from_xywh(3, -7, 40, 12)));
        assert_eq!(rect.structure::<u32>(), None);
    }

    #[test]
    fn parsed_and_optional_decode_strings() {
        assert_eq!(owned("90.0").parsed::<f64>(), Some(90.0));
        assert_eq!(owned("not-a-number").parsed::<f64>(), None);
        assert_eq!(owned("").optional_parsed::<f64>(), Some(None));
        assert_eq!(owned("2.5").optional_parsed::<f64>(), Some(Some(2.5)));
    }
}
