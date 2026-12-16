//! `L10nLoader` - the lookup contract `fl!` expands against.

use crate::L10n;
use fluent_bundle::FluentArgs;

/// Anything that can serve localized messages: an [`L10n`] or a
/// consumer wrapper delegating to one. `fl!` calls these methods
/// through the trait, so an unsupported loader type fails with a
/// `T: L10nLoader` bound error rather than "no method named".
///
/// Implementing for a wrapper type needs the two `*_with` methods;
/// the other four are provided.
///
/// ```
/// use smearor_commons_i18n::FluentArgs;
/// use smearor_commons_i18n::L10n;
/// use smearor_commons_i18n::L10nLoader;
///
/// struct AppL10n(L10n);
/// impl L10nLoader for AppL10n {
///     fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
///         self.0.message_with(id, args)
///     }
///     fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
///         self.0.message_attr_with(id, attr, args)
///     }
/// }
/// ```
pub trait L10nLoader {
    /// The localized message for `id`, or `id` itself as fallback.
    fn message(&self, id: &str) -> String {
        self.message_with(id, None)
    }

    /// The localized message for `id` with Fluent arguments, or
    /// `id` itself as fallback.
    fn message_args(&self, id: &str, args: &FluentArgs) -> String {
        self.message_with(id, Some(args))
    }

    /// The localized message for `id` with optional Fluent
    /// arguments, or `id` itself as fallback.
    fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String;

    /// The localized attribute `attr` of message `id`, or the
    /// `id.attr` key itself as fallback.
    fn message_attr(&self, id: &str, attr: &str) -> String {
        self.message_attr_with(id, attr, None)
    }

    /// The localized attribute `attr` of message `id` with Fluent
    /// arguments, or the `id.attr` key itself as fallback.
    fn message_attr_args(&self, id: &str, attr: &str, args: &FluentArgs) -> String {
        self.message_attr_with(id, attr, Some(args))
    }

    /// The localized attribute `attr` of message `id` with optional
    /// Fluent arguments, or the `id.attr` key itself as fallback.
    fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String;
}

impl L10nLoader for L10n {
    fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
        L10n::message_with(self, id, args)
    }

    fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
        L10n::message_attr_with(self, id, attr, args)
    }
}

impl<T: L10nLoader + ?Sized> L10nLoader for &T {
    fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_with(id, args)
    }

    fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_attr_with(id, attr, args)
    }
}

impl<T: L10nLoader + ?Sized> L10nLoader for std::boxed::Box<T> {
    fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_with(id, args)
    }

    fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_attr_with(id, attr, args)
    }
}

impl<T: L10nLoader + ?Sized> L10nLoader for std::rc::Rc<T> {
    fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_with(id, args)
    }

    fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_attr_with(id, attr, args)
    }
}

impl<T: L10nLoader + ?Sized> L10nLoader for std::sync::Arc<T> {
    fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_with(id, args)
    }

    fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
        (**self).message_attr_with(id, attr, args)
    }
}
