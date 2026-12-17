use crate::hum::Hum;
use rodio::DeviceSinkBuilder;
use rodio::MixerDeviceSink;
use rodio::Player;
use rodio::mixer::Mixer;
use tracing::warn;

/// The app's default audio sink with the keep-alive [`Hum`]
/// attached - one always-open stream every cue and track queues
/// onto, so bursts never drop a cue and idle-suspend never eats
/// the first seconds.
///
/// `None` from [`AudioSink::open`] means no output device - the
/// game logs the miss once and stays silent.
pub struct AudioSink {
    /// The device sink - `mixer()` is what sources queue onto.
    sink: MixerDeviceSink,
    /// The keep-alive player - held, not detached, so it outlives
    /// the construction scope.
    _keep_alive: Player,
}

impl AudioSink {
    /// Opens the default sink and attaches the keep-alive hum.
    /// `None` when there is no output device.
    pub fn open() -> Option<Self> {
        match DeviceSinkBuilder::open_default_sink() {
            Ok(sink) => {
                let keep_alive = Player::connect_new(sink.mixer());
                keep_alive.append(Hum::new());
                Some(Self { sink, _keep_alive: keep_alive })
            }
            Err(error) => {
                warn!(%error, "no audio device - sound cues stay silent");
                None
            }
        }
    }

    /// The shared mixer - `add` queues sources onto the stream.
    pub fn mixer(&self) -> &Mixer {
        self.sink.mixer()
    }
}
