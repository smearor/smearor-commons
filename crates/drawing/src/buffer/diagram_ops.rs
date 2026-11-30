//! The [`DrawDiagramOps`] implementations for the buffer targets.

use crate::ops::DrawDiagramOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelBuffer;

impl<F: AlphaPixels> DrawDiagramOps for BufferViewMut<'_, F> {
    // All methods compose over the primitive and text ops — the
    // default implementations raster the sankey ribbons as flattened
    // Bezier polygons.
}

impl<F: AlphaPixels> DrawDiagramOps for PixelBuffer<F> {
    // Same composition — the default methods reach this target's
    // primitive and text impls directly.
}
