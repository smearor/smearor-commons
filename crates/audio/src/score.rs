use crate::Chord;
use crate::Note;
use rodio::Source;
use serde::Deserialize;
use smearor_commons_noise::Splitmix64;

/// A synthesized sound score - the `*.toml` spec twin of a
/// `Tone`-mix chain: a list of [`Note`]s rendered in parallel,
/// each possibly `delay_ms`-shifted and `Param`-ranged.
///
/// ```toml
/// name = "check"
/// description = "The opponent's king is in check - double ping"
/// gain = 0.5
/// [[notes]]
/// wave = "sine"
/// freq = 880.0
/// length_ms = 55
/// decay_ms = 45
/// [[notes]]
/// wave = "sine"
/// freq = 880.0
/// length_ms = 55
/// decay_ms = 45
/// delay_ms = 110
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Score {
    /// The effect's display name - defaults to the file stem.
    pub name: Option<String>,
    /// What the effect voices - shown in a future settings list.
    pub description: Option<String>,
    /// The whole score's level - default `1.0`.
    #[serde(default = "full_gain")]
    pub gain: f32,
    /// The notes played in parallel.
    pub notes: Vec<Note>,
}

impl Score {
    /// Parses a spec - `None` (plus a warning) on malformed TOML.
    pub fn from_toml(source: &str, label: &str) -> Option<Self> {
        match toml::from_str(source) {
            Ok(score) => Some(score),
            Err(error) => {
                tracing::warn!(%error, label, "sound spec malformed - effect stays silent");
                None
            }
        }
    }

    /// The playable source for this play - notes rendered with
    /// freshly sampled `Param`s, each carrying its folded gain.
    pub fn chord(&self, rng: &mut Splitmix64) -> Chord {
        Chord::new(self.notes.iter().map(|note| note.tone(rng).amplify(note.gain * self.gain)).collect())
    }
}

fn full_gain() -> f32 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = r#"
        name = "check"
        description = "double ping"
        gain = 0.5
        [[notes]]
        wave = "sine"
        freq = 880.0
        length_ms = 55
        decay_ms = 45
        [[notes]]
        wave = "sine"
        freq = { min = 870.0, max = 890.0 }
        length_ms = 55
        decay_ms = 45
        delay_ms = 110
    "#;

    #[test]
    fn spec_parses_metadata_and_notes() {
        let score = Score::from_toml(SPEC, "test").expect("valid spec parses");
        assert_eq!(score.name.as_deref(), Some("check"));
        assert_eq!(score.gain, 0.5);
        assert_eq!(score.notes.len(), 2);
        assert_eq!(score.notes[1].delay_ms, 110.0);
    }

    #[test]
    fn malformed_spec_warns_and_yields_none() {
        assert!(Score::from_toml("[[notes]] freq = ", "test").is_none());
    }

    #[test]
    fn chord_produces_samples_and_ends() {
        let score = Score::from_toml(SPEC, "test").expect("valid spec parses");
        let mut rng = Splitmix64::random();
        let mut chord = score.chord(&mut rng);
        assert!(chord.by_ref().take(100).any(|s| s != 0.0), "score produces sound");
        chord.by_ref().count();
        assert!(chord.next().is_none(), "score terminates after the last delayed note");
    }
}
