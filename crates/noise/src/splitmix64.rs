//! `Splitmix64` - a deterministic pseudo-random number generator.
//!
//! The Weyl-sequence advance plus the Stafford-mix13 finalizer per
//! draw (Vigna 2015, the `seed.rs` mixing rounds turned into a
//! stream). Deterministic: the same [`Seed`] always replays the
//! same stream - on every platform and across dependency updates,
//! which is exactly the guarantee `StdRng`-style generators refuse
//! to give.
//!
//! Pure std, no dependencies, `no_std`-ready.

use crate::Seed;
use serde::Deserialize;
use serde::Serialize;
use std::ops::Bound;
use std::ops::Range;
use std::ops::RangeBounds;

/// The Weyl increment - the golden-ratio gamma of the reference
/// implementation, the same constant [`Seed::random`] mixes in.
const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// A splitmix64 generator - the stateful counterpart of [`Seed`]:
/// `Seed` is the *seed* vocabulary, `Splitmix64` is the *stream*.
///
/// The state serializes as a plain number (`serde(transparent)`),
/// so saved games and replay snapshots persist the generator
/// verbatim and resume mid-stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Splitmix64(u64);

impl Splitmix64 {
    /// A generator seeded by `seed` - the deterministic
    /// constructor for tests, saved games and replays.
    pub fn new(seed: Seed) -> Self {
        Self(seed.0)
    }

    /// A nondeterministically seeded generator - `Seed::random()`.
    pub fn random() -> Self {
        Self::new(Seed::random())
    }

    /// The next `u64` in the stream: the Weyl advance, then the
    /// Stafford-mix13 finalizer rounds.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(GAMMA);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// The next `f64` in `[0, 1)` - the `>> 11 / 2^53`
    /// normalization [`Seed::as_f64`] also uses.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The next `bool` - the top bit of `next_u64`.
    pub fn next_bool(&mut self) -> bool {
        self.next_u64() >> 63 == 1
    }

    /// The next `f64` inside `range`, uniformly scaled from
    /// `next_f64` - the start bound is included, the end bound
    /// excluded, matching `next_f64`'s own `[0, 1)` shape.
    /// Unbounded ends read as `0.0`/`1.0`.
    pub fn next_f64_in(&mut self, range: impl RangeBounds<f64>) -> f64 {
        let lo = match range.start_bound() {
            Bound::Included(v) | Bound::Excluded(v) => *v,
            Bound::Unbounded => 0.0,
        };
        let hi = match range.end_bound() {
            Bound::Included(v) | Bound::Excluded(v) => *v,
            Bound::Unbounded => 1.0,
        };
        lo + self.next_f64() * (hi - lo)
    }

    /// The next `u64` inside `range` - rejection sampling, so the
    /// draw is unbiased. An empty or single-value range yields
    /// `range.start`.
    pub fn next_range(&mut self, range: Range<u64>) -> u64 {
        let span = range.end.wrapping_sub(range.start);
        if span == 0 {
            return range.start;
        }
        // Draw until below the largest multiple of `span` - the
        // modulo of a drawn value below `bound` is uniform.
        let bound = u64::MAX - u64::MAX % span;
        loop {
            let value = self.next_u64();
            if value < bound {
                return range.start.wrapping_add(value % span);
            }
        }
    }

    /// A decorrelated child generator seeded from this stream -
    /// the `split()` of the reference implementation. A per-entity
    /// generator (a bot, an encounter, a run) never shares the
    /// parent's sequence.
    pub fn split(&mut self) -> Self {
        Self(self.next_u64())
    }

    /// The generator's state as a [`Seed`] - replay snapshots
    /// persist and restore this.
    pub fn state(&self) -> Seed {
        Seed(self.0)
    }
}

impl From<Seed> for Splitmix64 {
    /// Seeding as a conversion - reads the same as
    /// [`Splitmix64::new`].
    fn from(seed: Seed) -> Self {
        Self::new(seed)
    }
}

impl From<&Splitmix64> for Seed {
    /// The generator's state as a seed - the borrowing counterpart
    /// of [`Splitmix64::state`].
    fn from(generator: &Splitmix64) -> Self {
        generator.state()
    }
}

impl Iterator for Splitmix64 {
    type Item = u64;

    /// The stream as an iterator - infinite, so `next` always
    /// yields `Some`.
    fn next(&mut self) -> Option<u64> {
        Some(self.next_u64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_zero_matches_the_reference_stream() {
        // The published splitmix64 vector for seed 0.
        let expected = [
            0xE220_A839_7B1D_CDAF,
            0x6E78_9E6A_A1B9_65F4,
            0x06C4_5D18_8009_454F,
            0xF88B_B8A8_724C_81EC,
            0x1B39_896A_51A8_749B,
        ];
        let mut rng = Splitmix64::new(Seed(0));
        for want in expected {
            assert_eq!(rng.next_u64(), want);
        }
    }

    #[test]
    fn same_seed_replays_the_same_stream() {
        let mut a = Splitmix64::new(Seed(42));
        let mut b = Splitmix64::new(Seed(42));
        for _ in 0..16 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let mut a = Splitmix64::new(Seed(1));
        let mut b = Splitmix64::new(Seed(2));
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn next_f64_stays_in_the_unit_range() {
        let mut rng = Splitmix64::new(Seed(1));
        for _ in 0..256 {
            let value = rng.next_f64();
            assert!((0.0..1.0).contains(&value));
        }
    }

    #[test]
    fn next_f64_in_stays_in_bounds() {
        let mut rng = Splitmix64::new(Seed(7));
        for _ in 0..512 {
            let value = rng.next_f64_in(-2.5..=3.5);
            assert!((-2.5..3.5).contains(&value));
        }
    }

    #[test]
    fn next_range_stays_in_bounds() {
        let mut rng = Splitmix64::new(Seed(7));
        for _ in 0..512 {
            let value = rng.next_range(3..17);
            assert!((3..17).contains(&value));
        }
    }

    #[test]
    fn next_range_with_an_empty_range_yields_start() {
        let mut rng = Splitmix64::new(Seed(7));
        assert_eq!(rng.next_range(9..9), 9);
    }

    #[test]
    fn split_children_are_decorrelated() {
        let mut parent = Splitmix64::new(Seed(9));
        let mut child_a = parent.split();
        let mut child_b = parent.split();
        assert_ne!(child_a.next_u64(), child_b.next_u64());
        assert_ne!(child_a.next_u64(), parent.next_u64());
    }

    #[test]
    fn from_seed_matches_new() {
        let mut a = Splitmix64::from(Seed(3));
        let mut b = Splitmix64::new(Seed(3));
        assert_eq!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn seed_from_generator_matches_state() {
        let mut rng = Splitmix64::new(Seed(4));
        let _ = rng.next_u64();
        assert_eq!(Seed::from(&rng), rng.state());
    }

    #[test]
    fn iterator_yields_the_same_stream() {
        let mut a = Splitmix64::new(Seed(11));
        let b = Splitmix64::new(Seed(11));
        for want in b.take(8) {
            assert_eq!(a.next_u64(), want);
        }
    }

    #[test]
    fn serde_roundtrip_preserves_the_stream_position() {
        let mut rng = Splitmix64::new(Seed(5));
        let _ = rng.next_u64();
        let _ = rng.next_u64();
        let json = serde_json::to_string(&rng).unwrap();
        let mut restored: Splitmix64 = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.next_u64(), rng.next_u64());
    }
}
