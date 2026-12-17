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
