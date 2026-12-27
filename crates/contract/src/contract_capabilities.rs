use crate::DBusPropertyName;
use crate::InterfaceMember;
use crate::InterfaceXml;
use std::borrow::Cow;

/// The bitflag contract behind `RotationCapabilities`,
/// `StyleCapabilities` and every future `*Capabilities` type - which
/// `io.smearor.*` properties a backend honors.
///
/// A capability type contributes only data: its backing integer via
/// [`Self::from_bits`]/[`Self::to_bits`], [`Self::ALL`], and the member
/// tables. Everything else - flag algebra, the `SupportedProperties`
/// listing, write-side gating and the introspection filter - is
/// implemented here once:
///
/// - [`Self::PROPERTY_FLAGS`]: `(flag, property name)` pairs in
///   interface declaration order, the lookup for `Set`/`Get` method
///   pairs and `<property>` nodes.
/// - [`Self::ALWAYS_DECLARED`]: report properties every backend serves
///   regardless of flags (a backend's own answer, not a capability).
/// - [`Self::METHOD_FLAGS`]: `(flag, method name)` pairs for methods
///   not following the `Set<Property>`/`Get<Property>` convention -
///   checked *before* the convention, because e.g. `SetNamedColor`
///   also starts with `Set`.
///
/// `BitOr`/`BitAnd` cannot be provided as blanket impls (the orphan
/// rule rejects foreign traits over a type parameter); the companion
/// [`crate::impl_contract_capability_ops`] macro emits them per type.
pub trait ContractCapabilities: Copy + Eq + Sized + 'static {
    /// Every capability flag set - the full-featured backend path.
    const ALL: Self;

    /// `(flag, D-Bus property name)` pairs in interface declaration
    /// order - [`Self::supported_properties`]' lookup table.
    const PROPERTY_FLAGS: &'static [(Self, DBusPropertyName<'static>)];

    /// D-Bus property names every backend declares unconditionally -
    /// read-only report properties like `KnownColorNames` that are the
    /// backend's own answer rather than a capability.
    const ALWAYS_DECLARED: &'static [DBusPropertyName<'static>] = &[];

    /// `(flag, method name)` pairs for methods outside the
    /// `Set<Property>`/`Get<Property>` convention - `RotateBy` on
    /// `ROTATION`, the `NamedColors` batch ops on `NAMED_COLORS`.
    const METHOD_FLAGS: &'static [(Self, &'static str)] = &[];

    /// Wraps a raw bit set.
    fn from_bits(bits: u64) -> Self;

    /// The raw bit set.
    fn to_bits(self) -> u64;

    /// An empty capability set.
    fn empty() -> Self {
        Self::from_bits(0)
    }

    /// All flags in `other` are set.
    fn contains(self, other: Self) -> bool {
        self.to_bits() & other.to_bits() == other.to_bits()
    }

    /// No flag is set.
    fn is_empty(self) -> bool {
        self.to_bits() == 0
    }

    /// Adds `other`'s flags.
    fn insert(&mut self, other: Self) {
        *self = Self::from_bits(self.to_bits() | other.to_bits());
    }

    /// Removes `other`'s flags.
    fn remove(&mut self, other: Self) {
        *self = Self::from_bits(self.to_bits() & !other.to_bits());
    }

    /// The contract's D-Bus property names this flag set honors, in
    /// declaration order - `SupportedProperties`' content and the
    /// `GetAll`/`interface_xml` filter key.
    fn supported_properties(self) -> impl Iterator<Item = DBusPropertyName<'static>> {
        Self::PROPERTY_FLAGS
            .iter()
            .filter(move |(flag, _)| self.contains(*flag))
            .map(|(_, name)| *name)
            .chain(Self::ALWAYS_DECLARED.iter().copied())
    }

    /// Whether this flag set declares the contract property `name` -
    /// the inverse of [`Self::supported_properties`], and the gating
    /// key for write-side dispatch and [`Self::interface_xml`].
    fn supports_property(self, name: DBusPropertyName<'_>) -> bool {
        Self::ALWAYS_DECLARED.iter().any(|declared| declared.as_str() == name.as_str())
            || Self::PROPERTY_FLAGS
                .iter()
                .any(|(flag, declared)| self.contains(*flag) && declared.as_str() == name.as_str())
    }

    /// Whether a declared method survives this flag set:
    /// [`Self::METHOD_FLAGS`] first (they outrank the convention, e.g.
    /// `SetNamedColor` also starts with `Set`), then
    /// `Set<Property>`/`Get<Property>` pairs follow their property;
    /// unknown method names are kept.
    fn supported_method(self, name: &str) -> bool {
        if let Some((flag, _)) = Self::METHOD_FLAGS.iter().find(|(_, method)| *method == name) {
            return self.contains(*flag);
        }
        name.strip_prefix("Set")
            .or_else(|| name.strip_prefix("Get"))
            .is_none_or(|property| self.supports_property(DBusPropertyName::new(property)))
    }

    /// `canonical` (the interface's introspection XML) restricted to
    /// the properties this flag set honors: each unsupported property
    /// drops its `Set`/`Get` method pair and its `<property>` node,
    /// [`Self::METHOD_FLAGS`] members follow their flag.
    /// [`Self::ALL`] returns `canonical` verbatim.
    ///
    /// The member cutting is [`InterfaceXml`]'s: `ALL` stays
    /// byte-identical to the canonical file, subsets remain minimal
    /// diffs.
    fn interface_xml(self, canonical: &'static str) -> Cow<'static, str> {
        if self == Self::ALL {
            return Cow::Borrowed(canonical);
        }
        InterfaceXml::new(canonical).filter(|member, name| match member {
            InterfaceMember::Method => self.supported_method(name),
            InterfaceMember::Property => self.supports_property(DBusPropertyName::new(name)),
        })
    }
}

