use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

use crate::TableSide;

/// A relative site-density field over a rectangle, steering the
/// `Weighted` variant of [`crate::SiteSource`] (the `noise`-gated
/// stippling source): sites cluster where the density is high and
/// spread thin where it is low.
///
/// All shapes are resolved against `bounds` at evaluation time, so a
/// `Density` config is resolution- and unit-agnostic.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum Density {
    /// Flat `1.0` everywhere - equivalent to unweighted sampling.
    Uniform,
    /// A quadratic-falloff blob peaking at `center` (fractions of
    /// `bounds`) and reaching zero at `radius` (a fraction of the
    /// smaller bounds extent). Dense center, sparse fringe - the
    /// classic collage and spotlight distribution.
    Radial {
        /// The density peak, in `0.0..=1.0` fractions of `bounds`.
        center: Vec2<Fraction>,
        /// The falloff radius as a fraction of the smaller bounds
        /// extent (`1.0` covers the whole bounds).
        radius: Fraction,
    },
    /// A linear gradient fading inward from one table edge - sites
    /// pile up along `side` and thin out towards the opposite edge.
    /// Useful for edge docks, seating-dense perimeters and
    /// directional compositions.
    Edge {
        /// The table edge the density peaks at.
        side: TableSide,
        /// How far the gradient reaches inward, as a fraction of the
        /// extent perpendicular to `side` (`1.0` spans the bounds).
        depth: Fraction,
    },
}

impl Density {
    /// The relative density at `point` inside `bounds`, `0.0..=1.0` -
    /// used as the score weight in weighted best-candidate sampling.
    pub fn at<U>(&self, bounds: Rect<U>, point: Vec2<U>) -> f64 {
        match self {
            Density::Uniform => 1.0,
            Density::Radial { center, radius } => {
                let center = bounds.min + Vec2::new(bounds.size.x * center.x, bounds.size.y * center.y);
                let radius = radius.as_f64() * bounds.size.x.min(bounds.size.y);
                (1.0 - (point.distance_f64(&center) / radius).powi(2)).max(0.0)
            }
            Density::Edge { side, depth } => {
                let (distance, extent) = match side {
                    TableSide::Bottom => (bounds.max().y - point.y, bounds.size.y),
                    TableSide::Left => (point.x - bounds.min.x, bounds.size.x),
                    TableSide::Top => (point.y - bounds.min.y, bounds.size.y),
                    TableSide::Right => (bounds.max().x - point.x, bounds.size.x),
                };
                (1.0 - distance / (depth.as_f64() * extent)).max(0.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Rect {
        Rect::new(Vec2::new(0.0, 0.0), Vec2::new(200.0, 100.0))
    }

    #[test]
    fn uniform_is_flat() {
        let density = Density::Uniform;
        assert_eq!(density.at(bounds(), Vec2::new(0.0, 0.0)), 1.0);
        assert_eq!(density.at(bounds(), Vec2::new(200.0, 100.0)), 1.0);
    }

    #[test]
    fn radial_peaks_at_center_and_fades() {
        let density = Density::Radial {
            center: Vec2::<Fraction>::new(0.5, 0.5),
            radius: Fraction::ONE,
        };
        let at_center = density.at(bounds(), Vec2::new(100.0, 50.0));
        let at_edge = density.at(bounds(), Vec2::new(100.0, 0.0));
        let outside = density.at(bounds(), Vec2::new(0.0, 0.0));
        assert!(at_center > at_edge);
        assert!(at_edge > outside);
        assert_eq!(at_center, 1.0);
    }

    #[test]
    fn edge_peaks_at_its_side() {
        let density = Density::Edge {
            side: TableSide::Left,
            depth: Fraction::HALF,
        };
        let at_left = density.at(bounds(), Vec2::new(0.0, 50.0));
        let at_right = density.at(bounds(), Vec2::new(200.0, 50.0));
        assert_eq!(at_left, 1.0);
        assert_eq!(at_right, 0.0);
    }

    #[test]
    fn density_serializes_as_tagged_enum() {
        let density = Density::Edge {
            side: TableSide::Top,
            depth: Fraction::new(0.25),
        };
        let json = serde_json::to_value(density).unwrap();
        assert_eq!(json["Edge"]["side"], serde_json::json!("top"));
    }
}
