//! The [`IconInput`] enum — how an icon button's glyph is addressed.

/// The glyph source for an [`IconButton`](crate::IconButton): a
/// font-registered name resolved through the consumer's resolver, or
/// a raw Unicode codepoint for fonts where the consumer already
/// knows the slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconInput<'a> {
    /// Icon name resolved through the spec's `resolve` function —
    /// unresolvable names draw the backend's placeholder.
    Named(&'a str),
    /// A direct Unicode codepoint in the icon font.
    Codepoint(char),
}

/// Borrowed name → codepoint resolver for [`IconInput::Named`]
/// specs — the consumer-side registry lookup.
pub type IconResolver<'a> = dyn Fn(&str) -> Option<char> + 'a;
