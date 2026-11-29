//! [`RowFeature`] — the stable warm-start identity of a solver row.

use serde::Deserialize;
use serde::Serialize;

/// The stable identity a [`JointSeed`] keys a row's accumulated
/// impulse on — the joint equivalent of a contact feature id.
///
/// `DistanceMax`/`DistanceMin` are deliberately distinct: a `Distance`
/// joint whose violation side flips between steps finds no seed and
/// cold-starts instead of applying a backwards impulse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) enum RowFeature {
    /// The primary linear row — `Hinge`/`Rigid` anchor-line normal,
    /// `Slide` rail normal.
    Normal,
    /// The secondary linear row — `Hinge`/`Rigid` tangent.
    Tangent,
    /// The angular rotation lock of `Rigid`/`Slide`.
    Angular,
    /// A `Distance` violation stretched past `max` — pulls together.
    DistanceMax,
    /// A `Distance` violation compressed under `min` — pushes apart.
    DistanceMin,
}
