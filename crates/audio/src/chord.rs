use crate::SAMPLE_RATE;
use crate::Tone;
use rodio::ChannelCount;
use rodio::SampleRate;
use rodio::Source;
use rodio::source::Amplify;
use std::num::NonZero;
use std::time::Duration;

/// A [`crate::Score`]'s runtime voice - its notes summed into one
/// source. Built per play (fresh [`Tone`]s, freshly sampled
/// `Param`s); ends when the last delayed note does.
pub struct Chord {
    /// The gain-scaled notes playing in parallel.
    notes: Vec<Amplify<Tone>>,
}

impl Chord {
    /// Bundles `notes` into one summed source.
    pub fn new(notes: Vec<Amplify<Tone>>) -> Self {
        Self { notes }
    }
}

impl Iterator for Chord {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let mut sum = 0.0;
        let mut active = false;
        for note in &mut self.notes {
            if let Some(sample) = note.next() {
                sum += sample;
                active = true;
            }
        }
        active.then_some(sum)
    }
}

impl Source for Chord {
    fn current_span_len(&self) -> Option<usize> {
        self.notes.iter().filter_map(|note| note.current_span_len()).max()
    }

    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::new(1).unwrap_or(NonZero::<u16>::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::<u32>::new(SAMPLE_RATE).unwrap_or(NonZero::<u32>::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        self.notes.iter().filter_map(|note| note.total_duration()).reduce(Duration::max)
    }
}
