use crate::SAMPLE_RATE;
use crate::hertz::Hertz;
use crate::wave::Wave;
use rodio::ChannelCount;
use rodio::SampleRate;
use rodio::Source;
use std::num::NonZero;
use std::time::Duration;

/// A decaying burst - a `frequency` wave of `length` that fades
/// out exponentially over `decay`, optionally delayed into the
/// stream and sliding its pitch down over the burst. The fallback
/// voice for cues whose sample is missing or whose toggle pick is
/// the synthesizer; chained via `rodio::Source::mix`.
pub struct Tone {
    /// Ticks emitted so far.
    tick: u32,
    /// Silence before the burst, in ticks.
    delay: u32,
    /// Burst length in ticks.
    len: u32,
    /// Oscillator frequency in Hertz.
    freq: f32,
    /// Exponential decay per tick - higher fades faster.
    decay: f32,
    /// The oscillator shape.
    wave: Wave,
    /// Pitch slide rate - the frequency decays `exp(-slide*t)`,
    /// `0.0` holds the pitch.
    slide: f32,
    /// Cycles accumulated - pitch slides bend the phase integral.
    cycles: f32,
}

impl Tone {
    /// A sine burst at `frequency` for `length` decaying over
    /// `decay`.
    pub fn new(frequency: Hertz, length: Duration, decay: Duration) -> Self {
        Self {
            tick: 0,
            delay: 0,
            len: (length.as_secs_f32() * SAMPLE_RATE as f32) as u32,
            freq: frequency.get(),
            decay: 1.0 / (decay.as_secs_f32() * SAMPLE_RATE as f32).max(1.0),
            wave: Wave::Sine,
            slide: 0.0,
            cycles: 0.0,
        }
    }

    /// A square-wave burst at `frequency` for the 8-bit voice -
    /// `slide` pulls the pitch down for the zap feel.
    pub fn chip(frequency: Hertz, length: Duration, decay: Duration, slide: f32) -> Self {
        Self {
            wave: Wave::Square,
            slide,
            ..Self::new(frequency, length, decay)
        }
    }

    /// Sets the pitch-slide rate - the frequency decays
    /// `exp(-slide*t)` over the burst, `0.0` holds the pitch.
    /// Works on both waves: sine slides are the deflate voice.
    pub fn sliding(mut self, slide: f32) -> Self {
        self.slide = slide;
        self
    }

    /// The same tone starting `delay` later - chime notes chain
    /// through this.
    pub fn delayed(mut self, delay: Duration) -> Self {
        self.delay = (delay.as_secs_f32() * SAMPLE_RATE as f32) as u32;
        self
    }
}

impl Iterator for Tone {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let t = self.tick;
        self.tick += 1;
        if t < self.delay || t >= self.delay + self.len {
            return (t < self.delay + self.len).then_some(0.0);
        }
        let phase = (t - self.delay) as f32 / SAMPLE_RATE as f32;
        let envelope = (-3.0 * (t - self.delay) as f32 * self.decay).exp();
        let instant_freq = self.freq * (-self.slide * phase).exp();
        self.cycles += instant_freq / SAMPLE_RATE as f32;
        let sample = match self.wave {
            Wave::Sine => (self.cycles * std::f32::consts::TAU).sin(),
            Wave::Square => {
                if self.cycles.fract() < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
        };
        Some(sample * envelope)
    }
}

impl Source for Tone {
    fn current_span_len(&self) -> Option<usize> {
        Some((self.delay + self.len).saturating_sub(self.tick) as usize)
    }

    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::new(1).unwrap_or(NonZero::<u16>::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::<u32>::new(SAMPLE_RATE).unwrap_or(NonZero::<u32>::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32((self.delay + self.len) as f32 / SAMPLE_RATE as f32))
    }
}
