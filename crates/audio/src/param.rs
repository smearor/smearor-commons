use serde::Deserialize;
use smearor_commons_geometry::Interval;
use smearor_commons_noise::Splitmix64;

/// A spec parameter - either a fixed value or a `[min, max]`
/// range sampled once per play, so repeated effects keep a
/// natural variation instead of machine-identical bursts.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(untagged)]
pub enum Param {
    /// A single value.
    Fixed(f32),
    /// A `[min, max]` range sampled uniformly per play - serializes
    /// flat as `{ min = .., max = .. }` via `Interval`'s fields.
    Range(Interval<f32>),
}

impl Param {
    /// The value for this play - `Fixed` as-is, `Range` sampled.
    pub fn sample(&self, rng: &mut Splitmix64) -> f32 {
        match self {
            Self::Fixed(value) => *value,
            Self::Range(range) => rng.next_f64_in(Interval::<f64>::from(*range)) as f32,
        }
    }
}

impl Default for Param {
    fn default() -> Self {
        Self::Fixed(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_noise::Seed;

    #[test]
    fn fixed_returns_the_value() {
        let mut rng = Splitmix64::random();
        assert_eq!(Param::Fixed(2.5).sample(&mut rng), 2.5);
    }

    #[test]
    fn range_deserializes_from_the_flat_min_max_table() {
        // Wire form of the shipped `*.toml` specs:
        // `freq = { min = 95.0, max = 102.0 }` - the untagged
        // `Range(Interval)` variant keeps it verbatim.
        #[derive(Deserialize)]
        struct Spec {
            freq: Param,
        }
        let spec: Spec = toml::from_str("freq = { min = 95.0, max = 102.0 }").unwrap();
        match spec.freq {
            Param::Range(range) => assert_eq!(range, Interval::new(95.0, 102.0)),
            Param::Fixed(_) => panic!("expected Range"),
        }
    }

    #[test]
    fn range_stays_in_bounds() {
        let mut rng = Splitmix64::new(Seed(42));
        for _ in 0..1000 {
            let v = Param::Range(Interval::new(100.0, 200.0)).sample(&mut rng);
            assert!((100.0..=200.0).contains(&v));
        }
    }
}
