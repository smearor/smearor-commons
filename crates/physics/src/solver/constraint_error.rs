//! [`ConstraintError`] — the signed positional violation of a solver row.

use serde::Deserialize;
use serde::Serialize;

/// The signed constraint violation along a row, sampled at setup —
/// distance in units `U` for linear rows, radians for the angular
/// row. The velocity pass drives the relative velocity to cancel its
/// derivative; the positional pass reduces it by `β·(|err| − slop)`.
///
/// Deliberately a scalar: linear and angular rows carry different
/// units, so no `Distance<U>`/`Angle` type fits both — the field's
/// unit follows the [`JointRowKind`].
///
/// [`JointRowKind`]: crate::solver::JointRowKind
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct ConstraintError(pub f64);

impl ConstraintError {
    /// No violation — a rest-eligible row.
    pub(crate) const ZERO: Self = Self(0.0);

    /// Wraps the measured violation.
    pub(crate) fn new(value: f64) -> Self {
        Self(value)
    }

    /// The raw signed violation — for `abs`/`signum` and row math.
    pub(crate) fn as_f64(self) -> f64 {
        self.0
    }
}
