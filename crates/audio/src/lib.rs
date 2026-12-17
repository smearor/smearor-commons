//! Audio building blocks on [`rodio`].
//!
//! The `rodio` feature provides the shared pieces every table's
//! sound module ends up reimplementing:
//!
//! - [`AudioSink`] - the default mixer with the keep-alive [`Hum`]
//!   attached, so idle-suspend never swallows a cue's first seconds
//! - [`Tone`]/[`Wave`] - synthesized cue bursts (sine, square,
//!   decay, pitch slide, delay) as `rodio::Source`s
//! - [`Cue`]/[`load_cue`] - decoded-and-buffered cues with the
//!   `--assets` dir winning over the embedded sample table
//!
//! The `xmrs` feature adds tracker playback: [`ModSource`] adapts a
//! decoded `xmrs::Module` into an infinite `rodio::Source`, and
//! [`decode_module`] is the `Box::leak` decode that gives modules a
//! `'static` address. Game-specific bits - cue names, voice toggles,
//! track lists - stay with the consumer.

/// The synthesis rate every generated source renders at - plenty
/// for sub-kHz thocks and tracker playback alike.
#[cfg(any(feature = "rodio", feature = "xmrs"))]
pub(crate) const SAMPLE_RATE: u32 = 44_100;

#[cfg(feature = "toml")]
mod chord;
#[cfg(feature = "rodio")]
mod cue;
#[cfg(feature = "toml")]
mod gain;
#[cfg(feature = "rodio")]
mod hertz;
#[cfg(feature = "rodio")]
mod hum;
#[cfg(feature = "xmrs")]
mod mod_source;
#[cfg(feature = "xmrs")]
mod module;
#[cfg(feature = "toml")]
mod note;
#[cfg(feature = "toml")]
mod param;
#[cfg(feature = "toml")]
mod pitch_factor;
#[cfg(feature = "toml")]
mod score;
#[cfg(feature = "rodio")]
mod sink;
#[cfg(feature = "toml")]
mod sound;
#[cfg(feature = "rodio")]
mod tone;
#[cfg(feature = "toml")]
mod voice;
#[cfg(feature = "rodio")]
mod wave;

#[cfg(feature = "toml")]
pub use chord::Chord;
#[cfg(feature = "rodio")]
pub use cue::Cue;
#[cfg(feature = "toml")]
pub use gain::Gain;
#[cfg(feature = "rodio")]
pub use hertz::Hertz;
#[cfg(feature = "rodio")]
pub use hum::Hum;
#[cfg(feature = "xmrs")]
pub use mod_source::ModSource;
#[cfg(feature = "xmrs")]
pub use module::decode_module;
#[cfg(feature = "toml")]
pub use note::Note;
#[cfg(feature = "toml")]
pub use param::Param;
#[cfg(feature = "toml")]
pub use pitch_factor::PitchFactor;
#[cfg(feature = "toml")]
pub use score::Score;
#[cfg(feature = "rodio")]
pub use sink::AudioSink;
#[cfg(feature = "toml")]
pub use sound::Sound;
#[cfg(feature = "rodio")]
pub use tone::Tone;
#[cfg(feature = "toml")]
pub use voice::Voice;
#[cfg(feature = "rodio")]
pub use wave::Wave;
#[cfg(feature = "xmrs")]
pub use xmrs::core::module::Module;
