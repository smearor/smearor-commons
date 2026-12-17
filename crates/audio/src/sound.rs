use crate::AudioSink;
use crate::Cue;
use crate::Gain;
use crate::Score;
use crate::Voice;
use crate::cue::ReadSeek;
use rodio::Decoder;
use rodio::Source;
use smearor_commons_noise::Splitmix64;
use std::cell::RefCell;
use std::fs::File;
use std::io::BufReader;
use std::io::Cursor;
use std::path::Path;
use std::str::from_utf8;
use tracing::warn;

/// The file extensions a [`Sound::load`] lookup tries, in
/// precedence order - authored `*.toml` specs beat decoded
/// samples, and any file in the assets dir beats the embedded
/// variant of the same name.
const EXTENSIONS: &[&str] = &["toml", "ogg", "wav", "flac", "mp3"];

/// A named sound effect - metadata plus the [`Voice`] that plays
/// it. Loaded through [`Sound::load`] (assets-dir file beats
/// `embedded` variant), played through [`Sound::play`] with a
/// call-time gain the game composes (hit strength × mode ×
/// settings volume).
pub struct Sound {
    /// The effect's display name - spec `name` or the file stem.
    name: String,
    /// What the effect voices - spec `description`, `None` for
    /// samples.
    description: Option<String>,
    /// Sample or score - what `play` emits.
    voice: Voice,
    /// Per-play `Param` sampler - `RefCell` because `play` is
    /// `&self` (players live in shared UI state).
    rng: RefCell<Splitmix64>,
}

impl Sound {
    /// Resolves `name` against the assets dir then the `embedded`
    /// table, trying `name.{toml,ogg,wav,flac,mp3}` in that order.
    /// `None` (and the caller's synthesized fallback) when nothing
    /// matches or everything fails to decode/parse.
    pub fn load(assets: Option<&Path>, name: &str, embedded: &[(&'static str, &'static [u8])]) -> Option<Self> {
        for extension in EXTENSIONS {
            let file = format!("{name}.{extension}");
            if let Some(voice) = assets.and_then(|dir| Self::load_file(&dir.join(&file), extension)) {
                return Some(Self::voiced(name, voice));
            }
        }
        for extension in EXTENSIONS {
            let file = format!("{name}.{extension}");
            if let Some(&(_, bytes)) = embedded.iter().find(|(n, _)| *n == file)
                && let Some(voice) = Self::load_embedded(bytes, &file, extension)
            {
                return Some(Self::voiced(name, voice));
            }
        }
        None
    }

    /// The display name - spec metadata or the file stem.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What the effect voices - spec metadata, `None` for samples.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The loaded voice - sample or score.
    pub fn voice(&self) -> &Voice {
        &self.voice
    }

    /// Plays the voice on `sink`'s stream at `gain` - samples get
    /// the gain straight, scores get it post-mix.
    pub fn play(&self, sink: &AudioSink, gain: Gain) {
        match &self.voice {
            Voice::Sample(cue) => sink.mixer().add(cue.clone().amplify(gain.get())),
            Voice::Score(score) => sink.mixer().add(score.chord(&mut self.rng.borrow_mut()).amplify(gain.get())),
        }
    }

    /// Wraps `voice` lifting spec metadata over the file-stem name.
    fn voiced(stem: &str, voice: Voice) -> Self {
        let (name, description) = match &voice {
            Voice::Score(score) => (score.name.clone().unwrap_or_else(|| stem.to_string()), score.description.clone()),
            Voice::Sample(_) => (stem.to_string(), None),
        };
        Self {
            name,
            description,
            voice,
            rng: RefCell::new(Splitmix64::random()),
        }
    }

    /// Decodes or parses an assets-dir `file` - `None` when it
    /// doesn't exist or fails.
    fn load_file(path: &Path, extension: &str) -> Option<Voice> {
        if !path.exists() {
            return None;
        }
        if extension == "toml" {
            return std::fs::read_to_string(path)
                .ok()
                .and_then(|source| Score::from_toml(&source, &path.display().to_string()))
                .map(Voice::Score);
        }
        match File::open(path)
            .ok()
            .and_then(|file| Decoder::new(Box::new(BufReader::new(file)) as Box<dyn ReadSeek>).ok())
        {
            Some(decoder) => Some(Voice::Sample(Cue::from_buffered(decoder.buffered()))),
            None => {
                warn!(path = %path.display(), "sound undecodable - trying embedded fallback");
                None
            }
        }
    }

    /// Decodes or parses an `embedded` blob.
    fn load_embedded(bytes: &'static [u8], file: &str, extension: &str) -> Option<Voice> {
        if extension == "toml" {
            return from_utf8(bytes).ok().and_then(|source| Score::from_toml(source, file)).map(Voice::Score);
        }
        Decoder::new(Box::new(Cursor::new(bytes)) as Box<dyn ReadSeek>)
            .map(|decoder| Voice::Sample(Cue::from_buffered(decoder.buffered())))
            .map_err(|error| warn!(%error, file, "embedded sound undecodable"))
            .ok()
    }
}
