use crate::LayoutError;
use crate::LayoutItem;
use crate::LayoutStrategy;
use crate::Placement;
use crate::SiteSource;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Partition;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Site;
use smearor_commons_geometry::VoronoiDiagram;
#[cfg(feature = "noise")]
use smearor_commons_noise::Seed;

/// Voronoi partition arrangement: `bounds` splits into one cell per
/// item and each item centers in its cell - organic, space-filling
/// layouts instead of lines, seats or orbits.
///
/// `sites[i]` generates the cell `items[i]` lands in: the caller
/// picks where cells live (hand-placed, a jittered grid, or
/// Lloyd-`relax`ed for near-equal areas), the strategy does the
/// partition. The cell holds the item's *position*, not its shape -
/// `Placement.size` stays the item's own footprint, so an item
/// wider than its cell visually overlaps neighbors (check the
/// cell's [`smearor_commons_geometry::Polygon`] downstream if exact
/// fit matters). Item `rotation` passes through; `seat` is ignored.
///
/// Fewer sites than items yields [`LayoutError::DoesNotFit`] at the
/// first uncovered item, and extra sites are ignored. A site whose
/// cell comes out empty inside `bounds` reports `DoesNotFit` for its
/// item - note a site just *outside* the bounds may still own a
/// boundary cell (its side of the bisector reaches inside), which is
/// fine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VoronoiLayout<U = ()> {
    /// Where the generating sites come from - an explicit list, a
    /// deterministic construction ([`SiteSource::HexGrid`],
    /// [`SiteSource::Halton`], [`SiteSource::FibonacciSpiral`],
    /// [`SiteSource::Ring`]), a [`SiteSource::Morph`] between two
    /// sources, or (with the `noise` feature) a seeded sampler -
    /// resolved inside `bounds` at `arrange` time.
    pub source: SiteSource<U>,
    /// Lloyd relaxation iterations applied before cells are read
    /// out: `0` keeps the raw sites, higher counts pull each site
    /// to its cell's area centroid and even the partition out.
    pub relax_iterations: usize,
}

impl<U> VoronoiLayout<U> {
    /// A Voronoi layout over `source` - an explicit `Vec` of sites
    /// (one per item) or any [`SiteSource`] configuration.
    pub fn new(source: impl Into<SiteSource<U>>) -> Self {
        Self {
            source: source.into(),
            relax_iterations: 0,
        }
    }

    /// A layout materializing a `cols` × `rows` site grid inside the
    /// bounds, each site jittered along each axis by at most
    /// `jitter` × half a cell (`0.0` = rigid, `1.0` = fully
    /// organic) - deterministic per `seed`. Requires the `noise`
    /// feature.
    #[cfg(feature = "noise")]
    pub fn jittered_grid(cols: usize, rows: usize, seed: Seed, jitter: f64) -> Self {
        Self {
            source: SiteSource::JitteredGrid { cols, rows, seed, jitter },
            relax_iterations: 0,
        }
    }

    /// Sets the Lloyd relaxation iterations - `1..=3` visibly
    /// evens irregular sites out.
    pub fn relaxed(mut self, iterations: usize) -> Self {
        self.relax_iterations = iterations;
        self
    }
}

impl<U: Copy> VoronoiLayout<U> {
    /// The partition `arrange` places onto for `count` items: the
    /// (relaxed) Voronoi diagram of the first `count` resolved
    /// sites inside `bounds`. Cell `i` belongs to `items[i]` -
    /// draw it to show the partition behind the placed items.
    pub fn diagram(&self, bounds: Rect<U>, count: usize) -> VoronoiDiagram<U> {
        VoronoiDiagram::new(self.source.resolve(bounds, count), bounds).relaxed(self.relax_iterations)
    }
}

impl<U: Copy> Partition<U> for VoronoiLayout<U> {
    /// The (relaxed) diagram's cell polygons - the partition borders
    /// behind the placed items, shared with `Grid` and other
    /// [`Partition`] implementations for drawing or hit-testing.
    fn partition(&self, bounds: Rect<U>, count: usize) -> Vec<Polygon<U>> {
        self.diagram(bounds, count).cells.iter().map(|cell| cell.polygon.clone()).collect()
    }
}

