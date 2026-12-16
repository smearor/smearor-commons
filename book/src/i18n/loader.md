# Loader & Catalog

`L10n` wraps a concurrent `FluentBundle` and answers the one
question every UI string asks: **what is the localized text for this
message id?**

```rust
let l10n = L10n::system(CATALOG);
l10n.message("card-title");                       // plain id
l10n.message_args("match-won", &args);            // with FluentArgs
l10n.message_with("match-won", Some(&args));      // optional args
l10n.message_attr("login", "hint");               // id.attr attribute
```

Missing ids degrade to the id string itself (attributes to
`id.attr`) — a silent gap beats a crash on a touchscreen table.

## Loading

- `L10n::system(catalog)` — negotiates the locale via
  `fluent-langneg` against `LANGUAGE`, then `LANG`
- `L10n::for_locale(catalog, locale)` — pins one locale; the first
  catalog entry stays as a *non-overriding* fallback (English fills
  gaps but never shadows a translation — overriding semantics would
  invert that silently)
- `with_use_isolating(false)` — drops the FSI/PDI marks around
  interpolated args. cairo has no glyphs for U+2068/2069 and renders
  them as "No Glyph" boxes; every renderer drawing text through
  cairo needs this. Pango/GTK handles the marks fine.

## `l10n_catalog!`

The remaining per-crate boilerplate — the embedded resources, the
process-wide `OnceLock`, the accessor — is identical everywhere, so
the macro emits it:

```rust
smearor_commons_i18n::l10n_catalog! {
    isolating: false,                                  // cairo consumers
    ("en", include_str!("../i18n/en/main.ftl")),
    ("de", include_str!("../i18n/de/main.ftl")),
}
// → const CATALOG, static L10N: OnceLock<L10n>, pub(crate) fn l10n()
```

Variants: `keyed` emits `pub fn l10n(key) -> String` (yatzy's free-fn
shape), `loader` emits `pub fn language_loader()` for the
`i18n-embed`-style accessor name. `include_str!` stays an argument,
so paths resolve relative to the calling file.

A macro rather than an upstream function, because the `OnceLock`
must be *per consumer*: a shared upstream singleton would make two
catalogs collide (e.g. a host crate embedding a guest's catalog
alongside its own).
