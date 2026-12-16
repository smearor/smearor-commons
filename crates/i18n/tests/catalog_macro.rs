//! The `l10n_catalog!` macro emits the per-crate module boilerplate:
//! `CATALOG`, the `L10N` singleton and the `l10n()` accessor.

use smearor_commons_i18n::L10n;

smearor_commons_i18n::l10n_catalog! {
    ("en", include_str!("fixtures/en.ftl")),
    ("de", include_str!("fixtures/de.ftl")),
}

/// `include_str!` inside the invocation resolves relative to this
/// file, and the emitted `CATALOG` feeds `L10n` directly.
#[test]
fn emitted_catalog_builds_bundles() {
    let l10n = L10n::for_locale(CATALOG, "de".parse().unwrap_or_default());
    assert_eq!(l10n.message("hello"), "Hallo");
}

/// The emitted accessor serves a negotiated singleton.
#[test]
fn l10n_accessor_resolves() {
    assert_ne!(l10n().message("hello"), "hello");
}

mod keyed {
    smearor_commons_i18n::l10n_catalog! {
        keyed,
        ("en", include_str!("fixtures/en.ftl")),
        ("de", include_str!("fixtures/de.ftl")),
    }

    #[test]
    fn keyed_fn_serves_messages() {
        assert_ne!(super::keyed::l10n("hello"), "hello");
        assert_eq!(super::keyed::l10n("no-such"), "no-such");
    }
}

mod fl {
    use smearor_commons_i18n::FluentArgs;
    use smearor_commons_i18n::L10n;
    use smearor_commons_i18n::fl;

    fn de() -> L10n {
        L10n::for_locale(&[("en", "hello = Hello\nbye = Bye { $name }"), ("de", "hello = Hallo")], "de".parse().unwrap_or_default())
    }

    #[test]
    fn plain_and_arg_messages() {
        let l10n = de();
        assert_eq!(fl!(&l10n, "hello"), "Hallo");
        assert_eq!(fl!(&l10n, "bye", name = "Welt"), "Bye \u{2068}Welt\u{2069}");
    }

    /// `args =` forwards an `Option<&FluentArgs>` to `message_with`.
    #[test]
    fn prebuilt_and_optional_args() {
        let l10n = de();
        let mut built = FluentArgs::new();
        built.set("name", "Du");
        assert_eq!(fl!(&l10n, "bye", args = Some(&built)), "Bye \u{2068}Du\u{2069}");
        assert_eq!(fl!(&l10n, "bye", args = None), "Bye \u{2068}{$name}\u{2069}");
    }
}

mod fl_dynamic {
    use smearor_commons_i18n::L10n;
    use smearor_commons_i18n::fl;

    #[test]
    fn runtime_computed_ids_work() {
        let l10n = L10n::for_locale(&[("en", "player-yellow = Yellow\nhello = Hello")], "en".parse().unwrap_or_default());
        let color = "yellow";
        assert_eq!(fl!(&l10n, &format!("player-{color}")), "Yellow");
        let key = String::from("hello");
        assert_eq!(fl!(&l10n, &key), "Hello");
    }
}

mod fl_attr {
    use smearor_commons_i18n::FluentArgs;
    use smearor_commons_i18n::L10n;
    use smearor_commons_i18n::fl;

    const CATALOG: &[(&str, &str)] = &[("en", "login = Login\n    .hint = Enter { $what }")];

    #[test]
    fn attribute_lookups() {
        let l10n = L10n::for_locale(CATALOG, "en".parse().unwrap_or_default());
        assert_eq!(fl!(&l10n, "login", "hint", what = "pw"), "Enter \u{2068}pw\u{2069}");
        assert_eq!(fl!(&l10n, "login", "hint"), "Enter \u{2068}{$what}\u{2069}");
        let mut built = FluentArgs::new();
        built.set("what", "pw");
        assert_eq!(fl!(&l10n, "login", "hint", args = Some(&built)), "Enter \u{2068}pw\u{2069}");
        // Missing attribute echoes the dotted key.
        assert_eq!(fl!(&l10n, "login", "missing"), "login.missing");
    }
}

mod fl_literal_keys {
    use smearor_commons_i18n::L10n;
    use smearor_commons_i18n::fl;

    #[test]
    fn hyphenated_and_mixed_keys() {
        // Fluent variable names may contain hyphens - only the
        // string-literal key form can express them.
        let l10n = L10n::for_locale(&[("en", "msg = { $user-name } { $score }")], "en".parse().unwrap_or_default());
        assert_eq!(fl!(&l10n, "msg", "user-name" = "Bob", score = 7), "\u{2068}Bob\u{2069} \u{2068}7\u{2069}");
    }
}

mod fl_loader_trait {
    use smearor_commons_i18n::FluentArgs;
    use smearor_commons_i18n::L10n;
    use smearor_commons_i18n::L10nLoader;
    use smearor_commons_i18n::fl;
    use std::rc::Rc;

    /// A consumer wrapper (like chess's `L10n`) gains `fl!` support
    /// by implementing the two required `L10nLoader` methods.
    struct AppL10n(L10n);

    impl L10nLoader for AppL10n {
        fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
            self.0.message_with(id, args)
        }

        fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String {
            self.0.message_attr_with(id, attr, args)
        }
    }

    #[test]
    fn fl_works_on_wrappers_and_smart_pointers() {
        let l10n = L10n::for_locale(&[("en", "hello = Hello { $name }")], "en".parse().unwrap_or_default());
        let app = AppL10n(l10n);
        assert_eq!(fl!(&app, "hello", name = "Welt"), "Hello \u{2068}Welt\u{2069}");
        let shared = Rc::new(app);
        assert_eq!(fl!(shared, "hello"), "Hello \u{2068}{$name}\u{2069}");
    }
}

/// `l10n_keys!` emits the enum and its `HasL10nKey` impl.
mod l10n_keys {
    use smearor_commons_i18n::HasL10nKey;

    smearor_commons_i18n::l10n_keys! {
        /// Test keys.
        pub enum Key {
            CardTitle = "card-title",
            MatchWon = "match-won",
        }
    }

    #[test]
    fn variants_resolve_to_their_keys() {
        assert_eq!(Key::CardTitle.l10n_key(), "card-title");
        assert_eq!(Key::MatchWon.l10n_key(), "match-won");
    }
}
