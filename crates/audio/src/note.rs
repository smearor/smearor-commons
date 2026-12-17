use crate::Gain;
use crate::Hertz;
use crate::Param;
use crate::PitchFactor;
use crate::Tone;
use crate::Wave;
use serde::Deserialize;
use smearor_commons_noise::Splitmix64;
use std::time::Duration;

fn ms(millis: f64) -> Duration {
    Duration::from_secs_f64(millis / 1000.0)
}

/// One note of a [`crate::Score`] - the serialized twin of a
/// [`Tone`] constructor call, with `Param` ranges where a live
/// value can vary per play.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    /// The oscillator shape (`sine` | `square`) - default `sine`.
    #[serde(default)]
    pub wave: Wave,
    /// The pitch in Hertz - fixed or ranged.
    pub freq: Param,
    /// The burst length in milliseconds.
    pub length_ms: f64,
    /// The exponential fade-out window in milliseconds.
    pub decay_ms: f64,
    /// Silence before the note, in milliseconds - default `0`.
    #[serde(default)]
    pub delay_ms: f64,
    /// The pitch-slide rate (`exp(-slide*t)` over the burst) -
    /// default `0`.
    #[serde(default)]
    pub slide: Param,
    /// The note's level inside the mix - default `1.0`.
    #[serde(default = "full_gain")]
    pub gain: Gain,
}

impl Note {
    /// The synthesized voice for this play - `Param` ranges are
    /// sampled now and `transpose` scales the pitch (a game
    /// pitch-ladder like a ghost chain's `1.25^step`).
    pub fn tone(&self, rng: &mut Splitmix64, transpose: PitchFactor) -> Tone {
        let frequency = Hertz::new(self.freq.sample(rng) * transpose.get());
        let tone = match self.wave {
            Wave::Sine => Tone::new(frequency, ms(self.length_ms), ms(self.decay_ms)),
            Wave::Square => Tone::chip(frequency, ms(self.length_ms), ms(self.decay_ms), 0.0),
        };
        tone.sliding(self.slide.sample(rng)).delayed(ms(self.delay_ms))
    }
}

fn full_gain() -> Gain {
    Gain::ONE
}
