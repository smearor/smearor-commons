use crate::Polygon;
use crate::RotationRad;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;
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

    /// How far the outline extends along `direction` measured from
    /// `center` - the exact support function: the largest
    /// projection of any vertex.
    pub fn support(&self, direction: RotationRad) -> f64 {
        let (sin, cos) = direction.sin_cos();
        let ray = Vec2::<U>::new(cos, sin);
        self.vertices().iter().map(|vertex| (*vertex - self.center).dot(&ray)).fold(0.0, f64::max)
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
}
