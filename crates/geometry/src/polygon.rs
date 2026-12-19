//! `Polygon` - a closed ring of points.

use crate::HalfPlane;
use crate::Line;
use crate::Millimeters;
use crate::Projection;
use crate::Rect;
use crate::Segment;
use crate::SquareMillimeters;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;
use std::ops::Deref;

/// The miter cap for [`Polygon::offset`] corners - acute corners
/// may extend at most this many edge distances.
const MITER_CAP: f64 = 4.0;

/// A closed ring of points in unit `U`: footprints, block
/// outlines, park blobs - the last point connects back to the
/// first. Derefs to the `[Vec2]` slice so every `&[Vec2]`
/// geometry helper keeps working.
///
/// `Clone`/`PartialEq` are manual impls: the generic `U` only tags
/// the coordinate unit, so `Polygon<U>` must not derive bounds on `U`.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Polygon<U>(pub Vec<Vec2<U>>);

impl<U> Clone for Polygon<U> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<U> PartialEq for Polygon<U> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<U> Polygon<U> {
    /// A polygon from its vertex ring.
    pub fn new(points: Vec<Vec2<U>>) -> Self {
        Self(points)
    }

    /// Removes and returns the vertex at `index`.
    pub fn remove(&mut self, index: usize) -> Vec2<U> {
        self.0.remove(index)
    }
}

impl<U: Copy> Polygon<U> {
    /// Andrew's monotone chain: the counterclockwise convex hull of
    /// the unordered point set `points` - fewer than 3 points or a
    /// collinear set returns them unclosed, duplicates drop out.
    pub fn convex_hull(points: &[Vec2<U>]) -> Self {
        let mut sorted = points.to_vec();
        sorted.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        sorted.dedup();
        if sorted.len() < 3 {
            return Self::new(sorted);
        }
        let cross = |o: Vec2<U>, a: Vec2<U>, b: Vec2<U>| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
        let mut hull: Vec<Vec2<U>> = Vec::with_capacity(sorted.len() * 2);
        for &point in &sorted {
            while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0.0 {
                hull.pop();
            }
            hull.push(point);
        }
        let lower_len = hull.len();
        for &point in sorted.iter().rev().skip(1) {
            while hull.len() > lower_len && cross(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0.0 {
                hull.pop();
            }
            hull.push(point);
        }
        hull.pop();
        Self::new(hull)
    }

    /// The ring's edge segments - the last vertex connects back
    /// to the first.
    pub fn segments(&self) -> impl Iterator<Item = Segment<U>> + '_ {
        let points = &self.0;
        (0..points.len()).map(|i| Segment::new(points[i], points[(i + 1) % points.len()]))
    }

    /// The ring's vertex centroid (uniform vertex average).
    pub fn centroid(&self) -> Vec2<U> {
        let count = self.0.len().max(1) as f64;
        Vec2::new(self.0.iter().map(|p| p.x).sum::<f64>() / count, self.0.iter().map(|p| p.y).sum::<f64>() / count)
    }

    /// The area centroid of the ring (shoelace-weighted midpoint
    /// of the enclosed area) - the point Lloyd relaxation moves a
    /// Voronoi site to. Falls back to the vertex [`Self::centroid`]
    /// for degenerate (zero-area) rings.
    pub fn area_centroid(&self) -> Vec2<U> {
        let mut twice_signed_area = 0.0;
        let mut x = 0.0;
        let mut y = 0.0;
        for edge in self.segments() {
            let cross: f64 = edge.from.cross(&edge.to);
            twice_signed_area += cross;
            x += (edge.from.x + edge.to.x) * cross;
            y += (edge.from.y + edge.to.y) * cross;
        }
        if twice_signed_area.abs() <= f64::EPSILON {
            return self.centroid();
        }
        Vec2::new(x / (3.0 * twice_signed_area), y / (3.0 * twice_signed_area))
    }