impl<U: Copy> LayoutStrategy<U> for VoronoiLayout<U> {
    /// Places `items[i]` at the area centroid of `sites[i]`'s cell.
    /// The first item whose site owns no cell is the reported
    /// [`LayoutError::DoesNotFit`].
    fn arrange(&self, bounds: Rect<U>, items: &[LayoutItem<U>]) -> Result<Vec<Placement<U>>, LayoutError> {
        let count = items.len();
        let diagram = self.diagram(bounds, count);
        items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let cell = diagram.cell(Site(index)).ok_or(LayoutError::DoesNotFit { index, items: count })?;
                if cell.polygon.len() < 3 {
                    return Err(LayoutError::DoesNotFit { index, items: count });
                }
                Ok(Placement::new(cell.polygon.area_centroid(), item.rotation, item.size))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LayoutItem;
    use crate::LayoutStrategy;
    use smearor_commons_geometry::Interval;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Rotation;
    use smearor_commons_geometry::Vec2;

    fn bounds() -> Rect<Pixels> {
        Rect {
            min: Vec2::ZERO,
            size: Vec2::new(400.0, 300.0),
        }
    }

    fn item(width: f64, height: f64) -> LayoutItem<Pixels> {
        LayoutItem::new(Vec2::new(width, height), Rotation::ZERO)
    }

    fn layout(sites: &[(f64, f64)]) -> VoronoiLayout<Pixels> {
        VoronoiLayout::new(sites.iter().map(|&(x, y)| Vec2::new(x, y)).collect::<Vec<_>>())
    }

    #[test]
    fn items_land_on_their_cell_centroids() {
        // Two sites split the bounds at x=200; each item gets a
        // rectangular half whose area centroid is the site itself.
        let placements = layout(&[(100.0, 150.0), (300.0, 150.0)])
            .arrange(bounds(), &[item(10.0, 10.0), item(10.0, 10.0)])
            .expect("fits");
        assert_eq!(placements[0].center, Vec2::new(100.0, 150.0));
        assert_eq!(placements[1].center, Vec2::new(300.0, 150.0));
        assert_eq!(placements[0].size, Vec2::new(10.0, 10.0), "the item keeps its footprint");
    }

    #[test]
    fn missing_sites_report_the_first_uncovered_item() {
        let error = layout(&[(100.0, 150.0)]).arrange(bounds(), &[item(10.0, 10.0), item(10.0, 10.0)]).unwrap_err();
        assert_eq!(error, LayoutError::DoesNotFit { index: 1, items: 2 });
    }

    #[test]
    fn extra_sites_are_ignored() {
        // One item truncates to one site: its cell is the whole bounds.
        let placements = layout(&[(200.0, 100.0), (300.0, 200.0)]).arrange(bounds(), &[item(10.0, 10.0)]).expect("fits");
        assert_eq!(placements[0].center, Vec2::new(200.0, 150.0));
    }

    #[test]
    fn empty_cells_report_does_not_fit() {
        // Site 0 sits 100px beyond the right edge, site 1 at x=350:
        // their bisector (x=425) is outside too - cell 0 is empty.
        let error = layout(&[(500.0, 150.0), (350.0, 150.0)])
            .arrange(bounds(), &[item(10.0, 10.0), item(10.0, 10.0)])
            .unwrap_err();
        assert_eq!(error, LayoutError::DoesNotFit { index: 0, items: 2 });
        // ...but a slightly out-of-bounds site still owns boundary space.
        let placements = layout(&[(500.0, 150.0), (100.0, 150.0)])
            .arrange(bounds(), &[item(10.0, 10.0), item(10.0, 10.0)])
            .expect("fits");
        assert_eq!(placements[0].center, Vec2::new(350.0, 150.0));
    }

    #[test]
    fn rotation_passes_through() {
        let items = [LayoutItem::new(Vec2::new(50.0, 50.0), Rotation::from_degrees(42.0))];
        let placements = layout(&[(200.0, 150.0)]).arrange(bounds(), &items).expect("fits");
        assert_eq!(placements[0].rotation, Rotation::from_degrees(42.0));
    }

    #[test]
    fn placements_stay_inside_their_cells() {
        let layout = layout(&[(90.0, 60.0), (310.0, 90.0), (200.0, 250.0), (140.0, 180.0)]).relaxed(5);
        let items = [item(10.0, 10.0), item(10.0, 10.0), item(10.0, 10.0), item(10.0, 10.0)];
        let placements = layout.arrange(bounds(), &items).expect("fits");
        let diagram = layout.diagram(bounds(), items.len());
        for (index, placement) in placements.iter().enumerate() {
            assert!(diagram.cells[index].polygon.contains(&placement.center), "item {index} sits in its cell");
        }
    }

    #[test]
    fn relaxed_even_out_cell_areas() {
        // The cramped first site pulls toward a quarter of the bounds.
        let rough = layout(&[(20.0, 20.0), (300.0, 75.0), (300.0, 225.0), (100.0, 225.0)]);
        let relaxed = layout(&[(20.0, 20.0), (300.0, 75.0), (300.0, 225.0), (100.0, 225.0)]).relaxed(10);
        let area = |cell: &smearor_commons_geometry::VoronoiCell<Pixels>| {
            cell.polygon.segments().map(|edge| edge.from.cross::<f64>(&edge.to)).sum::<f64>().abs() / 2.0
        };
        let spread = |layout: &VoronoiLayout<Pixels>| {
            let diagram = layout.diagram(bounds(), 4);
            let areas: Vec<f64> = diagram.cells.iter().map(area).collect();
            Interval::of(areas.iter().copied()).map(|range| range.span()).unwrap_or(0.0)
        };
        assert!(spread(&relaxed) < spread(&rough), "Lloyd pulls cells toward equal area");
    }

    #[test]
    fn diagram_exposes_the_partition() {
        let diagram = layout(&[(100.0, 150.0), (300.0, 150.0)]).diagram(bounds(), 2);
        assert_eq!(diagram.cells.len(), 2);
        assert_eq!(diagram.ridges.len(), 1);
    }

    #[test]
    fn serde_roundtrip() {
        let layout = layout(&[(100.0, 150.0), (300.0, 150.0)]).relaxed(2);
        let json = serde_json::to_string(&layout).unwrap_or_else(|_| panic!("serializes"));
        assert!(json.contains("[[100.0,150.0],[300.0,150.0]]"), "compact [[x,y],...] points: {json}");
        let parsed: VoronoiLayout<Pixels> = serde_json::from_str(&json).unwrap_or_else(|_| panic!("deserializes"));
        assert_eq!(parsed, layout);
    }

    #[cfg(feature = "noise")]
    mod jittered_grid {
        use super::*;

        fn grid_layout(seed: Seed) -> VoronoiLayout<Pixels> {
            VoronoiLayout::jittered_grid(4, 3, seed, 1.0)
        }

        #[test]
        fn same_seed_same_layout() {
            let items = [item(10.0, 10.0), item(10.0, 10.0), item(10.0, 10.0)];
            let first = grid_layout(Seed(42)).arrange(bounds(), &items).expect("fits");
            let second = grid_layout(Seed(42)).arrange(bounds(), &items).expect("fits");
            assert_eq!(first, second, "deterministic per seed");
            let other = grid_layout(Seed(7)).arrange(bounds(), &items).expect("fits");
            assert_ne!(first, other, "a different seed jitters differently");
        }

        #[test]
        fn sites_stay_inside_the_bounds() {
            let diagram = grid_layout(Seed(1)).diagram(bounds(), 12);
            assert_eq!(diagram.sites.len(), 12, "4x3 grid materializes 12 sites");
            for site in &diagram.sites {
                assert!(bounds().contains(site));
            }
            for cell in &diagram.cells {
                assert!(!cell.polygon.is_empty());
            }
        }

        #[test]
        fn items_fit_the_grid() {
            let items: Vec<LayoutItem<Pixels>> = (0..6).map(|_| item(10.0, 10.0)).collect();
            let placements = grid_layout(Seed(9)).arrange(bounds(), &items).expect("6 of 12 sites used");
            assert_eq!(placements.len(), 6);
        }

        #[test]
        fn serde_roundtrip() {
            let layout = grid_layout(Seed(42)).relaxed(2);
            let json = serde_json::to_string(&layout).unwrap_or_else(|_| panic!("serializes"));
            let parsed: VoronoiLayout<Pixels> = serde_json::from_str(&json).unwrap_or_else(|_| panic!("deserializes"));
            assert_eq!(parsed, layout);
        }
    }

    #[test]
    fn partition_returns_the_cell_polygons() {
        // The Partition trait exposes the same cells `diagram`
        // carries - uniform with `Grid::partition` for consumers
        // drawing or hit-testing the tiling.
        let layout = layout(&[(100.0, 150.0), (300.0, 150.0), (200.0, 250.0)]);
        let cells = layout.partition(bounds(), 3);
        assert_eq!(cells.len(), 3);
        for (i, polygon) in cells.iter().enumerate() {
            assert_eq!(*polygon, layout.diagram(bounds(), 3).cells[i].polygon);
        }
    }
}
