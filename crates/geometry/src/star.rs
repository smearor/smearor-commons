use crate::Circle;
use crate::Fraction;
use crate::Polygon;
use crate::Rect;
use crate::RotationRad;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;
use std::f64::consts::PI;
use std::f64::consts::TAU;

/// A regular star tagged with its coordinate unit `U` and numeric
/// component type `T`: `spikes` tips on the `outer` circle
/// alternating with `spikes` valleys on the `inner` circle, the
/// first tip aimed at `angle`. Valleys sit halfway between tip
/// bearings - the symmetric silhouette a `5`-spike star shares
/// with the classic five-pointed star.
///
/// `T` defaults to `f64` for domain math. The type is a technical
/// primitive without validation: `spikes` should be at least `2`
/// and `inner < outer`, stricter bounds belong to consumer
/// wrappers.
#[derive(Debug, Serialize, Deserialize)]
pub struct Star<U = (), T = f64> {
    /// The center point.
    pub center: Vec2<U, T>,
    /// The number of tips - the outline has `2 * spikes` vertices
    /// alternating between `outer` and `inner`.
    pub spikes: usize,
    /// The circumradius - distance from `center` to each tip.
    pub outer: T,
    /// The valley radius - distance from `center` to each valley.
    pub inner: T,
    /// The bearing of the first tip.
    pub angle: RotationRad,
}

impl<U, T: Copy> Copy for Star<U, T> {}

impl<U, T: Clone> Clone for Star<U, T> {
    fn clone(&self) -> Self {
        Self::new(self.center.clone(), self.spikes, self.outer.clone(), self.inner.clone(), self.angle)
    }
}

impl<U, T: PartialEq> PartialEq for Star<U, T> {
    fn eq(&self, other: &Self) -> bool {
        self.center == other.center && self.spikes == other.spikes && self.outer == other.outer && self.inner == other.inner && self.angle == other.angle
    }
}

impl<U, T> Star<U, T> {
    /// Creates a star from its center, spike count, both radii and
    /// the bearing of the first tip.
    pub const fn new(center: Vec2<U, T>, spikes: usize, outer: T, inner: T, angle: RotationRad) -> Self {
        Self {
            center,
            spikes,
            outer,
            inner,
            angle,
        }
    }
}

impl<U> Star<U, f64> {
    /// The `2 * spikes` vertices in order - even indices are tips
    /// on the `outer` circle at `angle + i * TAU / spikes`, odd
    /// indices valleys on the `inner` circle halfway between two
    /// tip bearings.
    pub fn vertices(&self) -> Vec<Vec2<U, f64>> {
        let step = TAU / self.spikes as f64;
        (0..2 * self.spikes)
            .map(|index| {
                let (radius, bearing) = if index % 2 == 0 {
                    (self.outer, self.angle.as_f64() + (index / 2) as f64 * step)
                } else {
                    (self.inner, self.angle.as_f64() + ((index / 2) as f64 + 0.5) * step)
                };
                self.center + Vec2::from_polar(radius, RotationRad::new(bearing))
            })
            .collect()
    }

    /// The star as a generic closed [`Polygon`] - the bridge to
    /// ring algorithms like `segments` and `offset`.
    pub fn to_polygon(&self) -> Polygon<U> {
        Polygon::new(self.vertices())
    }

    /// Whether `point` lies inside the star - the boundary counts
    /// as inside. The star is not convex, so this delegates to the
    /// polygon's ray cast rather than a half-plane test.
    /// `U: Copy` is the bound `Polygon::contains` requires -
    /// without it the call would silently resolve to the
    /// `Deref`'d slice `contains` (element membership), not the
    /// ray cast.
    pub fn contains(&self, point: &Vec2<U, f64>) -> bool
    where
        U: Copy,
    {
        self.to_polygon().contains(point)
    }

    /// The axis-aligned bounding box - extent of all `2 * spikes`
    /// vertices.
    pub fn bounding_box(&self) -> Rect<U, f64> {
        let mut min = self.center;
        let mut max = self.center;
        for vertex in self.vertices() {
            min = Vec2::new(min.x.min(vertex.x), min.y.min(vertex.y));
            max = Vec2::new(max.x.max(vertex.x), max.y.max(vertex.y));
        }
        Rect::new(min, max - min)
    }

    /// The largest star centered in `bounds` with the same
    /// silhouette - `inner_ratio` gives the valley radius as a
    /// fraction of `outer` (`0.45` is the classic five-pointed
    /// proportion).
    pub fn inscribed_in(bounds: &Rect<U, f64>, spikes: usize, inner_ratio: Fraction, angle: RotationRad) -> Self {
        let unit = Star::<(), f64>::new(Vec2::new(0.0, 0.0), spikes, 1.0, inner_ratio.as_f64(), angle);
        let (mut max_x, mut max_y) = (0.0_f64, 0.0_f64);
        for vertex in unit.vertices() {
            max_x = max_x.max(vertex.x.abs());
            max_y = max_y.max(vertex.y.abs());
        }
        let outer = (bounds.width() / 2.0 / max_x).min(bounds.height() / 2.0 / max_y);
        Self::new(bounds.center(), spikes, outer, outer * inner_ratio.as_f64(), angle)
    }

