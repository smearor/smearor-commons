//! The [`Sankey`] spec — a multi-column flow diagram: node bars on
//! column edges connected by Bezier ribbons whose height encodes the
//! flow value.

use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

use super::SankeyEdge;
use super::SankeyNode;
use super::SankeyRibbon;

/// Ribbon-boundary sample count per curve — matches
/// [`crate::ops::BEZIER_SUBDIVISIONS`] fidelity.
const RIBBON_SUBDIVISIONS: usize = 32;

/// A Sankey flow diagram: `nodes` stacked on evenly spaced columns,
/// `edges` connecting them as translucent Bezier ribbons.
///
/// Heights derive from `value` shares — the column with the largest
/// total (plus its `node_gap` stacking) fills `bounds` vertically, so
/// the diagram scales itself to the biggest stage. Edges attach in
/// `edges` order: per node, outgoing ribbons stack top-down on its
/// right edge, incoming on its left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sankey<'a> {
    /// Bounding box columns span — node bars and labels stay inside.
    pub bounds: Rect<Pixels>,
    /// Node bar width in pixels.
    pub node_width: Pixels,
    /// Vertical gap between stacked nodes of one column.
    pub node_gap: Pixels,
    /// Alpha composited onto every ribbon (nodes stay opaque).
    pub edge_alpha: Alpha,
    /// Nodes in stacking order per column.
    pub nodes: &'a [SankeyNode<'a>],
    /// Flow edges; invalid indices are skipped at draw time.
    pub edges: &'a [SankeyEdge],
    /// Optional node labels: `Some((font_size, color))` draws each
    /// node's `label` beside its bar, `None` omits text entirely.
    pub labels: Option<(Pixels<f32>, Color<f64>)>,
}

