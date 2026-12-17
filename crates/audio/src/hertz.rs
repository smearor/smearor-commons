/// A frequency in Hertz - the oscillator's pitch unit.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Hertz(f32);

impl Hertz {
    /// `hz` cycles per second.
    pub const fn new(hz: f32) -> Self {
        Self(hz)
    }

    /// The frequency value in Hertz.
    pub fn get(self) -> f32 {
        self.0
    }
}
