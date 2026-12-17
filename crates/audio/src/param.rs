use serde::Deserialize;
use smearor_commons_noise::Splitmix64;

/// A spec parameter - either a fixed value or a `[min, max]`
/// range sampled once per play, so repeated effects keep a
/// natural variation instead of machine-identical bursts.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(untagged)]
pub enum Param {
    /// A single value.
    Fixed(f32),
    /// A `[min, max]` range sampled uniformly per play.
    Range {
        /// The lower bound.
        min: f32,
        /// The upper bound.
        max: f32,
    },
}

impl Param {
    /// The value for this play - `Fixed` as-is, `Range` sampled.
    pub fn sample(&self, rng: &mut Splitmix64) -> f32 {
        match self {
            Self::Fixed(value) => *value,
            Self::Range { min, max } => rng.next_f64_in(*min as f64..=*max as f64) as f32,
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
    fn range_stays_in_bounds() {
        let mut rng = Splitmix64::new(Seed(42));
        for _ in 0..1000 {
            let v = Param::Range { min: 100.0, max: 200.0 }.sample(&mut rng);
            assert!((100.0..=200.0).contains(&v));
        }
    }
}
