//! glib property wiring for the f64-backed scalar NewTypes:
//! [`glib::types::StaticType`]/[`glib::value::ToValue`]/
//! [`glib::value::FromValue`] transparently over `f64` plus
//! [`glib::HasParamSpec`] over `ParamSpecDouble`. With these impls a
//! `Cell<NewType>` field is usable in `#[derive(glib::Properties)]`
//! structs directly, so GObject properties can carry the typed unit
//! instead of a bare `f64`.
//!
//! The impls live next to each type; this module only carries the
//! macro that generates them.

/// `StaticType`/`ToValue`/`FromValue`/`HasParamSpec` for a NewType
/// whose wire representation is a plain `f64` (`new`/`as_f64`).
macro_rules! impl_f64_property {
    ($ty:ty) => {
        impl glib::types::StaticType for $ty {
            /// Transparent over `f64`: the `Value` holds a plain `d`.
            fn static_type() -> glib::Type {
                <f64 as glib::types::StaticType>::static_type()
            }
        }

        impl glib::value::ToValue for $ty {
            /// Encoded as a plain `f64` `Value`.
            fn to_value(&self) -> glib::Value {
                self.as_f64().to_value()
            }

            fn value_type(&self) -> glib::Type {
                glib::Type::F64
            }
        }

        unsafe impl<'a> glib::value::FromValue<'a> for $ty {
            type Checker = glib::value::GenericValueTypeChecker<Self>;

            /// # Safety
            /// `Self::Checker::check()` must have been called first and
            /// must not have failed. The checker verifies the `Value`
            /// holds `Self::static_type()`, which is `f64` here, so the
            /// delegated `f64::from_value` call satisfies its own
            /// safety precondition.
            unsafe fn from_value(value: &'a glib::Value) -> Self {
                let raw = unsafe { <f64 as glib::value::FromValue>::from_value(value) };
                Self::new(raw)
            }
        }

        impl glib::HasParamSpec for $ty {
            type ParamSpec = glib::ParamSpecDouble;
            /// Setters keep the typed unit - no raw `f64` leaks into
            /// the generated `set_*` signatures.
            type SetValue = Self;
            type BuilderFn = fn(&str) -> glib::ParamSpecDoubleBuilder;

            fn param_spec_builder() -> Self::BuilderFn {
                glib::ParamSpecDouble::builder
            }
        }
    };
}

pub(crate) use impl_f64_property;