    /// The axis-aligned bounding box of the vertex ring, or `None`
    /// for an empty ring.
    pub fn bounding_box(&self) -> Option<Rect<U>> {
        let mut iter = self.0.iter();
        let first = iter.next()?;
        let (mut min, mut max) = (*first, *first);
        for point in iter {
            min = Vec2::new(min.x.min(point.x), min.y.min(point.y));
            max = Vec2::new(max.x.max(point.x), max.y.max(point.y));
        }
        Some(min.rect(max - min))
    }

    /// Whether `point` lies strictly inside the ring (even-odd
    /// ray cast).
    pub fn contains(&self, point: &Vec2<U>) -> bool {
        let mut inside = false;
        for edge in self.segments() {
            let (a, b) = (edge.from, edge.to);
            let crosses_ray = (a.y > point.y) != (b.y > point.y);
            if crosses_ray && point.x < a.x + (b.x - a.x) * (point.y - a.y) / (b.y - a.y) {
                inside = !inside;
            }
        }
        inside
    }

    /// Whether the ring is simple - no two non-adjacent edges
    /// cross.
    pub fn is_simple(&self) -> bool {
        let edges: Vec<Segment<U>> = self.segments().collect();
        let n = edges.len();
        for i in 0..n {
            for j in (i + 2)..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                if edges[i].crosses(&edges[j]) {
                    return false;
                }
            }
        }
        true
    }

    /// Whether `segment` enters the ring: a strict edge crossing
    /// or an endpoint inside. Tangent grazes do not count.
    pub fn crossed(&self, segment: &Segment<U>) -> bool {
        self.segments().any(|edge| segment.crosses(&edge)) || self.contains(&segment.from) || self.contains(&segment.to)
    }

    /// Whether `other` overlaps the ring: an edge crossing or a
    /// vertex of either inside the other.
    pub fn overlaps(&self, other: &[Vec2<U>]) -> bool {
        let other = Polygon::new(other.to_vec());
        self.segments().any(|edge| other.segments().any(|other_edge| edge.crosses(&other_edge)))
            || self.iter().any(|p| other.contains(p))
            || other.iter().any(|p| self.contains(p))
    }

    /// Clips the ring against `half_plane` (Sutherland-Hodgman):
    /// returns the part inside, `None` when nothing of the ring
    /// remains. Convex rings stay convex - the operation Voronoi
    /// cell construction iterates over the bisector half-planes.
    pub fn clip(&self, half_plane: &HalfPlane<U>) -> Option<Polygon<U>> {
        const EPS: f64 = 1e-9;
        if self.0.is_empty() {
            return None;
        }
        let mut clipped = Vec::with_capacity(self.0.len() + 1);
        let count = self.0.len();
        for i in 0..count {
            let start = self.0[i];
            let end = self.0[(i + 1) % count];
            let start_distance = half_plane.signed_distance(&start);
            let end_distance = half_plane.signed_distance(&end);
            let start_inside = start_distance >= -EPS;
            let end_inside = end_distance >= -EPS;
            if end_inside {
                if !start_inside {
                    clipped.push(start + (end - start) * (start_distance / (start_distance - end_distance)));
                }
                clipped.push(end);
            } else if start_inside {
                clipped.push(start + (end - start) * (start_distance / (start_distance - end_distance)));
            }
        }
        if clipped.len() < 3 {
            return None;
        }
        Some(Polygon::new(clipped))
    }

    /// The ring without redundant vertices: every vertex sitting on
    /// the straight line through its two neighbors (within a
    /// `1e-9`-relative tolerance), or duplicated at one, is removed
    /// - `a---b---c` with `b` on segment `ac` collapses to `a---c`.
    ///
    /// Clipping pipelines produce such vertices: `clip` inserts
    /// bisector crossings in the middle of an edge, so a Voronoi
    /// cell carries collinear runs where its boundary follows a
    /// bounds edge. The shape is unchanged - only redundant ring
    /// points go. Strict consumers (a convex collider requiring
    /// every turn non-zero) call this before validating.
    ///
    /// Runs to a fixpoint: removing one vertex can align the next
    /// turn, so the scan repeats until nothing more drops. A ring
    /// below four vertices is returned untouched.
    pub fn without_collinear(&self) -> Polygon<U> {
        if self.0.len() < 4 {
            return self.clone();
        }
        let mut ring = self.0.clone();
        let mut removed = true;
        while removed && ring.len() > 3 {
            removed = false;
            for i in 0..ring.len() {
                let previous = ring[(i + ring.len() - 1) % ring.len()];
                let next = ring[(i + 1) % ring.len()];
                let first = ring[i] - previous;
                let second = next - ring[i];
                let scale = first.magnitude_f64() * second.magnitude_f64();
                let straight = scale < f64::EPSILON || (first.cross::<f64>(&second).abs() <= 1e-9 * scale && first.dot::<f64>(&second) > 0.0);
                if straight {
                    ring.remove(i);
                    removed = true;
                    break;
                }
            }
        }
        Polygon::new(ring)
    }
}

