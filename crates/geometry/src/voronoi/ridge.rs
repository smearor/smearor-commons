//! `VoronoiRidge` - the shared boundary segment of two cells.

use crate::Segment;
use crate::voronoi::SitePair;
use serde::Deserialize;
use serde::Serialize;

/// The boundary segment two cells of a [`VoronoiDiagram`] share:
/// the piece of the sites' perpendicular bisector that survives
/// inside the bounds. Every ridge is dual to a
/// [`DelaunayEdge`][crate::voronoi::DelaunayEdge] between the same
/// two sites; the [`SitePair`] is normalized so each pair appears
/// exactly once.
///
/// [`VoronoiDiagram`]: crate::voronoi::VoronoiDiagram
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VoronoiRidge<U> {
    /// The two sites whose cells meet along this ridge.
    pub sites: SitePair,
    /// The shared boundary segment on the sites' bisector.
    pub segment: Segment<U>,
}