impl<'a> Sankey<'a> {
    /// Creates a sankey over `bounds` with the given parts.
    pub fn new(
        bounds: Rect<Pixels>,
        node_width: Pixels,
        node_gap: Pixels,
        edge_alpha: impl Into<Alpha>,
        nodes: &'a [SankeyNode<'a>],
        edges: &'a [SankeyEdge],
    ) -> Self {
        Self {
            bounds,
            node_width,
            node_gap,
            edge_alpha: edge_alpha.into(),
            nodes,
            edges,
            labels: None,
        }
    }

    /// Draws each node's `label` beside its bar at `font_size` in
    /// `color` — right of the bar, left for the last column so the
    /// text stays inside `bounds`.
    pub fn with_labels(mut self, font_size: Pixels<f32>, color: Color<f64>) -> Self {
        self.labels = Some((font_size, color));
        self
    }

    /// The column count — highest `SankeyNode::column` plus one.
    pub fn column_count(&self) -> usize {
        self.nodes.iter().map(|node| node.column.as_usize()).max().map(|count| count + 1).unwrap_or(0)
    }

    /// Pixels per flow unit: the column needing the most room —
    /// node values scaled plus `node_gap` stacking — fits `bounds`
    /// vertically. Zero or negative totals yield `0` — nothing
    /// measurable to draw.
    pub fn flow_scale(&self) -> f64 {
        let mut scale = f64::INFINITY;
        for column in 0..self.column_count() {
            let mut total = 0.0_f64;
            let mut count = 0_usize;
            for node in self.nodes.iter().filter(|node| node.column.as_usize() == column) {
                total += node.value.non_negative();
                count += 1;
            }
            if total > 0.0 {
                let gaps = self.node_gap.as_f64() * count.saturating_sub(1) as f64;
                scale = scale.min((self.bounds.height() - gaps) / total);
            }
        }
        if scale.is_finite() { scale.max(0.0) } else { 0.0 }
    }

    /// The x of a column's node-bar left edge — columns spread evenly
    /// across `bounds` minus the bar width.
    fn column_x(&self, column: usize) -> f64 {
        let columns = self.column_count();
        if columns < 2 {
            return self.bounds.min.x;
        }
        self.bounds.min.x + (self.bounds.width() - self.node_width.as_f64()) * column as f64 / (columns - 1) as f64
    }

    /// A node's bar rectangle — `value` scaled via [`Self::flow_scale`],
    /// stacked top-down inside its column in `nodes` order.
    pub fn node_rect(&self, index: usize) -> Option<Rect<Pixels>> {
        let node = self.nodes.get(index)?;
        let scale = self.flow_scale();
        let mut y = self.bounds.min.y;
        for other in self.nodes.iter().take(index).filter(|other| other.column == node.column) {
            y += other.value.non_negative() * scale + self.node_gap.as_f64();
        }
        Some(Rect::new(
            Vec2::new(self.column_x(node.column.as_usize()), y),
            Vec2::new(self.node_width.as_f64(), node.value.non_negative() * scale),
        ))
    }

    /// Per-edge ribbon geometry — returned in `edges` order, invalid
    /// edges yield `None`. Anchors stack: each node's outgoing
    /// ribbons occupy its right edge top-down in `edges` order,
    /// incoming on the left.
    pub fn edge_ribbons(&self) -> Vec<Option<SankeyRibbon>> {
        let scale = self.flow_scale();
        let mut out_cursors: Vec<f64> = vec![0.0; self.nodes.len()];
        let mut in_cursors: Vec<f64> = vec![0.0; self.nodes.len()];
        self.edges
            .iter()
            .map(|edge| {
                let from = self.nodes.get(edge.from.as_usize())?;
                let to = self.nodes.get(edge.to.as_usize())?;
                if from.column >= to.column {
                    return None;
                }
                let height = edge.value.non_negative() * scale;
                let from_rect = self.node_rect(edge.from.as_usize())?;
                let to_rect = self.node_rect(edge.to.as_usize())?;
                let source = Vec2::new(from_rect.min.x + from_rect.width(), from_rect.min.y + out_cursors[edge.from.as_usize()]);
                let sink = Vec2::new(to_rect.min.x, to_rect.min.y + in_cursors[edge.to.as_usize()]);
                out_cursors[edge.from.as_usize()] += height;
                in_cursors[edge.to.as_usize()] += height;
                Some(SankeyRibbon {
                    source,
                    sink,
                    height: Pixels::new(height),
                })
            })
            .collect()
    }

    /// One edge's ribbon polygon: an S-curve band from the source
    /// node's right edge to the sink's left, `edge.value` thick.
    /// Cubic Bezier boundaries with horizontal tangents — the
    /// canonical sankey ribbon shape.
    pub fn edge_polygon(&self, index: usize) -> Option<Polygon<Pixels>> {
        let SankeyRibbon { source, sink, height } = self.edge_ribbons().into_iter().nth(index)??;
        let mid_x = (source.x + sink.x) / 2.0;
        let cubic = |from: Vec2<Pixels>, to: Vec2<Pixels>, t: f64| {
            let p1 = Vec2::<Pixels>::new(mid_x, from.y);
            let p2 = Vec2::<Pixels>::new(mid_x, to.y);
            let u = 1.0 - t;
            from * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + to * (t * t * t)
        };
        let sink_bottom = Vec2::<Pixels>::new(sink.x, sink.y + height.as_f64());
        let source_bottom = Vec2::<Pixels>::new(source.x, source.y + height.as_f64());
        let top = (0..=RIBBON_SUBDIVISIONS).map(|i| cubic(source, sink, i as f64 / RIBBON_SUBDIVISIONS as f64));
        let bottom = (0..=RIBBON_SUBDIVISIONS)
            .rev()
            .map(|i| cubic(source_bottom, sink_bottom, i as f64 / RIBBON_SUBDIVISIONS as f64));
        Some(Polygon::new(top.chain(bottom).collect()))
    }

    /// A node label's baseline origin — right of the bar, or left of
    /// it for the last column so text stays inside `bounds`.
    /// `font_size` approximates the vertical centering.
    pub fn label_origin(&self, index: usize, font_size: Pixels<f32>) -> Option<Vec2<Pixels>> {
        let node = self.nodes.get(index)?;
        let rect = self.node_rect(index)?;
        let baseline_y = rect.min.y + rect.height() / 2.0 + font_size.as_f64() / 3.0;
        let columns = self.column_count();
        let x = if node.column.as_usize() + 1 >= columns {
            rect.min.x - 6.0
        } else {
            rect.min.x + rect.width() + 6.0
        };
        Some(Vec2::new(x, baseline_y))
    }
}

#[cfg(test)]
mod tests {
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::Vec2;

    use super::Sankey;
    use super::SankeyEdge;
    use super::SankeyNode;

    const GRAY: Color<f64> = Color::<f64>::new(0.5, 0.5, 0.5);
    const RED: Color<f64> = Color::<f64>::new(0.8, 0.2, 0.2);