impl<U: Copy> Polygon<U> {
    /// The closest boundary point to `point` as `(edge index,
    /// projection)` - the polygon-level [`Segment::nearest`],
    /// identifying which edge holds it. `None` on an empty ring.
    pub fn nearest(&self, point: &Vec2<U>) -> Option<(usize, Projection<U>)> {
        self.segments()
            .enumerate()
            .filter_map(|(index, edge)| edge.nearest(point).map(|projection| (index, projection)))
            .min_by(|(_, a), (_, b)| a.point.distance_f64(point).total_cmp(&b.point.distance_f64(point)))
    }

    /// The normalized edge axes - for CCW rings each edge's inward
    /// normal (its [`Segment::unit_normal`]); degenerate edges yield
    /// a sub-ε axis `normalized()` passes through unchanged.
    pub fn edge_normals(&self) -> impl Iterator<Item = Vec2<U>> + '_ {
        self.segments().map(|edge| edge.unit_normal())
    }

    /// The edge most facing `normal` as `(index, segment)` - for CCW
    /// polygons the edge whose inward normal best aligns with
    /// `normal` (the SAT incident edge). `None` on an empty ring.
    pub fn incident_edge(&self, normal: Vec2<U>) -> Option<(usize, Segment<U>)> {
        self.segments()
            .enumerate()
            .map(|(index, edge)| (edge.unit_normal().dot::<f64>(&normal), index, edge))
            .max_by(|(a, _, _), (b, _, _)| a.total_cmp(b))
            .map(|(_, index, edge)| (index, edge))
    }
}

