/// The oscillator shape of a [`crate::Tone`] - `sine`/`square`
/// in spec files.
#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "toml", derive(serde::Deserialize))]
#[cfg_attr(feature = "toml", serde(rename_all = "lowercase"))]
pub enum Wave {
    /// Smooth sine - the synthesizer voice.
    #[default]
    Sine,
    /// 50% duty square - the 8-bit voice.
    Square,
}
