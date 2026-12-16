# Message Keys

Stringly-typed message ids work but invite two failure modes: a typo
silently falls back to the raw key, and a domain enum's "which label
am I" mapping re-invents itself per crate. `HasL10nKey` is the shared
convention for both.

```rust
pub trait HasL10nKey {
    fn l10n_key(&self) -> &str;
}
```

Implemented for `str`, `String`, `&T` — so `fl!` and every
`*_i18n` extension accept `impl HasL10nKey` and literals keep
working alongside typed keys:

```rust
fl!(l10n(), "card-title");               // literal
fl!(l10n(), accent_color.l10n_key());    // domain enum impl
button.set_label_i18n(l10n(), Labels::ScreenshotSaved);  // key enum
```

## Domain impls

A domain enum that names its own key implements the trait where the
enum lives — the match is domain knowledge, the trait is the socket:

```rust
impl HasL10nKey for AccentColor {
    fn l10n_key(&self) -> &str {
        match self {
            Self::CelestialBlue => "color-celestial-blue",
            // ...
        }
    }
}
```

## `l10n_keys!`

For the flat "every UI literal" enum — the menu labels, tab titles,
tooltips — the enum plus its `HasL10nKey` impl is pure boilerplate.
`l10n_keys!` declares both from a single `Variant = "key"` table,
including generated variant docs:

```rust
smearor_commons_i18n::l10n_keys! {
    /// The i18n message keys of the UI strings (see `i18n/en/main.ftl`).
    pub(crate) enum Labels {
        CardTitle = "card-title",
        NewMatch = "new-match",
    }
}
```

Each key appears exactly once — the variant *is* the documentation
of which message it resolves. A wrong key then fails at compile
time (unknown variant) instead of render time (untranslated label).