/// Emits the `BitOr`/`BitOrAssign`/`BitAnd`/`BitAndAssign` impls a
/// [`ContractCapabilities`] flag type needs. The orphan rule forbids
/// blanket impls of foreign operator traits over a type parameter, so
/// the impls ship as a macro instead - the `bitflags` crate's approach:
///
/// ```ignore
/// smearor_commons_contract::impl_contract_capability_ops!(MyCapabilities);
/// ```
#[macro_export]
macro_rules! impl_contract_capability_ops {
    ($t:ty) => {
        impl ::std::ops::BitOr for $t {
            type Output = Self;

            fn bitor(self, other: Self) -> Self {
                <$t as $crate::ContractCapabilities>::from_bits(
                    <$t as $crate::ContractCapabilities>::to_bits(self) | <$t as $crate::ContractCapabilities>::to_bits(other),
                )
            }
        }

        impl ::std::ops::BitOrAssign for $t {
            fn bitor_assign(&mut self, other: Self) {
                <$t as $crate::ContractCapabilities>::insert(self, other);
            }
        }

        impl ::std::ops::BitAnd for $t {
            type Output = Self;

            fn bitand(self, other: Self) -> Self {
                <$t as $crate::ContractCapabilities>::from_bits(
                    <$t as $crate::ContractCapabilities>::to_bits(self) & <$t as $crate::ContractCapabilities>::to_bits(other),
                )
            }
        }

        impl ::std::ops::BitAndAssign for $t {
            fn bitand_assign(&mut self, other: Self) {
                *self = <$t as $crate::ContractCapabilities>::from_bits(
                    <$t as $crate::ContractCapabilities>::to_bits(*self) & <$t as $crate::ContractCapabilities>::to_bits(other),
                );
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A two-flag example type exercising the defaults.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Example(u8);

    impl Example {
        const FILL: Self = Self(1 << 0);
        const TILT: Self = Self(1 << 1);
        const ALL: Self = Self(0b11);
    }

    impl ContractCapabilities for Example {
        const ALL: Self = Self::ALL;
        const PROPERTY_FLAGS: &'static [(Self, DBusPropertyName<'static>)] =
            &[(Self::FILL, DBusPropertyName::new("Fill")), (Self::TILT, DBusPropertyName::new("Tilt"))];
        const METHOD_FLAGS: &'static [(Self, &'static str)] = &[(Self::TILT, "RotateBy")];

        fn from_bits(bits: u64) -> Self {
            Self(bits as u8)
        }

        fn to_bits(self) -> u64 {
            self.0 as u64
        }
    }

    crate::impl_contract_capability_ops!(Example);

    #[test]
    fn flag_algebra_rides_on_bits() {
        let mut caps = Example::FILL | Example::TILT;
        assert_eq!(caps, Example::ALL);
        assert!(caps.contains(Example::FILL));
        assert!(!Example::empty().contains(Example::FILL));
        caps &= Example::FILL;
        assert_eq!(caps, Example::FILL);
        caps.remove(Example::FILL);
        assert!(caps.is_empty());
        caps |= Example::TILT;
        assert_eq!(caps, Example::TILT);
    }

    #[test]
    fn supported_properties_and_their_inverse() {
        let caps = Example::FILL;
        let names: Vec<_> = caps.supported_properties().collect();
        assert_eq!(names, vec![DBusPropertyName::new("Fill")]);
        assert!(caps.supports_property(DBusPropertyName::new("Fill")));
        assert!(!caps.supports_property(DBusPropertyName::new("Tilt")));
    }

    #[test]
    fn method_gating_prefers_method_flags_over_the_convention() {
        assert!(Example::TILT.supported_method("RotateBy"));
        assert!(!Example::FILL.supported_method("RotateBy"));
        assert!(Example::FILL.supported_method("SetFill"));
        assert!(!Example::TILT.supported_method("GetFill"));
        // Unknown members survive filtering.
        assert!(Example::empty().supported_method("DoSomething"));
    }
}
