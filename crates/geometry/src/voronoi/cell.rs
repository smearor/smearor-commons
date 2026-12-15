//! `VoronoiCell` - a site and the clipped region it owns.

use crate::Polygon;
use crate::voronoi::Site;
use serde::Deserialize;
use serde::Serialize;

/// One cell of a [`VoronoiDiagram`]: the site that generates it
/// and the polygon of all points closer to that site than to any
/// other (intersected with the diagram bounds). Cells are convex;
/// `polygon` is empty when the site lies outside `bounds` or a
/// coincident site crowd it out - check
/// `cell.polygon.is_empty()`.
///
/// [`VoronoiDiagram`]: crate::voronoi::VoronoiDiagram
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VoronoiCell<U> {
    /// The generating site - `cells[i].site` is always `Site(i)`,
    /// so cells stay index-stable with `diagram.sites`.
    pub site: Site,
    /// The cell's boundary ring in the bounds' winding order.
    pub polygon: Polygon<U>,
}
