use crate::Cue;
use crate::Score;

/// What a [`crate::Sound`] plays - a decoded sample or a
/// synthesized score. A `name.ogg` (etc.) in the lookup wins
/// over `name.toml` only when no spec exists; embedded variants
/// of either kind fill the gap.
pub enum Voice {
    /// A buffered sample - `*.ogg`/`*.wav`/`*.flac`/`*.mp3`.
    Sample(Cue),
    /// A synthesized note sequence - `*.toml`.
    Score(Score),
}
