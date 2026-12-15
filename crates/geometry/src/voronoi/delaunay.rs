//! `Delaunay` - the dual triangulation of a Voronoi diagram.

use crate::Triangle;
use crate::voronoi::DelaunayEdge;
use crate::voronoi::Site;
use serde::Deserialize;
use serde::Serialize;

/// The Delaunay triangulation dual to a [`VoronoiDiagram`]: an
/// edge connects every site pair whose cells share a ridge, and a
/// triangle spans the three sites of every Voronoi vertex where
/// exactly three cells meet.
///
/// Each triangle's [`Triangle::circumcircle`] passes through its
/// three sites and contains no other site - the defining Delaunay
/// property. Junctions of four or more cocircular sites are a
/// degenerate Voronoi vertex; they produce no triangle here
/// (either fan would be valid, but neither is canonical).
///
/// [`VoronoiDiagram`]: crate::voronoi::VoronoiDiagram
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Delaunay<U> {
    /// The site-to-site edges - one per [`VoronoiRidge`], dual
    /// ordered like `VoronoiRidge::sites`.
    ///
    /// [`VoronoiRidge`]: crate::voronoi::VoronoiRidge
    pub edges: Vec<DelaunayEdge<U>>,
    /// The triangles around the diagram's three-way Voronoi
    /// vertices, vertex order normalized to positive signed area.
    pub triangles: Vec<Triangle<U>>,
}

impl<U: Copy> Delaunay<U> {
    /// The sites adjacent to `site` - the other endpoint of every
    /// edge it sits on.
    pub fn neighbors(&self, site: Site) -> impl Iterator<Item = Site> + '_ {
        self.edges.iter().filter_map(move |edge| edge.sites.other(site))
    }
}
