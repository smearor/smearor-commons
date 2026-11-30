//! The [`DrawDiagramOps`] implementation for [`CairoTarget`].

use crate::cairo::CairoTarget;
use crate::ops::DrawDiagramOps;

impl DrawDiagramOps for CairoTarget {
    // All methods compose over the primitive and text ops — the
    // default implementations draw the sankey ribbons as flattened
    // Bezier polygons, which cairo fills identically to native
    // curves at widget scale.
}
