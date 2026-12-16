//! GTK conveniences over [`L10nLoader`]: extension traits adding
//! localized widget constructors (`Button::with_label_i18n`,
//! `Label::new_i18n`) and setters (`set_tooltip_i18n`).

use crate::HasL10nKey;
use crate::L10nLoader;
use gtk4::prelude::*;

/// `with_label_i18n` - `with_label` with a localized label,
/// implemented for the widgets exposing a label property.
pub trait WithLabelI18nExt: Sized {
    /// `with_label` with the localized message for `id`.
    fn with_label_i18n(loader: impl L10nLoader, id: impl HasL10nKey) -> Self;
}

impl WithLabelI18nExt for gtk4::Button {
    fn with_label_i18n(loader: impl L10nLoader, id: impl HasL10nKey) -> Self {
        Self::with_label(&loader.message(id.l10n_key()))
    }
}

impl WithLabelI18nExt for gtk4::ToggleButton {
    fn with_label_i18n(loader: impl L10nLoader, id: impl HasL10nKey) -> Self {
        Self::with_label(&loader.message(id.l10n_key()))
    }
}

impl WithLabelI18nExt for gtk4::CheckButton {
    fn with_label_i18n(loader: impl L10nLoader, id: impl HasL10nKey) -> Self {
        Self::with_label(&loader.message(id.l10n_key()))
    }
}

/// `set_label_i18n` - `set_label` with a localized label,
/// implemented for the widgets exposing a `label` property.
pub trait SetLabelI18nExt {
    /// `set_label` with the localized message for `id`.
    fn set_label_i18n(&self, loader: impl L10nLoader, id: impl HasL10nKey);
}

macro_rules! set_label_i18n {
    ($($widget:ty),+) => {
        $(impl SetLabelI18nExt for $widget {
            fn set_label_i18n(&self, loader: impl L10nLoader, id: impl HasL10nKey) {
                self.set_label(&loader.message(id.l10n_key()));
            }
        })+
    };
}

set_label_i18n!(gtk4::Button, gtk4::ToggleButton, gtk4::MenuButton, gtk4::Label);

impl SetLabelI18nExt for gtk4::CheckButton {
    fn set_label_i18n(&self, loader: impl L10nLoader, id: impl HasL10nKey) {
        self.set_label(Some(&loader.message(id.l10n_key())));
    }
}

/// `new_i18n` / `set_text_i18n` - `Label`'s text entry points with
/// localized strings.
pub trait LabelI18nExt: Sized {
    /// `new` with the localized message for `id`.
    fn new_i18n(loader: impl L10nLoader, id: impl HasL10nKey) -> Self;

    /// `set_text` with the localized message for `id`.
    fn set_text_i18n(&self, loader: impl L10nLoader, id: impl HasL10nKey);
}

impl LabelI18nExt for gtk4::Label {
    fn new_i18n(loader: impl L10nLoader, id: impl HasL10nKey) -> Self {
        Self::new(Some(&loader.message(id.l10n_key())))
    }

    fn set_text_i18n(&self, loader: impl L10nLoader, id: impl HasL10nKey) {
        self.set_text(&loader.message(id.l10n_key()));
    }
}

/// `set_tooltip_i18n` - `set_tooltip_text` with a localized string,
/// available on every widget.
pub trait WidgetI18nExt {
    /// `set_tooltip_text` with the localized message for `id`.
    fn set_tooltip_i18n(&self, loader: impl L10nLoader, id: impl HasL10nKey);
}

impl<W: IsA<gtk4::Widget>> WidgetI18nExt for W {
    fn set_tooltip_i18n(&self, loader: impl L10nLoader, id: impl HasL10nKey) {
        self.set_tooltip_text(Some(&loader.message(id.l10n_key())));
    }
}
