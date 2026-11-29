//! [`JointRows`] — the named row set of a [`JointConstraint`].
//!
//! [`JointConstraint`]: crate::solver::JointConstraint

use crate::solver::JointRow;

/// The active solver rows of a constraint — each slot is a named
/// `Option` instead of a positional array entry: `Some` is an active
/// row, `None` an absent one.
///
/// A `Hinge`/`Rigid` fills `normal` + `tangent` (+ `angular`), a
/// `Slide` `normal` + `angular`, a `Distance` only `normal` — the
/// row's [`RowFeature`] disambiguates the distance's `min`/`max` side.
///
/// [`RowFeature`]: crate::solver::RowFeature
#[derive(Debug)]
pub(crate) struct JointRows<U> {
    /// The primary linear equality — the `Hinge`/`Rigid` anchor-line
    /// normal, the `Slide` rail normal, the `Distance` band line.
    pub(crate) normal: Option<JointRow<U>>,
    /// The secondary linear equality — the `Hinge`/`Rigid` tangent
    /// completing the two-row anchor lock.
    pub(crate) tangent: Option<JointRow<U>>,
    /// The angular equality — the rotation lock of `Rigid`/`Slide`.
    pub(crate) angular: Option<JointRow<U>>,
}

impl<U> JointRows<U> {
    /// An empty row set — the `Distance` joint inside its band.
    pub(crate) const EMPTY: Self = Self {
        normal: None,
        tangent: None,
        angular: None,
    };

    /// The present rows.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &JointRow<U>> {
        [self.normal.as_ref(), self.tangent.as_ref(), self.angular.as_ref()].into_iter().flatten()
    }

    /// The present rows, mutable — the velocity pass grows
    /// `accumulated` in place.
    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = &mut JointRow<U>> {
        [self.normal.as_mut(), self.tangent.as_mut(), self.angular.as_mut()].into_iter().flatten()
    }

    /// How many rows are active — `0` for a `Distance` inside its band.
    pub(crate) fn len(&self) -> usize {
        self.iter().count()
    }
}
