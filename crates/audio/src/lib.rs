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

#[cfg(feature = "rodio")]
mod cue;
#[cfg(feature = "rodio")]
mod hertz;
#[cfg(feature = "rodio")]
mod hum;
#[cfg(feature = "xmrs")]
mod mod_source;
#[cfg(feature = "xmrs")]
mod module;
#[cfg(feature = "rodio")]
mod sink;
#[cfg(feature = "rodio")]
mod tone;
#[cfg(feature = "rodio")]
mod wave;

#[cfg(feature = "rodio")]
pub use cue::Cue;
#[cfg(feature = "rodio")]
pub use hertz::Hertz;
#[cfg(feature = "rodio")]
pub use hum::Hum;
#[cfg(feature = "xmrs")]
pub use mod_source::ModSource;
#[cfg(feature = "xmrs")]
pub use module::decode_module;
#[cfg(feature = "rodio")]
pub use sink::AudioSink;
#[cfg(feature = "rodio")]
pub use tone::Tone;
#[cfg(feature = "rodio")]
pub use wave::Wave;
#[cfg(feature = "xmrs")]
pub use xmrs::core::module::Module;
