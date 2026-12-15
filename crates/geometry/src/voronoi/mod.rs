//! Bounded Voronoi diagrams: sites in, cell polygons out.
//!
//! [`VoronoiDiagram`] clips the `bounds` rectangle per site against
//! the bisector half-planes of all other sites, producing one convex
//! [`VoronoiCell`] per site plus the [`VoronoiRidge`]s where cells
//! meet. [`Delaunay`] derives the dual triangulation from the same
//! data - ridges dual to edges, three-way Voronoi vertices dual to
//! triangles. The sampled/texture counterpart (F1/F2 distances and
//! cell ids without polygon geometry) lives in
//! `smearor-commons-noise`'s Worley fields.

mod cell;
mod delaunay;
mod delaunay_edge;
mod diagram;
mod ridge;
mod site;
mod site_pair;

pub use cell::VoronoiCell;
pub use delaunay::Delaunay;
pub use delaunay_edge::DelaunayEdge;
pub use diagram::VoronoiDiagram;
pub use ridge::VoronoiRidge;
pub use site::Site;
pub use site_pair::SitePair;
