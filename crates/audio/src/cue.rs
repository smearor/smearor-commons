use rodio::ChannelCount;
use rodio::Decoder;
use rodio::SampleRate;
use rodio::Source;
use rodio::source::Buffered;
use std::fs::File;
use std::io::BufReader;
use std::io::Cursor;
use std::io::Read;
use std::io::Seek;
use std::path::Path;
use std::time::Duration;
use tracing::warn;

/// A decoded cue, buffered for cheap replays - cloning reuses the
/// decoded samples.
#[derive(Clone)]
pub struct Cue(Buffered<Decoder<Box<dyn ReadSeek>>>);

impl Cue {
    /// Wraps an already-buffered decoder - `Sound`'s lookup shares
    /// the same decode path.
    pub(crate) fn from_buffered(buffered: Buffered<Decoder<Box<dyn ReadSeek>>>) -> Self {
        Self(buffered)
    }

    /// Decodes `assets/name` - the file wins over the `embedded`
    /// sample of the same name; missing files yield `None`, so
    /// the caller falls back to a synthesized voice.
    pub fn load(assets: Option<&Path>, name: &str, embedded: &[(&'static str, &'static [u8])]) -> Option<Self> {
        if let Some(path) = assets.map(|dir| dir.join(name))
            && path.exists()
        {
            match File::open(&path)
                .ok()
                .and_then(|file| Decoder::new(Box::new(BufReader::new(file)) as Box<dyn ReadSeek>).ok())
            {
                Some(decoder) => return Some(Self(decoder.buffered())),
                None => warn!(path = %path.display(), "sound cue undecodable - embedded fallback"),
            }
        }
        embedded.iter().find(|(n, _)| *n == name).and_then(|&(_, bytes)| {
            Decoder::new(Box::new(Cursor::new(bytes)) as Box<dyn ReadSeek>)
                .map(|decoder| Self(decoder.buffered()))
                .map_err(|error| warn!(%error, name, "embedded sound cue undecodable"))
                .ok()
        })
    }
}

impl Iterator for Cue {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

impl Source for Cue {
    fn current_span_len(&self) -> Option<usize> {
        self.0.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.0.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.0.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.0.total_duration()
    }
}

/// Anything `Read + Seek` - the embedded `&'static [u8]` cursor
/// and the asset-dir file reader share the decoder type through
/// this trait object.
pub(crate) trait ReadSeek: Read + Seek + Send + Sync + 'static {}
impl<T: Read + Seek + Send + Sync + 'static> ReadSeek for T {}
