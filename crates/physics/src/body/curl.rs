//! [`Curl`] — the spin-to-curve coefficient newtype.

use crate::AngularVelocity;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::RotationRad;

/// Curl coefficient `>= 0` — the strength of the Magnus-style
/// sideways deflection a spinning body picks up while gliding:
/// the flight direction turns by `ω·curl` rad per second, in the
/// spin's sense. `0` keeps the free glide: spin marks the body's
/// face but never bends its path.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Curl(pub f64);

impl Curl {
    /// No curl — spin never bends the flight.
    pub const ZERO: Self = Self(0.0);

    /// Creates a curl coefficient.
    pub const fn new(curl: f64) -> Self {
        Self(curl)
    }

    /// The numeric coefficient.
    pub const fn as_f64(self) -> f64 {
        self.0
    }

    /// The turn a body spinning at `spin` picks up over
    /// `dt_seconds` — `ω·curl·dt` rad in the spin's sense. The
    /// consumer applies it as a velocity rotation per step, so the
    /// speed itself is preserved: the flight bends, it does not
    /// accelerate.
    pub fn turn(self, spin: AngularVelocity, dt_seconds: f64) -> RotationRad {
        RotationRad::new(spin.as_f64() * self.0 * dt_seconds)
    }
}
