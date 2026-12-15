//! `VoronoiDiagram` - sites clipped into bounded cells.

use crate::HalfPlane;
use crate::Polygon;
use crate::Rect;
use crate::Segment;
use crate::Triangle;
use crate::Vec2;
use crate::voronoi::Delaunay;
use crate::voronoi::DelaunayEdge;
use crate::voronoi::Site;
use crate::voronoi::SitePair;
use crate::voronoi::VoronoiCell;
use crate::voronoi::VoronoiRidge;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// A bounded Voronoi diagram over a list of sites: every site owns
/// the [`VoronoiCell`] of points closer to it than to any other
/// site, intersected with `bounds`.
///
/// Construction clips each cell's bounding ring against the
/// [`HalfPlane::bisector`] of every other site (Sutherland-Hodgman
/// per bisector, `O(n²)` half-planes) - exact for the Euclidean
/// metric and adequate for tabletop-scale site counts; for
/// millions of sites a sweep-line algorithm would scale better.
/// The [`VoronoiRidge`]s fall out of the same pass: any cell edge
/// lying on a site pair's bisector is their shared boundary, and
/// its dual is a [`DelaunayEdge`].
///
/// Degeneracies, documented rather than hidden: coincident sites
/// share their region (the bisector is undefined), sites outside
/// `bounds` own an empty cell polygon, and a junction of more
/// than three cocircular sites yields no Delaunay triangle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VoronoiDiagram<U> {
    /// The generating sites; `cells[i]` belongs to `sites[i]`.
    pub sites: Vec<Vec2<U>>,
    /// The rectangle every cell was clipped against.
    pub bounds: Rect<U>,
    /// The cells, index-stable with `sites` (possibly empty
    /// polygons for out-of-bounds sites).
    pub cells: Vec<VoronoiCell<U>>,
    /// The shared boundary segments, sorted by site pair.
    pub ridges: Vec<VoronoiRidge<U>>,
}

impl<U: Copy> VoronoiDiagram<U> {
    /// Builds the diagram for `sites` clipped to `bounds`. Runs
    /// the half-plane sweep once; cells and ridges are stored.
    pub fn new(sites: Vec<Vec2<U>>, bounds: Rect<U>) -> Self {
        let tolerance = diagram_tolerance(&bounds);
        let corners = bounds.corners();
        let bounding_ring = Polygon::new(vec![corners.top_left, corners.top_right, corners.bottom_right, corners.bottom_left]);
        let mut cells = Vec::with_capacity(sites.len());
        let mut ridge_map: BTreeMap<SitePair, Segment<U>> = BTreeMap::new();
        for (index, site) in sites.iter().enumerate() {
            let mut polygon = Some(bounding_ring.clone());
            for (other_index, other) in sites.iter().enumerate() {
                if other_index == index {
                    continue;
                }
                let Some(bisector) = HalfPlane::bisector(site, other) else {
                    continue;
                };
                let Some(next) = polygon.and_then(|ring| ring.clip(&bisector)) else {
                    polygon = None;
                    break;
                };
                polygon = Some(next);
            }
            let polygon = polygon.unwrap_or_else(|| Polygon::new(Vec::new()));
            collect_ridges(&sites, index, &polygon, tolerance, &mut ridge_map);
            cells.push(VoronoiCell { site: Site(index), polygon });
        }
        let ridges = ridge_map.into_iter().map(|(sites, segment)| VoronoiRidge { sites, segment }).collect();
        Self { sites, bounds, cells, ridges }
    }

    /// The cell owned by `site`, or `None` for an index beyond the
    /// site list.
    pub fn cell(&self, site: Site) -> Option<&VoronoiCell<U>> {
        self.cells.get(site.0)
    }

