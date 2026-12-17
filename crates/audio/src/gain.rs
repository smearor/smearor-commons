/// A linear amplitude multiplier - `1.0` is unity, `0.0`
/// silence, values above `1.0` boost. The call-time half of a
/// cue's loudness; the spec half is the score's own `gain`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "toml", derive(serde::Deserialize))]
#[cfg_attr(feature = "toml", serde(transparent))]
pub struct Gain(f32);

impl Gain {
    /// Unity gain - the source plays at its authored level.
    pub const ONE: Self = Self(1.0);

    /// `factor` amplitude multiplier.
    pub const fn new(factor: f32) -> Self {
        Self(factor)
    }

    /// The multiplier value.
    pub fn get(self) -> f32 {
        self.0
    }
}
