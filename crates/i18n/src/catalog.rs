/// Declares the module's Fluent catalog, the `L10N` singleton and
/// the `l10n()` accessor - the boilerplate every Smearor gtk crate
/// carried as its own `i18n.rs`/`l10n.rs`.
///
/// ```ignore
/// smearor_commons_i18n::l10n_catalog! {
///     ("en", include_str!("../i18n/en/main.ftl")),
///     ("de", include_str!("../i18n/de/main.ftl")),
/// }
/// ```
///
/// The catalog's first entry is the fallback locale that fills
/// gaps in the negotiated one. `include_str!` paths resolve
/// relative to the file invoking the macro.
///
/// `isolating: false` drops the FSI/PDI bidi marks around
/// interpolated arguments - needed for cairo text, which has no
/// glyphs for U+2068/69 and draws them as "No Glyph" boxes:
///
/// ```ignore
/// smearor_commons_i18n::l10n_catalog! {
///     isolating: false,
///     ("en", include_str!("../i18n/en/main.ftl")),
///     ("de", include_str!("../i18n/de/main.ftl")),
/// }
/// ```
///
/// `keyed` emits a free `pub fn l10n(key: &str) -> String` instead
/// of the `l10n() -> &'static L10n` singleton accessor; `loader`
/// emits `pub fn language_loader() -> &'static L10n` - the
/// accessor name `fl!` call sites conventionally take:
///
/// ```ignore
/// smearor_commons_i18n::l10n_catalog! {
///     keyed,
///     ("en", include_str!("../i18n/en/main.ftl")),
///     ("de", include_str!("../i18n/de/main.ftl")),
/// }
/// ```
///
/// The emitted items are `const CATALOG`, `static L10N` and the
/// `pub(crate) fn l10n`/`pub fn l10n` accessor - a module may
/// contain the macro invocation at most once.
#[macro_export]
macro_rules! l10n_catalog {
    (keyed, isolating: $isolating:literal, $(($code:literal, $ftl:expr)),+ $(,)?) => {
        /// The embedded catalogs - first entry is the fallback that
        /// fills gaps in the negotiated locale.
        const CATALOG: &[(&str, &str)] = &[$(($code, $ftl)),+];

        static L10N: ::std::sync::OnceLock<$crate::L10n> = ::std::sync::OnceLock::new();

        /// The localized string for `key`; unknown keys echo back
        /// so a missing translation is visible, never a crash.
        pub fn l10n(key: &str) -> ::std::string::String {
            L10N.get_or_init(|| $crate::L10n::system(CATALOG).with_use_isolating($isolating)).message(key)
        }
    };
    (keyed, $(($code:literal, $ftl:expr)),+ $(,)?) => {
        $crate::l10n_catalog! { keyed, isolating: true, $(($code, $ftl)),+ }
    };
    (isolating: $isolating:literal, $(($code:literal, $ftl:expr)),+ $(,)?) => {
        /// The embedded catalogs - first entry is the fallback that
        /// fills gaps in the negotiated locale.
        const CATALOG: &[(&str, &str)] = &[$(($code, $ftl)),+];

        static L10N: ::std::sync::OnceLock<$crate::L10n> = ::std::sync::OnceLock::new();

        /// Returns the process-wide localization instance.
        pub(crate) fn l10n() -> &'static $crate::L10n {
            L10N.get_or_init(|| $crate::L10n::system(CATALOG).with_use_isolating($isolating))
        }
    };
    (loader, isolating: $isolating:literal, $(($code:literal, $ftl:expr)),+ $(,)?) => {
        /// The embedded catalogs - first entry is the fallback that
        /// fills gaps in the negotiated locale.
        const CATALOG: &[(&str, &str)] = &[$(($code, $ftl)),+];

        static L10N: ::std::sync::OnceLock<$crate::L10n> = ::std::sync::OnceLock::new();

        /// The shared localization instance - passed to `fl!`.
        pub fn language_loader() -> &'static $crate::L10n {
            L10N.get_or_init(|| $crate::L10n::system(CATALOG).with_use_isolating($isolating))
        }
    };
    (loader, $(($code:literal, $ftl:expr)),+ $(,)?) => {
        $crate::l10n_catalog! { loader, isolating: true, $(($code, $ftl)),+ }
    };
    ($(($code:literal, $ftl:expr)),+ $(,)?) => {
        $crate::l10n_catalog! { isolating: true, $(($code, $ftl)),+ }
    };
}

