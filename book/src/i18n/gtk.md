# GTK Widgets

Behind the `gtk4` feature, extension traits give the dominant
call-shapes a localized twin — the widget type stays explicit at the
call site and the `Some(&...)`/`&` wrapping disappears.

```toml
smearor-commons-i18n = { workspace = true, features = ["gtk4"] }
```

| GTK | i18n variant | Trait |
|---|---|---|
| `Button/ToggleButton/CheckButton::with_label` | `with_label_i18n` | `WithLabelI18nExt` |
| `set_label` (5 widget types) | `set_label_i18n` | `SetLabelI18nExt` |
| `Label::new` / `set_text` | `new_i18n` / `set_text_i18n` | `LabelI18nExt` |
| `set_tooltip_text` (every widget) | `set_tooltip_i18n` | `WidgetI18nExt` |

```rust
let restart = Label::new_i18n(l10n(), "display-restart-hint");
let drag = ToggleButton::with_label_i18n(l10n(), "move-drag");
button.set_label_i18n(l10n(), if saved { "screenshot-saved" } else { "screenshot-failed" });
button.set_tooltip_i18n(l10n(), "card-title");
```

Every method takes `loader: impl L10nLoader` and `id: impl HasL10nKey`
— `l10n()`, `Rc<L10n>`, and wrappers pass as loader; literals,
`String`, and typed key enums pass as id.

Covered are the text entry points that repeat dozens of times per
UI. What stays in `fl!` territory: interpolated args
(`fl!(l10n(), "match-won", color = ...)`), struct fields like
`title: Some(...)`, and text that is not a widget label at all.
