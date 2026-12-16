//! `L10n` - one negotiated Fluent bundle for an embedded catalog.

use fluent_bundle::FluentArgs;
use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use fluent_langneg::NegotiationStrategy;
use fluent_langneg::negotiate_languages;
use unic_langid::LanguageIdentifier;

/// Localization over a compile-time `(code, ftl-source)` catalog.
///
/// `for_locale` loads the locale's catalog entry, then the first
/// catalog entry as a non-overriding fallback - the fallback fills
/// gaps, it never replaces the locale's own translations. The bundle
/// is the `concurrent` variant, so a shared `&'static` or `Rc`/`Arc`
/// can serve lookups from any thread.
pub struct L10n {
    /// The active bundle - negotiated locale plus fallback resource.
    bundle: FluentBundle<FluentResource>,
}

impl L10n {
    /// Negotiates the UI language from the process environment
    /// (`LANGUAGE` preference list, then `LANG`) against `catalog`.
    /// `catalog`'s first entry is the fallback locale.
    pub fn system(catalog: &[(&'static str, &'static str)]) -> Self {
        let supported: Vec<LanguageIdentifier> = catalog.iter().filter_map(|(code, _)| code.parse().ok()).collect();
        let fallback = supported.first().cloned().unwrap_or_else(|| "en".parse().unwrap_or_default());
        let negotiated = negotiate_languages(&requested_locales(), &supported, Some(&fallback), NegotiationStrategy::Filtering);
        let locale = negotiated.first().map(|locale| (*locale).clone()).unwrap_or(fallback);
        Self::for_locale(catalog, locale)
    }

    /// A bundle for a concrete `locale`; `catalog`'s first entry
    /// fills the gaps the locale leaves.
    pub fn for_locale(catalog: &[(&'static str, &'static str)], locale: LanguageIdentifier) -> Self {
        let mut bundle = FluentBundle::new_concurrent(vec![locale.clone()]);
        let locale_code = locale.to_string();
        if let Some((_, text)) = catalog.iter().find(|(code, _)| *code == locale_code)
            && let Ok(resource) = FluentResource::try_new(text.to_string())
        {
            let _ = bundle.add_resource(resource);
        }
        // The fallback fills missing keys without overriding the
        // locale's own translations.
        if let Some((fallback_code, text)) = catalog.first()
            && *fallback_code != locale_code
            && let Ok(resource) = FluentResource::try_new(text.to_string())
        {
            let _ = bundle.add_resource(resource);
        }
        Self { bundle }
    }

    /// Enables or disables FSI/PDI bidi isolation marks around
    /// interpolated arguments. Disable for cairo text - the toy API
    /// draws U+2068/69 as "No Glyph" boxes.
    pub fn with_use_isolating(mut self, use_isolating: bool) -> Self {
        self.bundle.set_use_isolating(use_isolating);
        self
    }

    /// The localized message for `id`, or `id` itself as fallback.
    pub fn message(&self, id: &str) -> String {
        self.message_with(id, None)
    }

    /// The localized message for `id` with Fluent arguments, or
    /// `id` itself as fallback.
    pub fn message_args(&self, id: &str, args: &FluentArgs) -> String {
        self.message_with(id, Some(args))
    }

    /// The localized message for `id` with optional Fluent
    /// arguments, or `id` itself as fallback.
    pub fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
        let mut errors = Vec::new();
        self.bundle
            .get_message(id)
            .and_then(|message| message.value())
            .map(|pattern| self.bundle.format_pattern(pattern, args, &mut errors).into_owned())
            .unwrap_or_else(|| id.to_string())
    }

    /// The localized attribute `attr` of message `id`, or the
    /// `id.attr` key itself as fallback.
    pub fn message_attr(&self, id: &str, attr: &str) -> String {
        self.message_attr_with(id, attr, None)
    }

    /// The localized attribute `attr` of message `id` with Fluent
    /// arguments, or the `id.attr` key itself as fallback.
    pub fn message_attr_args(&self, id: &str, attr: &str, args: &FluentArgs) -> String {
        self.message_attr_with(id, attr, Some(args))
    }

    /// The localized attribute `attr` of message `id` with optional
    /// Fluent arguments, or the `id.attr` key itself as fallback.
    pub fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
        let mut errors = Vec::new();
        self.bundle
            .get_message(id)
            .and_then(|message| message.get_attribute(attr))
            .map(|attribute| self.bundle.format_pattern(attribute.value(), args, &mut errors).into_owned())
            .unwrap_or_else(|| format!("{id}.{attr}"))
    }
}

/// The requested locales: the `LANGUAGE` `:`-separated preference
/// list, else `LANG` (`.UTF-8` encodings and `@modifiers` stripped,
/// `_` normalized to `-`).
fn requested_locales() -> Vec<LanguageIdentifier> {
    if let Ok(language) = std::env::var("LANGUAGE") {
        let list: Vec<LanguageIdentifier> = language.split(':').filter_map(|code| code.trim().parse().ok()).collect();
        if !list.is_empty() {
            return list;
        }
    }
    if let Ok(lang) = std::env::var("LANG") {
        let code = lang.split(['.', '@']).next().unwrap_or(&lang).replace('_', "-");
        if let Ok(locale) = code.parse() {
            return vec![locale];
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A two-locale catalog: English first (fallback), German with
    /// one key deliberately missing.
    const CATALOG: &[(&str, &str)] = &[
        (
            "en",
            "hello = Hello\ngreeting = Hello { $name }\nonly-en = English only\nlogin = Login\n    .hint = Enter { $what }\n",
        ),
        ("de", "hello = Hallo\ngreeting = Hallo { $name }\nlogin = Anmelden\n    .hint = { $what } eingeben\n"),
    ];

    #[test]
    fn locale_messages_and_fallback_gaps() {
        let l10n = L10n::for_locale(CATALOG, "de".parse().unwrap_or_default());
        assert_eq!(l10n.message("hello"), "Hallo");
        // Missing in German - the English fallback fills the gap.
        assert_eq!(l10n.message("only-en"), "English only");
        assert_eq!(l10n.message("unknown-id"), "unknown-id");
    }

    #[test]
    fn arguments_interpolate_and_isolation_can_be_off() {
        let mut args = FluentArgs::new();
        args.set("name", "Welt");
        let l10n = L10n::for_locale(CATALOG, "de".parse().unwrap_or_default());
        assert_eq!(l10n.message_args("greeting", &args), "Hallo \u{2068}Welt\u{2069}");
        let l10n = l10n.with_use_isolating(false);
        assert_eq!(l10n.message_args("greeting", &args), "Hallo Welt");
    }

    #[test]
    fn attributes_resolve_and_fall_back() {
        let l10n = L10n::for_locale(CATALOG, "de".parse().unwrap_or_default());
        assert_eq!(l10n.message_attr("login", "hint"), "\u{2068}{$what}\u{2069} eingeben");
        let mut args = FluentArgs::new();
        args.set("what", "Passwort");
        assert_eq!(l10n.message_attr_args("login", "hint", &args), "\u{2068}Passwort\u{2069} eingeben");
        // Missing attribute/id degrades to the dotted key.
        assert_eq!(l10n.message_attr("login", "no-attr"), "login.no-attr");
        assert_eq!(l10n.message_attr("no-id", "hint"), "no-id.hint");
    }

    #[test]
    fn unknown_locale_gets_fallback_only() {
        let l10n = L10n::for_locale(CATALOG, "fr".parse().unwrap_or_default());
        assert_eq!(l10n.message("hello"), "Hello");
    }
}
