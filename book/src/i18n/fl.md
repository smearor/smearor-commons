# The `fl!` Macro

`fl!` is the call-site idiom — the same shape `i18n_embed_fl` made
familiar, expanded against [`L10nLoader`](../i18n/fl.md#l10nloader)
instead of a concrete loader type.

```rust
fl!(l10n(), "card-title")                     // plain message
fl!(l10n(), "match-won", color = name)        // FluentArgs built inline
fl!(l10n(), "match-won", args = Some(&args))  // prebuilt Option<&FluentArgs>
fl!(l10n(), "login", "hint")                  // message attribute
fl!(l10n(), "login", "hint", what = "pw")     // attribute + args
fl!(l10n(), if on { "input-touch" } else { "daemon-offline" })  // any expr id
```

The id position takes `impl HasL10nKey` — literals, `String`,
`format!`, and `l10n_key()` results all pass. Arg keys accept both
idents (`color = v`) and literals (`"user-name" = v`) since Fluent
variable names may contain `-`. One reserved pseudo-key: `args` in
first position forwards an `Option<&FluentArgs>`.

## `L10nLoader`

`fl!` does not call methods duck-typed — it dispatches through the
`L10nLoader` trait via UFCS, so a wrong loader fails with a proper
trait-bound error:

```rust
pub trait L10nLoader {
    fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String;
    fn message_attr_with(&self, id: &str, attr: &str, args: Option<&FluentArgs>) -> String;
    // message / message_args / message_attr / message_attr_args: provided
}
```

Implemented for `L10n` and, through blanket impls, for `&T`,
`Box<T>`, `Rc<T>`, `Arc<T>` — `fl!(shared_rc, ...)` works as-is.
Wrapper types (a crate-local `L10n` holding a commons one) implement
two delegation lines and every `fl!` site follows.

## What it does not do

Macro ergonomics apply: expansion error spans, and rustfmt will not
reflow `key = value` inside the call. The `args` pseudo-key means a
Fluent argument literally named `args` must go through `args =`.
Attribute lookup uses a second literal — the `id.attr` dotted-key
form does not exist.
