//! The [`DrawDiagramOps`] capability trait and its draw specs.
//!
//! Diagrams are multi-node displays — flow attribution, graphs —
//! distinct from the single-value `DrawIndicatorOps` family. Specs
//! land as one file each; methods composable over the primitive ops
//! ship a default implementation backends may override.

mod sankey;

pub use sankey::Sankey;
pub use sankey::SankeyColumn;
pub use sankey::SankeyEdge;
pub use sankey::SankeyFlow;
pub use sankey::SankeyNode;
pub use sankey::SankeyNodeIndex;
pub use sankey::SankeyRibbon;

use crate::ops::DrawBackend;
use crate::ops::DrawPrimitiveOps;
use crate::ops::DrawTextOps;
use crate::ops::FillPolygon;
use crate::ops::FillRect;
use smearor_commons_color::Alpha;

/// Diagram drawing operations: multi-node flow displays.
///
/// The [`DrawOps`](crate::ops::DrawOps) umbrella includes this
/// trait; import it (or [`crate::prelude`]) to call its methods.
pub trait DrawDiagramOps: DrawBackend {
    /// Draw `sankey`: node bars per column plus translucent Bezier
    /// ribbons between them, heights proportional to `value` shares.
    ///
    /// The default draws one [`FillPolygon`] per edge (ribbons first,
    /// so bars stay readable on top), one [`FillRect`] per node and
    /// each node's `label` via [`DrawTextOps::draw_text`] when
    /// `sankey.labels` is set — backends may override for a fused
    /// pass.
    fn draw_sankey(&mut self, sankey: Sankey<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_sankey(self, sankey)
    }
}

/// The composed sankey: ribbons underneath, node bars and labels on
/// top.
fn default_sankey<T: DrawDiagramOps + DrawPrimitiveOps + DrawTextOps + ?Sized>(target: &mut T, sankey: Sankey<'_>) -> Result<(), T::Error> {
    for (index, edge) in sankey.edges.iter().enumerate() {
        let Some(polygon) = sankey.edge_polygon(index) else {
            continue;
        };
        let color = edge.color.or_else(|| sankey.nodes.get(edge.from.as_usize()).map(|node| node.color));
        if let Some(color) = color {
            target.fill_polygon(FillPolygon::new(polygon, color, sankey.edge_alpha))?;
        }
    }
    for (index, node) in sankey.nodes.iter().enumerate() {
        let Some(rect) = sankey.node_rect(index) else {
            continue;
        };
        target.fill_rect(FillRect::new(rect, node.color, Alpha::OPAQUE))?;
    }
    if let Some((font_size, color)) = sankey.labels {
        for (index, node) in sankey.nodes.iter().enumerate() {
            let Some(label) = node.label else {
                continue;
            };
            let Some(origin) = sankey.label_origin(index, font_size) else {
                continue;
            };
            target.draw_text(None, origin.into(), label, font_size, color)?;
        }
    }
    Ok(())
}

impl<T: DrawDiagramOps + ?Sized> DrawDiagramOps for &mut T {
    fn draw_sankey(&mut self, sankey: Sankey<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_sankey(self, sankey)
    }
}