impl<U> Polygon<U>
where
    U: Copy + From<f64> + PartialOrd,
    f64: From<U>,
{
    /// Pulls each edge of the ring (positive signed area,
    /// interior left of each edge) `distances[i]` inward.
    /// Corner vertices are the intersections of the two offset
    /// edge lines, miter-capped. Not validated - the caller
    /// checks the result (area, containment).
    pub fn offset(&self, distances: &[f64]) -> Polygon<U> {
        let n = self.0.len();
        let mut lines = Vec::with_capacity(n);
        for (i, edge) in self.segments().enumerate() {
            let direction = edge.to - edge.from;
            let unit = direction.normalized();
            // Left normal points into the polygon (positive area).
            lines.push(Line::new(edge.from + unit.perpendicular() * distances[i], unit));
        }
        Polygon::new(
            (0..n)
                .map(|i| {
                    let previous = (i + n - 1) % n;
                    let (l1, l2) = (lines[previous], lines[i]);
                    let corner = self.0[i];
                    let distance = distances[previous].max(distances[i]);
                    // Near-parallel fallback: average the two
                    // normals - the bounded bisector inset.
                    let bisector = || {
                        let normal = l1.direction.perpendicular() * distances[previous] + l2.direction.perpendicular() * distances[i];
                        corner + normal * (distance / f64::from(normal.magnitude()).max(1e-9))
                    };
                    let Some(inset) = l1.intersect(&l2) else {
                        return bisector();
                    };
                    let miter = inset - corner;
                    if f64::from(miter.magnitude()) <= MITER_CAP * distance {
                        return inset;
                    }
                    // Overshot miter: acute corners legitimately run
                    // long in the bisector direction - cap them.
                    // Degenerate corners (near-180° vertices, e.g.
                    // a waypoint on a straight street) fly
                    // off sideways - there the bounded bisector
                    // inset is right.
                    let bis = bisector();
                    let miter_bisector = bis - corner;
                    let aligned = miter.dot::<f64>(&miter_bisector) / (f64::from(miter.magnitude()) * f64::from(miter_bisector.magnitude())).max(1e-9);
                    if aligned > 0.5 {
                        corner + miter * (MITER_CAP * distance / f64::from(miter.magnitude()))
                    } else {
                        bis
                    }
                })
                .collect(),
        )
    }

    /// The distance from `point` to the nearest ring edge - how
    /// far inside the polygon it sits; `deepest_point` maximizes
    /// it.
    pub fn clearance(&self, point: &Vec2<U>) -> U {
        self.segments()
            .map(|edge| edge.distance(point))
            .fold(U::from(f64::INFINITY), |a, b| if a < b { a } else { b })
    }
}

impl Polygon<Millimeters> {
    /// The shoelace signed area in mm² (positive =
    /// counter-clockwise in the coordinate frame).
    pub fn signed_area(&self) -> SquareMillimeters {
        self.segments()
            .map(|edge| edge.from.cross::<SquareMillimeters>(&edge.to))
            .sum::<SquareMillimeters>()
            * 0.5
    }

    /// Whether `point` lies inside the ring or on its boundary -
    /// [`Self::contains`] plus a tolerance for facade points
    /// riding on an outline edge.
    pub fn contains_or_touches(&self, point: &Vec2<Millimeters>) -> bool {
        const EDGE_EPS: Millimeters = Millimeters::new(0.06);
        if self.contains(point) {
            return true;
        }
        self.segments().any(|edge| {
            edge.interior_distance(point).is_some_and(|d| d < EDGE_EPS) || point.distance(&edge.from) < EDGE_EPS || point.distance(&edge.to) < EDGE_EPS
        })
    }

    /// The chord of the ring through `point` along `axis`: the
    /// segment between the nearest outline crossings bracketing
    /// `point` on the line `point + axis * t` - `None` when
    /// `point` sits outside.
    pub fn chord(&self, point: &Vec2<Millimeters>, axis: &Vec2<Millimeters>) -> Option<Segment<Millimeters>> {
        let epsilon = Millimeters::new(0.01);
        let (t_lo, t_hi) =
            self.segments()
                .filter_map(|edge| edge.param_on_line(point, axis))
                .fold((Millimeters::new(f64::MIN), Millimeters::INFINITY), |(lo, hi), t| {
                    (
                        if t < -epsilon { Millimeters::max(lo, t) } else { lo },
                        if t > epsilon { Millimeters::min(hi, t) } else { hi },
                    )
                });
        if !t_lo.as_f64().is_finite() || !t_hi.as_f64().is_finite() {
            return None;
        }
        Some(Segment::new(*point + *axis * t_lo.as_f64(), *point + *axis * t_hi.as_f64()))
    }

    /// The interior point with the largest clearance to the
    /// ring's edges (sampled on a 7x7 grid) - the spot a label
    /// sits best.
    pub fn deepest_point(&self) -> Option<Vec2<Millimeters>> {
        self.deepest(7, &[])
    }

    /// Like [`Self::deepest_point`], but skips candidates inside
    /// `avoid` polygons or within `AVOID_GAP` mm of their edges -
    /// so a district caption never lands on top of a park name.
    pub fn deepest_point_avoiding(&self, avoid: &[Polygon<Millimeters>]) -> Option<Vec2<Millimeters>> {
        self.deepest(9, avoid)
    }

