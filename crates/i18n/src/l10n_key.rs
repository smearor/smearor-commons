//! `HasL10nKey` - the convention for domain values that name an
//! i18n message key.

/// Anything usable as a Fluent message key: a `&str`/`String`
/// literal or expression, or a domain value whose variants map to
/// keys - e.g. a `Labels` enum resolving `Labels::MoveDrag` to
/// `move-drag`. `fl!` and the `*_i18n` widget extensions accept
/// `impl HasL10nKey`, so typed keys and plain strings mix freely.
///
/// ```
/// use smearor_commons_i18n::HasL10nKey;
///
/// enum Label { NewMatch }
/// impl HasL10nKey for Label {
///     fn l10n_key(&self) -> &str {
///         match self {
///             Self::NewMatch => "new-match",
///         }
///     }
/// }
/// ```
pub trait HasL10nKey {
    /// The Fluent message key this value resolves to.
    fn l10n_key(&self) -> &str;
}

impl HasL10nKey for str {
    fn l10n_key(&self) -> &str {
        self
    }
}

impl HasL10nKey for String {
    fn l10n_key(&self) -> &str {
        self
    }
}

impl<T: HasL10nKey + ?Sized> HasL10nKey for &T {
    fn l10n_key(&self) -> &str {
        (**self).l10n_key()
    }
}

/// `fl!`'s id normalization: `__fl_key(&$id)` accepts any
/// [`HasL10nKey`] expression - literal, `String`, or enum variant.
#[doc(hidden)]
pub fn __fl_key<T: HasL10nKey + ?Sized>(id: &T) -> &str {
    id.l10n_key()
}