    /// The outline's length - `2 * spikes` equal edges, each by
    /// the law of cosines over the half-step angle `pi / spikes`
    /// between a tip and its neighboring valleys. The caller picks
    /// the length type `P` (like [`Circle::area`]'s product type):
    /// `Distance<Pixels>` for `Star<Pixels>`, `f64` for unit-free
    /// math.
    pub fn perimeter<P: From<f64>>(&self) -> P {
        let edge = (self.outer * self.outer + self.inner * self.inner - 2.0 * self.outer * self.inner * (PI / self.spikes as f64).cos()).sqrt();
        P::from(2.0 * self.spikes as f64 * edge)
    }

    /// The enclosed area - `spikes` times the two triangles
    /// (`center`, tip, valley) and (`center`, valley, next tip)
    /// each spike spans: `spikes * outer * inner * sin(pi /
    /// spikes)`. The caller picks the area type `P` -
    /// `SquareMillimeters` for `Star<Millimeters>`, `f64` for
    /// unit-free math.
    pub fn area<P: From<f64>>(&self) -> P {
        P::from(self.spikes as f64 * self.outer * self.inner * (PI / self.spikes as f64).sin())
    }

    /// The circle through the valleys - the largest disc fully
    /// inside the star, useful as a broad-phase hit region.
    pub fn inscribed_circle(&self) -> Circle<U, f64> {
        Circle::new(self.center, self.inner)
    }

    /// The circle through the tips - the smallest disc covering
    /// the whole star.
    pub fn circumscribed_circle(&self) -> Circle<U, f64> {
        Circle::new(self.center, self.outer)
    }

    /// How far the outline extends along `direction` measured from
    /// `center` - the exact support function: the largest
    /// projection of any vertex. The caller picks the length type
    /// `P` - `Distance<Pixels>` for `Star<Pixels>`, `f64` for
    /// unit-free math.
    pub fn support<P: From<f64>>(&self, direction: RotationRad) -> P {
        let (sin, cos) = direction.sin_cos();
        let ray = Vec2::<U>::new(cos, sin);
        P::from(self.vertices().iter().map(|vertex| (*vertex - self.center).dot(&ray)).fold(0.0, f64::max))
    }
}

#[cfg(test)]
mod tests {
    use super::Star;
    use crate::RotationRad;
    use crate::Vec2;
    use std::f64::consts::FRAC_PI_2;

    /// A five-spike star has ten vertices alternating between the
    /// radii, the first tip on its bearing.
    #[test]
    fn vertices_alternate_between_the_radii() {
        let star = Star::new(Vec2::<()>::new(0.0, 0.0), 5, 100.0, 40.0, RotationRad::ZERO);
        let vertices = star.vertices();
        assert_eq!(vertices.len(), 10);
        assert!((vertices[0].x - 100.0).abs() < 1e-9 && vertices[0].y.abs() < 1e-9);
        assert!((vertices[0].distance_f64(&vertices[2]) - vertices[0].distance_f64(&vertices[8])).abs() < 1e-9);
        let inner_norm = vertices[1].x.hypot(vertices[1].y);
        assert!((inner_norm - 40.0).abs() < 1e-9);
    }

    /// The first valley sits halfway between the first two tips -
    /// the symmetric silhouette.
    #[test]
    fn valleys_sit_between_tip_bearings() {
        let star = Star::new(Vec2::<()>::new(0.0, 0.0), 5, 100.0, 40.0, RotationRad::ZERO);
        let vertices = star.vertices();
        let valley_bearing = vertices[1].y.atan2(vertices[1].x);
        assert!((valley_bearing - std::f64::consts::TAU / 10.0).abs() < 1e-9);
    }

    /// Aimed at `90°` the first tip stands straight up.
    #[test]
    fn angle_aims_the_first_tip() {
        let star = Star::new(Vec2::<()>::new(1.0, 2.0), 5, 50.0, 40.0, RotationRad::new(FRAC_PI_2));
        let tip = star.vertices()[0];
        assert!((tip.x - 1.0).abs() < 1e-9 && (tip.y - 52.0).abs() < 1e-9);
    }

    /// `to_polygon` yields the same outline.
    #[test]
    fn to_polygon_yields_the_ring() {
        let star = Star::new(Vec2::<()>::new(1.0, 2.0), 5, 50.0, 40.0, RotationRad::ZERO);
        let polygon = star.to_polygon();
        assert_eq!(polygon.0.len(), 10);
        assert_eq!(polygon.0[0], star.vertices()[0]);
    }

