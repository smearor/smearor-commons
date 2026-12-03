//! `Rng` - the tiny deterministic PRNG effect CPU-sims share.
//!
//! xorshift64* - good enough for visual noise, fully deterministic
//! for a given seed (determinism is testable, crypto is not the
//! point).

/// A seeded pseudo-random stream (`xorshift64*`).
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// Deterministic stream for `seed` (`0` maps to a fixed
    /// nonzero state - xorshift cannot start at zero).
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    /// Next value in `0.0..1.0`.
    pub fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as f64 as f32) / (u32::MAX as f32)
    }

    /// Next value in `min..max`.
    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_stream() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..16 {
            assert_eq!(a.next_f32(), b.next_f32());
        }
    }

    #[test]
    fn values_stay_in_range() {
        let mut rng = Rng::new(7);
        for _ in 0..64 {
            let value = rng.range(-1.0, 1.0);
            assert!((-1.0..=1.0).contains(&value));
        }
    }
}
