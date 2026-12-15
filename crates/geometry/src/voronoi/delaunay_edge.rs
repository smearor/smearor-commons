//! `DelaunayEdge` - the dual of a Voronoi ridge.

use crate::Segment;
use crate::voronoi::SitePair;
use serde::Deserialize;
use serde::Serialize;

/// One edge of the [`Delaunay`][crate::Delaunay] triangulation: the
/// segment connecting two sites whose Voronoi cells touch. The
/// [`SitePair`] is normalized like on
/// [`VoronoiRidge`][crate::VoronoiRidge] - the ridge and its dual
/// edge carry the same pair.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DelaunayEdge<U> {
    /// The two connected sites.
    pub sites: SitePair,
    /// The segment from the `lower` to the `higher` site.
    pub segment: Segment<U>,
}