/// Message lookup in the `i18n_embed_fl::fl!` call shape:
/// `fl!(loader, "id")` or `fl!(loader, "id", key = value, ...)`.
/// Argument keys are idents or string literals - the literal form
/// covers Fluent names like `my-key` that `ident` cannot parse.
/// `loader` is any expression whose type implements
/// [`L10nLoader`](crate::L10nLoader) - a `&'static L10n` (for
/// example from `l10n()`/`language_loader()`), `Rc`/`Arc`/`Box`
/// around one, or a consumer wrapper implementing the trait.
///
/// ```
/// use smearor_commons_i18n::fl;
/// let l10n = smearor_commons_i18n::L10n::for_locale(&[("en", "hi = Hello { $name }")], "en".parse().unwrap_or_default());
/// assert_eq!(fl!(&l10n, "hi", name = "Welt"), "Hello \u{2068}Welt\u{2069}");
/// ```
#[macro_export]
macro_rules! fl {
    ($loader:expr, $id:expr $(,)?) => {
        $crate::L10nLoader::message(&$loader, $crate::__fl_key(&$id))
    };
    // `args` is a reserved pseudo-key: its value is an
    // `Option<&FluentArgs>` forwarded to `message_with` - a real
    // Fluent argument literally named `args` must go through
    // `message_with` directly.
    ($loader:expr, $id:expr, args = $args:expr $(,)?) => {
        $crate::L10nLoader::message_with(&$loader, $crate::__fl_key(&$id), $args)
    };
    ($loader:expr, $id:expr, $($key:tt = $value:expr),+ $(,)?) => {{
        let mut args = $crate::FluentArgs::new();
        $($crate::__fl_arg!(args, $key, $value);)+
        $crate::L10nLoader::message_args(&$loader, $crate::__fl_key(&$id), &args)
    }};
    // Fluent attributes: `fl!(loader, "id", "attr")` resolves the
    // `id.attr` attribute; the same `args =`/`key = value` forms
    // apply after the attribute literal.
    ($loader:expr, $id:expr, $attr:literal, args = $args:expr $(,)?) => {
        $crate::L10nLoader::message_attr_with(&$loader, $crate::__fl_key(&$id), $attr, $args)
    };
    ($loader:expr, $id:expr, $attr:literal, $($key:tt = $value:expr),+ $(,)?) => {{
        let mut args = $crate::FluentArgs::new();
        $($crate::__fl_arg!(args, $key, $value);)+
        $crate::L10nLoader::message_attr_args(&$loader, $crate::__fl_key(&$id), $attr, &args)
    }};
    ($loader:expr, $id:expr, $attr:literal $(,)?) => {
        $crate::L10nLoader::message_attr(&$loader, $crate::__fl_key(&$id), $attr)
    };
}

/// Sets one `FluentArgs` entry for `fl!` - a literal key is used as
/// is (covers `my-key` names), an ident key goes through
/// `stringify!`. Internal helper for the `fl!` expansion; not part
/// of the public API surface.
#[doc(hidden)]
#[macro_export]
macro_rules! __fl_arg {
    ($args:ident, $key:literal, $value:expr) => {
        $args.set($key, $value)
    };
    ($args:ident, $key:ident, $value:expr) => {
        $args.set(::std::stringify!($key), $value)
    };
}
/// `l10n_keys!` - declares an i18n key enum and its
/// [`HasL10nKey`](crate::HasL10nKey) impl in one pass. Each variant
/// names its Fluent key once; the match boilerplate and per-variant
/// docs come from the macro.
///
/// ```ignore
/// smearor_commons_i18n::l10n_keys! {
///     /// The i18n message keys of the UI strings.
///     pub(crate) enum Labels {
///         CardTitle = "card-title",
///         NewMatch = "new-match",
///     }
/// }
/// // labels.l10n_key() / fl!(l10n(), Labels::CardTitle) work.
/// ```
#[macro_export]
macro_rules! l10n_keys {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($variant:ident = $key:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name {
            $(#[doc = concat!("`", $key, "`.")] $variant),+
        }

        impl $crate::HasL10nKey for $name {
            fn l10n_key(&self) -> &str {
                match self {
                    $(Self::$variant => $key),+
                }
            }
        }
    };
}