    /// The grid-sampled deepest interior point, optionally
    /// blocking zones the caption must dodge.
    fn deepest(&self, steps: usize, avoid: &[Polygon<Millimeters>]) -> Option<Vec2<Millimeters>> {
        const AVOID_GAP: Millimeters = Millimeters::new(3.0);
        let blocked = |point: &Vec2<Millimeters>| {
            avoid
                .iter()
                .any(|polygon| polygon.contains(point) || polygon.segments().any(|edge| edge.interior_distance(point).is_some_and(|d| d < AVOID_GAP)))
        };
        let (min_x, max_x) = self.0.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p.x), hi.max(p.x)));
        let (min_y, max_y) = self.0.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));

        let mut best: Option<(Millimeters, Vec2<Millimeters>)> = None;
        for row in 1..steps {
            for col in 1..steps {
                let point = Vec2::new(min_x + (max_x - min_x) * row as f64 / steps as f64, min_y + (max_y - min_y) * col as f64 / steps as f64);
                if !self.contains(&point) || blocked(&point) {
                    continue;
                }
                let score = self.clearance(&point);
                if best.is_none_or(|(best_score, _)| score > best_score) {
                    best = Some((score, point));
                }
            }
        }
        best.map(|(_, point)| point)
    }
}

impl<'a, U> IntoIterator for &'a Polygon<U> {
    type Item = &'a Vec2<U>;
    type IntoIter = std::slice::Iter<'a, Vec2<U>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<U> Deref for Polygon<U> {
    type Target = [Vec2<U>];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<U> FromIterator<Vec2<U>> for Polygon<U> {
    fn from_iter<I: IntoIterator<Item = Vec2<U>>>(iter: I) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<U> From<Vec<Vec2<U>>> for Polygon<U> {
    fn from(points: Vec<Vec2<U>>) -> Self {
        Self::new(points)
    }
}

impl<U> From<Polygon<U>> for Vec<Vec2<U>> {
    fn from(polygon: Polygon<U>) -> Self {
        polygon.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 10mm square, counter-clockwise (positive signed area).
    fn square() -> Polygon<Millimeters> {
        Polygon::new(vec![Vec2::ZERO, Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0), Vec2::new(0.0, 10.0)])
    }

    #[test]
    fn segments_close_the_ring() {
        let segments: Vec<Segment<Millimeters>> = square().segments().collect();
        assert_eq!(segments.len(), 4);
        assert_eq!(segments[3], Segment::new(Vec2::new(0.0, 10.0), Vec2::ZERO));
    }

    #[test]
    fn signed_area_counts_ccw_positively() {
        assert_eq!(square().signed_area(), SquareMillimeters::new(100.0));
        let mut ring = square().0;
        ring.reverse();
        assert_eq!(Polygon::<Millimeters>::new(ring).signed_area(), SquareMillimeters::new(-100.0));
    }

    #[test]
    fn centroid_averages_the_vertices() {
        assert_eq!(square().centroid(), Vec2::new(5.0, 5.0));
    }

    #[test]
    fn contains_distinguishes_inside_from_outside() {
        assert!(square().contains(&Vec2::new(5.0, 5.0)));
        assert!(!square().contains(&Vec2::new(15.0, 5.0)));
        assert!(!square().contains(&Vec2::new(-1.0, 5.0)));
    }

    #[test]
    fn contains_or_touches_accepts_the_boundary() {
        assert!(square().contains_or_touches(&Vec2::new(0.0, 5.0)));
        assert!(square().contains_or_touches(&Vec2::new(10.0, 10.0)));
        assert!(!square().contains_or_touches(&Vec2::new(-1.0, 5.0)));
    }

    #[test]
    fn is_simple_rejects_a_bowtie() {
        let bowtie = Polygon::<Millimeters>::new(vec![Vec2::ZERO, Vec2::new(10.0, 10.0), Vec2::new(10.0, 0.0), Vec2::new(0.0, 10.0)]);
        assert!(square().is_simple());
        assert!(!bowtie.is_simple());
    }

    #[test]
    fn crossed_detects_entries_and_inside_segments() {
        let entering = Segment::new(Vec2::new(-5.0, 5.0), Vec2::new(5.0, 5.0));
        let inside = Segment::new(Vec2::new(2.0, 5.0), Vec2::new(8.0, 5.0));
        let outside = Segment::new(Vec2::new(-5.0, 20.0), Vec2::new(15.0, 20.0));
        assert!(square().crossed(&entering));
        assert!(square().crossed(&inside), "a segment fully inside crosses");
        assert!(!square().crossed(&outside));
    }

    #[test]
    fn overlaps_detects_intersection_and_containment() {
        let overlapping = vec![Vec2::new(5.0, 5.0), Vec2::new(15.0, 5.0), Vec2::new(15.0, 15.0), Vec2::new(5.0, 15.0)];
        let nested = vec![Vec2::new(2.0, 2.0), Vec2::new(4.0, 2.0), Vec2::new(4.0, 4.0), Vec2::new(2.0, 4.0)];
        let far = vec![Vec2::new(20.0, 20.0), Vec2::new(30.0, 20.0), Vec2::new(30.0, 30.0), Vec2::new(20.0, 30.0)];
        assert!(square().overlaps(&overlapping));
        assert!(square().overlaps(&nested));
        assert!(!square().overlaps(&far));
    }

    #[test]
    fn remove_extracts_the_vertex() {
        let mut polygon = square();
        assert_eq!(polygon.remove(1), Vec2::new(10.0, 0.0));
        assert_eq!(polygon.len(), 3);
    }

    #[test]
    fn offset_shrinks_the_ring_inward() {
        let inset = square().offset(&[1.0, 1.0, 1.0, 1.0]);
        assert_eq!(inset.len(), 4);
        assert!(inset.contains(&Vec2::new(5.0, 5.0)));
        assert!(!inset.contains(&Vec2::new(0.5, 5.0)), "the 1mm band is cut off");
        assert_eq!(inset.signed_area(), SquareMillimeters::new(64.0));
    }

    #[test]
    fn clearance_measures_the_edge_distance() {
        assert_eq!(square().clearance(&Vec2::new(5.0, 5.0)), Millimeters::new(5.0));
        assert!(square().clearance(&Vec2::new(1.0, 5.0)) < Millimeters::new(5.0));
    }

    #[test]
    fn deepest_point_sits_inside_with_margin() {
        let point = square().deepest_point().unwrap_or_else(|| panic!("a square has an interior"));
        assert!(square().contains(&point));
        assert!(square().clearance(&point) > Millimeters::new(2.0));
    }

    #[test]
    fn deepest_point_avoids_the_blocked_zone() {
        let avoid = vec![Polygon::<Millimeters>::new(vec![
            Vec2::new(4.0, 4.0),
            Vec2::new(6.0, 4.0),
            Vec2::new(6.0, 6.0),
            Vec2::new(4.0, 6.0),
        ])];
        let point = square().deepest_point_avoiding(&avoid).unwrap_or_else(|| panic!("room remains"));
        assert!(square().contains(&point));
        assert!(!avoid[0].contains(&point), "the caption dodges the park");
    }

    #[test]
    fn without_collinear_drops_mid_edge_points() {
        // A square with redundant midpoints on two edges.
        let polygon = Polygon::new(vec![
            Vec2::<()>::ZERO,
            Vec2::new(4.0, 0.0),
            Vec2::new(8.0, 0.0),
            Vec2::new(8.0, 8.0),
            Vec2::new(4.0, 8.0),
            Vec2::new(0.0, 8.0),
        ]);
        let clean = polygon.without_collinear();
        assert_eq!(clean.0, vec![Vec2::ZERO, Vec2::new(8.0, 0.0), Vec2::new(8.0, 8.0), Vec2::new(0.0, 8.0)]);
    }

    #[test]
    fn without_collinear_keeps_concave_turns() {
        // An L-shape stays six-vertexed - only straight runs drop.
        let polygon = Polygon::new(vec![
            Vec2::<()>::ZERO,
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 2.0),
            Vec2::new(2.0, 2.0),
            Vec2::new(2.0, 4.0),
            Vec2::new(0.0, 4.0),
        ]);
        assert_eq!(polygon.without_collinear().len(), 6);
    }

    #[test]
    fn clip_keeps_the_inside_half() {
        let right = HalfPlane::new(Vec2::new(5.0, 0.0), Vec2::new(1.0, 0.0));
        let clipped = square().clip(&right).unwrap_or_else(|| panic!("a square cut in half remains"));
        assert_eq!(clipped.signed_area().abs(), SquareMillimeters::new(50.0));
        assert!(clipped.contains(&Vec2::new(7.5, 5.0)));
        assert!(!clipped.contains(&Vec2::new(2.5, 5.0)));
    }

    #[test]
    fn clip_drops_a_fully_outside_ring() {
        let far_right = HalfPlane::new(Vec2::new(20.0, 0.0), Vec2::new(1.0, 0.0));
        assert_eq!(square().clip(&far_right), None);
    }

    #[test]
    fn area_centroid_weighs_by_area_not_vertices() {
        // Trapezoid: vertex centroid (2, 1) differs from the area centroid (5/3, 13/12).
        let trapezoid = Polygon::<Millimeters>::new(vec![Vec2::ZERO, Vec2::new(4.0, 0.0), Vec2::new(4.0, 1.0), Vec2::new(0.0, 3.0)]);
        let centroid = trapezoid.area_centroid();
        assert!((centroid.x - 5.0 / 3.0).abs() < 1e-9 && (centroid.y - 13.0 / 12.0).abs() < 1e-9);
        assert_eq!(square().area_centroid(), Vec2::new(5.0, 5.0));
    }

    #[test]
    fn chord_brackets_the_point() {
        let chord = square().chord(&Vec2::new(5.0, 5.0), &Vec2::new(1.0, 0.0));
        assert_eq!(chord, Some(Segment::new(Vec2::new(0.0, 5.0), Vec2::new(10.0, 5.0))));
        assert_eq!(square().chord(&Vec2::new(20.0, 5.0), &Vec2::new(1.0, 0.0)), None);
    }

    #[test]
    fn convex_hull_wraps_unordered_points() {
        // Interior and edge points drop; the four corners form a
        // counterclockwise ring regardless of input order.
        let points = [
            Vec2::<()>::new(10.0, 10.0),
            Vec2::new(5.0, 5.0),
            Vec2::ZERO,
            Vec2::new(5.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(0.0, 10.0),
        ];
        let hull = Polygon::convex_hull(&points);
        assert_eq!(hull.0, vec![Vec2::ZERO, Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0), Vec2::new(0.0, 10.0)]);
        assert!(hull.is_simple());
    }

    #[test]
    fn convex_hull_dedups_points() {
        let points = [Vec2::<()>::ZERO, Vec2::new(1.0, 0.0), Vec2::ZERO, Vec2::new(0.5, 1.0)];
        assert_eq!(Polygon::convex_hull(&points).len(), 3);
    }

    #[test]
    fn convex_hull_returns_degenerate_sets_unclosed() {
        let pair = [Vec2::<()>::ZERO, Vec2::new(1.0, 0.0)];
        assert_eq!(Polygon::convex_hull(&pair).len(), 2);
        let collinear = [Vec2::<()>::ZERO, Vec2::new(1.0, 0.0), Vec2::new(2.0, 0.0), Vec2::new(3.0, 0.0)];
        assert_eq!(Polygon::convex_hull(&collinear).len(), 2);
    }
}
