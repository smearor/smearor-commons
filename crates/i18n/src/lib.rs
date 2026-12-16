//! Fluent localization for Smearor applications.
//!
//! [`L10n`] wraps a concurrent Fluent bundle built from a compile-time
//! catalog of `(locale-code, ftl-source)` pairs — the first entry is
//! the fallback that fills gaps in the negotiated locale. The process
//! locale is negotiated from `LANGUAGE` (a `:`-separated preference
//! list), then `LANG`. Unknown ids resolve to the id itself.

mod catalog;
#[cfg(feature = "gtk4")]
mod gtk;
mod l10n;
mod l10n_key;
mod loader;

#[cfg(feature = "gtk4")]
pub use gtk::LabelI18nExt;
#[cfg(feature = "gtk4")]
pub use gtk::SetLabelI18nExt;
#[cfg(feature = "gtk4")]
pub use gtk::WidgetI18nExt;
#[cfg(feature = "gtk4")]
pub use gtk::WithLabelI18nExt;
pub use l10n::L10n;
#[doc(hidden)]
pub use l10n_key::__fl_key;
pub use l10n_key::HasL10nKey;
pub use loader::L10nLoader;

pub use fluent_bundle::FluentArgs;
pub use unic_langid::LanguageIdentifier;