    fn sankey<'a>(nodes: &'a [SankeyNode<'a>], edges: &'a [SankeyEdge]) -> Sankey<'a> {
        Sankey::new(Rect::new(Vec2::new(0.0, 0.0), Vec2::new(400.0, 100.0)), 12.0.into(), 8.0.into(), 0.4, nodes, edges)
    }

    #[test]
    fn fullest_column_fills_the_bounds() {
        let nodes = [
            SankeyNode {
                column: 0.into(),
                value: 10.0.into(),
                color: GRAY,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 6.0.into(),
                color: RED,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 4.0.into(),
                color: GRAY,
                label: None,
            },
        ];
        let sankey = sankey(&nodes, &[]);
        // Column 1: 10 units + one 8 px gap -> (100-8)/10 = 9.2 px/unit.
        let scale = sankey.flow_scale();
        assert!((scale - 9.2).abs() < 1e-9);
    }

    #[test]
    fn node_rects_stack_in_order() {
        let nodes = [
            SankeyNode {
                column: 0.into(),
                value: 10.0.into(),
                color: GRAY,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 6.0.into(),
                color: RED,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 4.0.into(),
                color: GRAY,
                label: None,
            },
        ];
        let sankey = sankey(&nodes, &[]);
        let first = sankey.node_rect(1).unwrap();
        let second = sankey.node_rect(2).unwrap();
        assert!((second.min.y - (first.min.y + first.height() + 8.0)).abs() < 1e-9);
        let zeroth = sankey.node_rect(0).unwrap();
        assert!(zeroth.min.x < first.min.x); // later column sits right
        assert_eq!(zeroth.min.y, 0.0);
    }

    #[test]
    fn edge_ribbons_stack_on_the_node_edges() {
        let nodes = [
            SankeyNode {
                column: 0.into(),
                value: 10.0.into(),
                color: GRAY,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 6.0.into(),
                color: RED,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 4.0.into(),
                color: GRAY,
                label: None,
            },
        ];
        let edges = [
            SankeyEdge {
                from: 0.into(),
                to: 1.into(),
                value: 6.0.into(),
                color: None,
            },
            SankeyEdge {
                from: 0.into(),
                to: 2.into(),
                value: 4.0.into(),
                color: None,
            },
        ];
        let sankey = sankey(&nodes, &edges);
        let ribbons = sankey.edge_ribbons();
        let a = ribbons[0].unwrap();
        let b = ribbons[1].unwrap();
        // Outgoing edges stack top-down on the source's right edge.
        assert!((b.source.y - (a.source.y + a.height.as_f64())).abs() < 1e-9);
        assert_eq!(a.source.x, b.source.x);
        // Each ribbon lands on its own sink node's top edge.
        assert!(b.sink.y > a.sink.y);
        assert!(b.height.as_f64() > 0.0);
    }

    #[test]
    fn backward_and_invalid_edges_are_skipped() {
        let nodes = [
            SankeyNode {
                column: 0.into(),
                value: 10.0.into(),
                color: GRAY,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 6.0.into(),
                color: RED,
                label: None,
            },
        ];
        let edges = [
            SankeyEdge {
                from: 1.into(),
                to: 0.into(),
                value: 3.0.into(),
                color: None,
            },
            SankeyEdge {
                from: 0.into(),
                to: 9.into(),
                value: 3.0.into(),
                color: None,
            },
            SankeyEdge {
                from: 0.into(),
                to: 1.into(),
                value: 3.0.into(),
                color: None,
            },
        ];
        let sankey = sankey(&nodes, &edges);
        let ribbons = sankey.edge_ribbons();
        assert!(ribbons[0].is_none());
        assert!(ribbons[1].is_none());
        assert!(ribbons[2].is_some());
    }

    #[test]
    fn ribbon_polygon_is_closed_band() {
        let nodes = [
            SankeyNode {
                column: 0.into(),
                value: 10.0.into(),
                color: GRAY,
                label: None,
            },
            SankeyNode {
                column: 1.into(),
                value: 6.0.into(),
                color: RED,
                label: None,
            },
        ];
        let edges = [SankeyEdge {
            from: 0.into(),
            to: 1.into(),
            value: 6.0.into(),
            color: None,
        }];
        let sankey = sankey(&nodes, &edges);
        let polygon = sankey.edge_polygon(0).unwrap();
        // Top curve + reversed bottom curve, 33 samples each side.
        assert_eq!(polygon.len(), 66);
        assert_eq!(polygon[0].x, polygon[65].x);
    }

    #[test]
    fn empty_diagram_scales_zero() {
        let sankey = sankey(&[], &[]);
        assert_eq!(sankey.column_count(), 0);
        assert_eq!(sankey.flow_scale(), 0.0);
        assert!(sankey.edge_ribbons().is_empty());
    }

    #[test]
    fn last_column_labels_left_of_the_bar() {
        let nodes = [
            SankeyNode {
                column: 0.into(),
                value: 10.0.into(),
                color: GRAY,
                label: Some("in"),
            },
            SankeyNode {
                column: 1.into(),
                value: 6.0.into(),
                color: RED,
                label: Some("out"),
            },
        ];
        let sankey = sankey(&nodes, &[]);
        let font: smearor_commons_geometry::Pixels<f32> = 10.0.into();
        let left = sankey.label_origin(0, font).unwrap();
        let right = sankey.label_origin(1, font).unwrap();
        let bar0 = sankey.node_rect(0).unwrap();
        let bar1 = sankey.node_rect(1).unwrap();
        assert!(left.x > bar0.min.x + bar0.width());
        assert!(right.x < bar1.min.x);
    }
}
