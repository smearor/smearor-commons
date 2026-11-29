//! [`EffectiveMass`] — the inverse-mass denominator `K` of a solver row.

use serde::Deserialize;
use serde::Serialize;

/// The inverse effective mass along a row — inverse masses plus the
/// `invI·(r × axis)²` lever terms for linear rows, `invI_a + invI_b`
/// for angular rows. `0.0` degenerates the row: two unmovable
/// endpoints cannot exchange impulse.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct EffectiveMass(pub f64);

impl EffectiveMass {
    /// A row with no movable side — skipped by both passes.
    pub(crate) const ZERO: Self = Self(0.0);

    /// Wraps the computed denominator.
    pub(crate) fn new(value: f64) -> Self {
        Self(value)
    }

    /// The raw denominator — used for `j = −error·β / K` division.
    pub(crate) fn as_f64(self) -> f64 {
        self.0
    }
}