    /// The sites whose cells share a ridge with `site`'s cell -
    /// the same adjacency [`Delaunay::neighbors`] reports.
    pub fn neighbors(&self, site: Site) -> impl Iterator<Item = Site> + '_ {
        self.ridges.iter().filter_map(move |ridge| ridge.sites.other(site))
    }

    /// The dual triangulation: one [`DelaunayEdge`] per ridge plus
    /// a [`Triangle`] per Voronoi vertex where exactly three cells
    /// meet (four-way cocircular junctions are skipped).
    pub fn delaunay(&self) -> Delaunay<U> {
        let tolerance = diagram_tolerance(&self.bounds);
        let edges = self
            .ridges
            .iter()
            .map(|ridge| DelaunayEdge {
                sites: ridge.sites,
                segment: Segment::new(self.sites[ridge.sites.lower.0], self.sites[ridge.sites.higher.0]),
            })
            .collect();
        let mut faces: BTreeSet<Vec<usize>> = BTreeSet::new();
        for cell in &self.cells {
            for vertex in cell.polygon.iter() {
                let distance = vertex.distance_f64(&self.sites[cell.site.0]);
                let mut face: Vec<usize> = self
                    .sites
                    .iter()
                    .enumerate()
                    .filter(|(_, site)| vertex.distance_f64(site) <= distance + tolerance)
                    .map(|(index, _)| index)
                    .collect();
                face.sort_unstable();
                if face.len() == 3 {
                    faces.insert(face);
                }
            }
        }
        let triangles = faces
            .into_iter()
            .map(|face| {
                let triangle = Triangle::new(self.sites[face[0]], self.sites[face[1]], self.sites[face[2]]);
                if triangle.signed_area::<f64>() < 0.0 { triangle.reversed() } else { triangle }
            })
            .collect();
        Delaunay { edges, triangles }
    }

    /// Lloyd relaxation: rebuilds the diagram `iterations` times,
    /// each time moving every site to its cell's
    /// [`Polygon::area_centroid`] (empty cells keep their site).
    /// The cells converge toward equal-area, more regular shapes.
    pub fn relaxed(&self, iterations: usize) -> Self {
        let mut diagram = self.clone();
        for _ in 0..iterations {
            let sites = diagram
                .cells
                .iter()
                .enumerate()
                .map(|(index, cell)| {
                    if cell.polygon.len() >= 3 {
                        cell.polygon.area_centroid()
                    } else {
                        diagram.sites[index]
                    }
                })
                .collect();
            diagram = Self::new(sites, self.bounds);
        }
        diagram
    }
}

/// The clipping/classification tolerance, scaled to the bounds so
/// the same code works on millimeter and unit-erased coordinates.
fn diagram_tolerance<U>(bounds: &Rect<U>) -> f64 {
    (bounds.width() + bounds.height()).abs().max(1.0) * 1e-9
}

