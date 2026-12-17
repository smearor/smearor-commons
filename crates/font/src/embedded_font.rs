/// A named embedded font file - `name` is the on-disk file name a
/// consumer extracts to its font cache, `bytes` the font data.
/// Font-carrying crates (e.g. `metropolis`) expose `&[EmbeddedFont]`
/// tables for [`crate::install`]/[`crate::install_app`].
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedFont {
    /// The on-disk file name (e.g. `"Metropolis-Regular.otf"`).
    pub name: &'static str,
    /// The font file contents (`include_bytes!` form).
    pub bytes: &'static [u8],
}

/// A bundled set of [`EmbeddedFont`]s - the `&'static` table shape
/// font crates like `metropolis` hand out as constants. Derefs to
/// the underlying slice.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedFonts(&'static [EmbeddedFont]);

impl EmbeddedFonts {
    /// Wraps a static font table.
    pub const fn new(fonts: &'static [EmbeddedFont]) -> Self {
        Self(fonts)
    }
}

impl From<&'static [EmbeddedFont]> for EmbeddedFonts {
    fn from(fonts: &'static [EmbeddedFont]) -> Self {
        Self::new(fonts)
    }
}

impl std::ops::Deref for EmbeddedFonts {
    type Target = [EmbeddedFont];
    fn deref(&self) -> &Self::Target {
        self.0
    }
}
