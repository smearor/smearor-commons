/// A frequency multiplier - `1.0` unison, `2.0` an octave up,
/// `1.25` roughly a major third. The runtime hook for game pitch
/// ladders (a ghost chain's `1.25^step`).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct PitchFactor(f32);

impl PitchFactor {
    /// Unison - the notes play at their authored pitch.
    pub const ONE: Self = Self(1.0);

    /// `factor` frequency multiplier.
    pub const fn new(factor: f32) -> Self {
        Self(factor)
    }

    /// The multiplier value.
    pub fn get(self) -> f32 {
        self.0
    }
}
