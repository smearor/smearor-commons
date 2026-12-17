/// The oscillator shape of a [`crate::Tone`].
#[derive(Clone, Copy)]
pub enum Wave {
    /// Smooth sine - the synthesizer voice.
    Sine,
    /// 50% duty square - the 8-bit voice.
    Square,
}
