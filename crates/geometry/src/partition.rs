use crate::Polygon;
use crate::Rect;

/// A rectangular extent split into disjoint polygon cells - the
/// shared read-out of regular and irregular tilings.
///
/// `Partition` is a *spec* trait: the implementor describes *how* to
/// partition ([`crate::Grid`]'s cols × rows, a Voronoi layout's site
/// configuration), and the cell geometry materializes per call
/// against `bounds` - which is what keeps a partition resolution-
/// and unit-agnostic. Consumers drawing partition borders or
/// hit-testing zones take `impl Partition` uniformly instead of
/// branching on the tiling kind.
///
/// Two partitioners exist: the regular [`crate::Grid`] (impl lives
/// next to the type) and the irregular `VoronoiLayout` in the
/// `layout` crate, whose cells are the [`crate::VoronoiDiagram`]'s
/// polygons.
pub trait Partition<U> {
    /// Up to `count` disjoint cells tiling `bounds`, in the
    /// implementation's index order (row-major for [`crate::Grid`],
    /// site order for Voronoi diagrams). `count` truncates - a
    /// partitioner never produces more cells than asked for, and
    /// fewer when its natural capacity is smaller.
    ///
    /// Cell winding follows the implementation ([`crate::Grid`]
    /// cells are [`Rect`]-ordered corners, Voronoi cells are CCW) -
    /// consumers needing a winding normalize it downstream.
    fn partition(&self, bounds: Rect<U>, count: usize) -> Vec<Polygon<U>>;
}