/// Records every edge of a finished cell that lies on a bisector
/// as a ridge keyed by the sorted site pair - each pair yields one
/// ridge no matter which of the two cells surfaces it first.
fn collect_ridges<U: Copy>(sites: &[Vec2<U>], index: usize, polygon: &Polygon<U>, tolerance: f64, ridge_map: &mut BTreeMap<SitePair, Segment<U>>) {
    for edge in polygon.segments() {
        if edge.from.distance_f64(&edge.to) <= tolerance {
            continue;
        }
        for (other_index, other) in sites.iter().enumerate() {
            if other_index == index {
                continue;
            }
            let Some(bisector) = HalfPlane::bisector(&sites[index], other) else {
                continue;
            };
            let on_bisector = bisector.signed_distance(&edge.from).abs() <= tolerance && bisector.signed_distance(&edge.to).abs() <= tolerance;
            if on_bisector {
                ridge_map.entry(SitePair::new(Site(index), Site(other_index))).or_insert(edge);
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Millimeters;
    use crate::SquareMillimeters;

    fn bounds() -> Rect<Millimeters> {
        Vec2::new(0.0, 0.0).rect(Vec2::new(100.0, 100.0))
    }

    fn diagram(sites: &[(f64, f64)]) -> VoronoiDiagram<Millimeters> {
        VoronoiDiagram::new(sites.iter().map(|&(x, y)| Vec2::new(x, y)).collect(), bounds())
    }

    fn cell_area(cell: &VoronoiCell<Millimeters>) -> f64 {
        cell.polygon.signed_area().as_f64().abs()
    }

    #[test]
    fn two_sites_split_the_bounds_in_half() {
        let diagram = diagram(&[(25.0, 50.0), (75.0, 50.0)]);
        assert_eq!(diagram.cells.len(), 2);
        for (index, cell) in diagram.cells.iter().enumerate() {
            assert!(cell.polygon.contains(&diagram.sites[index]));
            assert!(!cell.polygon.contains(&diagram.sites[1 - index]));
            assert!((cell_area(cell) - 5000.0).abs() < 1e-6);
        }
        assert_eq!(diagram.ridges.len(), 1);
        let ridge = diagram.ridges[0];
        assert_eq!(ridge.sites, SitePair::new(Site(0), Site(1)));
        assert!((ridge.segment.from.x - 50.0).abs() < 1e-6 && (ridge.segment.to.x - 50.0).abs() < 1e-6);
        assert!((ridge.segment.from.y - ridge.segment.to.y).abs() - 100.0 < 1e-6);
    }

    #[test]
    fn cell_areas_partition_the_bounds() {
        let diagram = diagram(&[(20.0, 20.0), (70.0, 15.0), (80.0, 70.0), (30.0, 85.0), (55.0, 45.0)]);
        let total: f64 = diagram.cells.iter().map(cell_area).sum();
        assert!((total - 10000.0).abs() < 1e-4, "cells tile the bounds, got {total}");
        for (index, cell) in diagram.cells.iter().enumerate() {
            assert!(cell.polygon.contains(&diagram.sites[index]));
        }
    }

    #[test]
    fn ridges_and_delaunay_edges_are_dual() {
        let diagram = diagram(&[(20.0, 20.0), (80.0, 30.0), (50.0, 80.0)]);
        assert_eq!(diagram.ridges.len(), 3, "three sites meet in one vertex");
        let delaunay = diagram.delaunay();
        assert_eq!(delaunay.edges.len(), diagram.ridges.len());
        for (edge, ridge) in delaunay.edges.iter().zip(&diagram.ridges) {
            assert_eq!(edge.sites, ridge.sites);
        }
    }

    #[test]
    fn three_sites_make_one_delaunay_triangle() {
        let sites = [(20.0, 20.0), (80.0, 30.0), (50.0, 80.0)];
        let diagram = diagram(&sites);
        let delaunay = diagram.delaunay();
        assert_eq!(delaunay.triangles.len(), 1);
        let triangle = delaunay.triangles[0];
        assert!(triangle.signed_area::<f64>() > 0.0, "normalized to positive area");
        for vertex in triangle.vertices() {
            assert!(sites.iter().any(|&(x, y)| Vec2::<Millimeters>::new(x, y) == vertex), "triangle corners are sites");
        }
        // The circumcenter is the shared Voronoi vertex: an endpoint of every ridge.
        let circumcenter = triangle.circumcenter().unwrap_or_else(|| panic!("non-degenerate"));
        for ridge in &diagram.ridges {
            assert!(
                ridge.segment.from.distance_f64(&circumcenter) < 1e-6 || ridge.segment.to.distance_f64(&circumcenter) < 1e-6,
                "the circumcenter ends every ridge"
            );
        }
    }

    #[test]
    fn delaunay_triangles_have_empty_circumcircles() {
        let diagram = diagram(&[(15.0, 25.0), (60.0, 15.0), (85.0, 55.0), (40.0, 60.0), (25.0, 85.0), (70.0, 85.0)]);
        let delaunay = diagram.delaunay();
        assert!(!delaunay.triangles.is_empty());
        for triangle in &delaunay.triangles {
            let circle = triangle.circumcircle().unwrap_or_else(|| panic!("non-degenerate"));
            for site in &diagram.sites {
                let on_vertex = triangle.vertices().contains(site);
                assert!(on_vertex || circle.center.distance_f64(site) > circle.radius - 1e-6, "no other site inside the circumcircle");
            }
        }
    }

    #[test]
    fn cocircular_sites_make_no_triangle() {
        let diagram = diagram(&[(25.0, 25.0), (75.0, 25.0), (75.0, 75.0), (25.0, 75.0)]);
        assert_eq!(diagram.ridges.len(), 4, "adjacent quadrants share a ridge");
        let delaunay = diagram.delaunay();
        assert_eq!(delaunay.edges.len(), 4);
        assert!(delaunay.triangles.is_empty(), "four-way cocircular junction is degenerate");
        let mut neighbors: Vec<Site> = diagram.neighbors(Site(0)).collect();
        neighbors.sort();
        assert_eq!(neighbors, vec![Site(1), Site(3)]);
    }

    #[test]
    fn collinear_sites_have_edges_but_no_triangles() {
        let diagram = diagram(&[(20.0, 50.0), (50.0, 50.0), (80.0, 50.0)]);
        assert_eq!(diagram.ridges.len(), 2);
        let delaunay = diagram.delaunay();
        assert_eq!(delaunay.edges.len(), 2);
        assert!(delaunay.triangles.is_empty());
    }

    #[test]
    fn out_of_bounds_and_coincident_sites_degenerate_gracefully() {
        let diagram = diagram(&[(200.0, 50.0), (50.0, 50.0), (50.0, 50.0)]);
        assert!(diagram.cells[0].polygon.is_empty(), "outside the bounds owns nothing");
        assert_eq!(diagram.cells[1].polygon, diagram.cells[2].polygon, "coincident sites share the region");
    }

    #[test]
    fn relaxed_symmetric_sites_stay_put() {
        let diagram = diagram(&[(25.0, 25.0), (75.0, 25.0), (75.0, 75.0), (25.0, 75.0)]);
        let relaxed = diagram.relaxed(3);
        for (original, moved) in diagram.sites.iter().zip(&relaxed.sites) {
            assert!(original.distance_f64(moved) < 1e-6, "the area centroid is the site itself");
        }
    }

    #[test]
    fn relaxed_equalizes_cell_areas() {
        let diagram = diagram(&[(10.0, 10.0), (75.0, 25.0), (75.0, 75.0), (25.0, 75.0)]);
        let spread = |diagram: &VoronoiDiagram<Millimeters>| {
            let areas: Vec<f64> = diagram.cells.iter().map(cell_area).collect();
            areas.iter().fold(f64::MIN, |a, &b| a.max(b)) - areas.iter().fold(f64::MAX, |a, &b| a.min(b))
        };
        assert!(spread(&diagram.relaxed(10)) < spread(&diagram), "Lloyd pulls cells toward equal area");
    }

    #[test]
    fn cell_lookup_and_serde_roundtrip() {
        let diagram = diagram(&[(25.0, 50.0), (75.0, 50.0)]);
        assert_eq!(diagram.cell(Site(0)), Some(&diagram.cells[0]));
        assert_eq!(diagram.cell(Site(9)), None);
        let json = serde_json::to_string(&diagram).unwrap_or_else(|_| panic!("serializes"));
        let parsed: VoronoiDiagram<Millimeters> = serde_json::from_str(&json).unwrap_or_else(|_| panic!("deserializes"));
        assert_eq!(parsed, diagram);
    }

    #[test]
    fn signed_area_is_in_square_millimeters() {
        let diagram = diagram(&[(25.0, 50.0), (75.0, 50.0)]);
        assert_eq!(diagram.cells[0].polygon.signed_area().abs(), SquareMillimeters::new(5000.0));
    }
}
