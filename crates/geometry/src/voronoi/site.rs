//! `Site` - a typed index into a diagram's site list.

use serde::Deserialize;
use serde::Serialize;

/// The index of a generating site inside a [`VoronoiDiagram`]
/// (`Site(i)` answers `diagram.sites[i]`) - a typed handle so site
/// indices cannot be swapped with plain `usize` or with
/// [`crate::grid::Cell`]-style grid indices.
///
/// [`VoronoiDiagram`]: crate::voronoi::VoronoiDiagram
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Site(pub usize);