    /// `contains` accepts tips, valleys and the center but rejects
    /// the concave gaps between tips.
    #[test]
    fn contains_distinguishes_the_concave_gaps() {
        let star = Star::new(Vec2::<()>::new(0.0, 0.0), 5, 100.0, 20.0, RotationRad::ZERO);
        assert!(star.contains(&Vec2::new(0.0, 0.0)));
        assert!(star.contains(&Vec2::new(50.0, 0.0)));
        // Between the valley at 36° and the tip at 72°, at radius
        // 60: past the valley->tip chord - inside the concave
        // notch. (Points exactly on a tip/valley bearing cross the
        // outline at a vertex - a degenerate ray cast.)
        let gap = Vec2::from_polar(60.0, RotationRad::new(50.0_f64.to_radians()));
        assert!(!star.contains(&gap));
        assert!(star.contains(&star.inscribed_circle().center));
        assert!(star.inscribed_circle().contains(&Vec2::new(10.0, 0.0)));
    }

    /// The bounding box spans every vertex, no more.
    #[test]
    fn bounding_box_spans_the_vertices() {
        let star = Star::new(Vec2::<()>::new(5.0, 5.0), 5, 100.0, 40.0, RotationRad::ZERO);
        let bounds = star.bounding_box();
        // Aimed at 0° the star is vertically symmetric but leans
        // right: min_x is a tip at 144°/216°, not `-outer`.
        assert!((bounds.min.x - (5.0 - 100.0 * 0.809_016_994_374_947_5)).abs() < 1e-9);
        assert!((bounds.min.x + bounds.width() - 105.0).abs() < 1e-9);
        assert!((bounds.height() - 200.0 * 0.951_056_516_295_153_5).abs() < 1e-9);
        for vertex in star.vertices() {
            assert!(vertex.x >= bounds.min.x - 1e-9 && vertex.x <= bounds.min.x + bounds.width() + 1e-9);
            assert!(vertex.y >= bounds.min.y - 1e-9 && vertex.y <= bounds.min.y + bounds.height() + 1e-9);
        }
    }

    /// `inscribed_in` saturates the tighter support direction of
    /// the rect - for a star that need not fill the box's full
    /// height (its silhouette can lean).
    #[test]
    fn inscribed_in_saturates_the_tighter_side() {
        let bounds = crate::Rect::new(Vec2::<()>::new(0.0, 0.0), Vec2::new(200.0, 100.0));
        let star = Star::inscribed_in(&bounds, 5, crate::Fraction::new(0.45), RotationRad::new(FRAC_PI_2));
        assert!((star.support::<f64>(RotationRad::new(FRAC_PI_2)) - 50.0).abs() < 1e-9);
        let bbox = star.bounding_box();
        assert!(bbox.width() <= 200.0 + 1e-9);
        assert!(bbox.height() <= 100.0 + 1e-9);
        assert_eq!(star.center, bounds.center());
    }

    /// `area` agrees with the shoelace formula over the vertices.
    #[test]
    fn area_matches_the_shoelace_formula() {
        let star = Star::new(Vec2::<()>::new(3.0, -2.0), 5, 100.0, 40.0, RotationRad::new(0.3));
        let vertices = star.vertices();
        let shoelace = vertices
            .iter()
            .zip(vertices.iter().cycle().skip(1))
            .map(|(a, b)| a.x * b.y - b.x * a.y)
            .sum::<f64>()
            .abs()
            / 2.0;
        assert!((star.area::<f64>() - shoelace).abs() < 1e-6);
        // The tagged unit flows through `P`: `Distance<()>` for
        // length, `f64` for unit-free math.
        let perimeter: crate::Distance = star.perimeter();
        assert!((perimeter.as_f64() - star.perimeter::<f64>()).abs() < 1e-9);
    }

    /// `perimeter` agrees with the summed edge lengths.
    #[test]
    fn perimeter_matches_the_edge_sum() {
        let star = Star::new(Vec2::<()>::new(0.0, 0.0), 5, 100.0, 40.0, RotationRad::ZERO);
        let vertices = star.vertices();
        let summed: f64 = vertices.iter().zip(vertices.iter().cycle().skip(1)).map(|(a, b)| a.distance_f64(b)).sum();
        assert!((star.perimeter::<f64>() - summed).abs() < 1e-9);
    }

    /// Valley circle inside, tip circle outside.
    #[test]
    fn the_companion_circles_bracket_the_outline() {
        let star = Star::new(Vec2::<()>::new(0.0, 0.0), 5, 100.0, 40.0, RotationRad::ZERO);
        for vertex in star.vertices() {
            assert!(star.circumscribed_circle().contains(&vertex));
        }
        assert!((star.inscribed_circle().radius - 40.0).abs() < 1e-9);
        assert!((star.circumscribed_circle().radius - 100.0).abs() < 1e-9);
    }
}
