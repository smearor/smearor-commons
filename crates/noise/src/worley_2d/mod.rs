//! `Worley2D` - jittered-grid cellular noise (Worley 1996).
//!
//! One feature point per unit cell, offset inside the cell by the
//! deterministic `hash22`; the field scans the classic 3x3 cell
//! neighborhood and reports the nearest distance (`f1`), the
//! second-nearest (`f2`) and the winning cell's `hash12` as a stable
//! id. Cells (`cell`), cracks (`f2_minus_f1`), paving
//! ([`crate::Manhattan`]) and water caustics (`1 - f1`) all come from
//! the same scan - table-free and deterministic like the simplex
//! fields.
//!
//! The metric is a type parameter: unit-metric types fix it at
//! compile time (`Worley2D<Manhattan>` keeps `Eq`), [`MetricKind`]
//! selects it at runtime.

use crate::Field;
use crate::Hash;
use crate::Metric;
use crate::MetricKind;
use crate::Scalar;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Vec2;

/// 2D Worley field - cellular noise over a jittered unit grid.
///
/// `f1` (nearest feature-point distance - the [`Field`] output),
/// `f2` (second-nearest) and `cell` (the winning cell's stable id)
/// share one 3x3 neighborhood scan; `M` picks the distance metric -
/// a unit type like [`crate::Manhattan`], a parameterized
/// [`crate::Minkowski`] or a runtime [`MetricKind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Worley2D<M: Metric> {
    /// The distance metric the field measures in.
    #[cfg_attr(feature = "schemars", schemars(with = "MetricKind"))]
    pub metric: M,
}

impl<M: Metric> Worley2D<M> {
    /// A Worley field measuring in `metric`.
    pub fn new(metric: M) -> Self {
        Self { metric }
    }

    /// The nearest feature-point distance, normalized by the metric's
    /// cell diagonal so the result stays in `[0, 1)`.
    pub fn f1<T: Scalar>(&self, p: Vec2<(), T>) -> T {
        self.search(p).0 / self.metric.max_f1_2d()
    }

    /// The second-nearest feature-point distance, `f1`-normalized -
    /// runs past `1.0` where the two nearest cells compete far out.
    pub fn f2<T: Scalar>(&self, p: Vec2<(), T>) -> T {
        self.search(p).1 / self.metric.max_f1_2d()
    }

    /// `f2 - f1`, `f1`-normalized - near zero exactly on the cell
    /// borders: the crack and caustic-edge pattern.
    pub fn f2_minus_f1<T: Scalar>(&self, p: Vec2<(), T>) -> T {
        let (f1, f2, ..) = self.search(p);
        (f2 - f1) / self.metric.max_f1_2d()
    }

    /// The winning cell's stable id in `[0, 1)` - flat Voronoi-cell
    /// coloring; constant inside a cell, discontinuous across borders
    /// by design.
    pub fn cell<T: Scalar>(&self, p: Vec2<(), T>) -> T {
        self.search(p).2
    }

    /// The winning cell's lattice coordinates (pre-jitter) - the
    /// identity behind [`Self::cell`]'s id: `p` lies in this cell's
    /// Voronoi region. Consumers hashing the winner into their own
    /// channel semantics (shard ids, layer ids) start here.
    pub fn winner<T: Scalar>(&self, p: Vec2<(), T>) -> Vec2<(), T> {
        self.search(p).3
    }

    /// One scan of the 3x3 cell neighborhood around `p`: nearest
    /// distance, second-nearest distance, the winning cell's id and
    /// the winning cell's lattice coordinates.
    fn search<T: Scalar>(&self, p: Vec2<(), T>) -> (T, T, T, Vec2<(), T>) {
        let base = Vec2::<(), T>::new(p.x.floor(), p.y.floor());
        let mut f1 = T::MAX;
        let mut f2 = T::MAX;
        let mut cell = T::ZERO;
        let mut winner = Vec2::<(), T>::new(T::ZERO, T::ZERO);
        for y in [-1.0, 0.0, 1.0] {
            for x in [-1.0, 0.0, 1.0] {
                let neighbor = base + Vec2::<(), T>::new(T::from_f64(x), T::from_f64(y));
                let jitter: Vec2<(), T> = neighbor.hash();
                let distance = self.metric.distance_2d(neighbor + jitter - p);
                if distance < f1 {
                    f2 = f1;
                    f1 = distance;
                    cell = neighbor.hash();
                    winner = neighbor;
                } else if distance < f2 {
                    f2 = distance;
                }
            }
        }
        (f1, f2, cell, winner)
    }
}

impl<M: Metric, T: Scalar> Field<Vec2<(), T>, T> for Worley2D<M> {
    /// The normalized nearest feature-point distance - `f1`.
    fn at(&self, p: Vec2<(), T>) -> T {
        self.f1(p)
    }
}

impl<M: Metric> Serialize for Worley2D<M> {
    /// Serializes as `{"metric": <MetricKind>}` - the kind enum keeps
    /// unit metrics as strings and Minkowski's exponent inline.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("Worley2D", 1)?;
        serde::ser::SerializeStruct::serialize_field(&mut state, "metric", &self.metric.kind())?;
        serde::ser::SerializeStruct::end(state)
    }
}

impl<'de, M: Metric> Deserialize<'de> for Worley2D<M> {
    /// Deserializes `{"metric": <MetricKind>}` - and rejects kinds
    /// that do not match `M`.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Worley2DFields {
            metric: MetricKind,
        }
        let fields = Worley2DFields::deserialize(deserializer)?;
        M::from_kind(fields.metric)
            .map(|metric| Self { metric })
            .ok_or_else(|| serde::de::Error::custom(format_args!("expected metric {}, found {:?}", M::NAME, fields.metric)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Euclidean;
    use crate::Exponent;
    use crate::Manhattan;
    use crate::Minkowski;

    #[test]
    fn f1_stays_in_unit_range() {
        for metric in MetricKind::ALL
            .into_iter()
            .chain([MetricKind::Minkowski(Exponent(0.7)), MetricKind::Minkowski(Exponent(3.0))])
        {
            let worley = Worley2D { metric };
            for i in -50..50 {
                for j in -50..50 {
                    let value = worley.f1(Vec2::<()>::new(i as f64 * 0.37, j as f64 * 0.61));
                    assert!((0.0..1.0).contains(&value), "{metric:?} f1 out of range: {value}");
                }
            }
        }
    }

    #[test]
    fn f2_is_never_below_f1() {
        for metric in MetricKind::ALL {
            let worley = Worley2D { metric };
            for i in -50..50 {
                let p = Vec2::<()>::new(i as f64 * 0.53, -i as f64 * 0.29);
                assert!(worley.f2(p) >= worley.f1(p));
                assert!(worley.f2_minus_f1(p) >= 0.0);
            }
        }
    }

    #[test]
    fn f1_is_continuous() {
        let worley = Worley2D::new(Euclidean);
        for i in -40..40 {
            let p = Vec2::<()>::new(i as f64 * 0.137, i as f64 * 0.077);
            let q = p + Vec2::<()>::new(0.001, -0.001);
            assert!((worley.f1(q) - worley.f1(p)).abs() < 0.01);
        }
    }

    #[test]
    fn cell_ids_vary_across_the_grid() {
        let worley = Worley2D::new(Euclidean);
        let mut ids = std::collections::BTreeSet::new();
        for i in -10..10 {
            for j in -10..10 {
                let id = worley.cell(Vec2::<()>::new(i as f64 + 0.5, j as f64 + 0.5));
                assert!((0.0..1.0).contains(&id));
                ids.insert(id.to_bits());
            }
        }
        assert!(ids.len() > 1, "cells should not all share one id");
    }

    #[test]
    fn winner_is_the_lattice_cell_behind_the_id() {
        let worley = Worley2D::new(Euclidean);
        for i in -10..10 {
            for j in -10..10 {
                let p = Vec2::<()>::new(i as f64 + 0.37, j as f64 + 0.73);
                let winner = worley.winner(p);
                assert_eq!(winner.x, winner.x.floor(), "lattice coordinates are integral");
                assert_eq!(winner.y, winner.y.floor());
                assert_eq!(worley.cell(p), Hash::<f64>::hash(&winner), "cell id hashes the winning cell");
            }
        }
    }

    #[test]
    fn metric_types_match_their_kinds() {
        let p = Vec2::<()>::new(0.37, -0.61);
        assert_eq!(Worley2D::new(Euclidean).f1(p), Worley2D::new(MetricKind::Euclidean).f1(p));
        assert_eq!(Worley2D::new(Manhattan).f1(p), Worley2D::new(MetricKind::Manhattan).f1(p));
        assert_eq!(Worley2D::new(Minkowski(Exponent(2.5))).f1(p), Worley2D::new(MetricKind::Minkowski(Exponent(2.5))).f1(p));
    }

    #[test]
    fn unit_metrics_restore_eq() {
        fn needs_eq<T: Eq>() {}
        needs_eq::<Worley2D<Euclidean>>();
        needs_eq::<Worley2D<Manhattan>>();
    }

    #[test]
    fn f32_samples_stay_in_unit_range_and_deterministic() {
        let worley = Worley2D::new(Manhattan);
        for i in -30..30 {
            let p = Vec2::<(), f32>::new(i as f32 * 0.37, i as f32 * 0.61);
            let value: f32 = worley.f1(p);
            assert!((0.0..1.0).contains(&value), "f32 f1 out of range: {value}");
            assert_eq!(value, worley.f1(p), "f32 sampling must be deterministic");
        }
        let id: f32 = worley.cell(Vec2::<(), f32>::new(0.5, 0.5));
        assert!((0.0..1.0).contains(&id));
    }

    #[test]
    fn manhattan_differs_from_euclidean() {
        let p = Vec2::<()>::new(0.37, -0.61);
        assert_ne!(Worley2D::new(Euclidean).f1(p), Worley2D::new(Manhattan).f1(p));
    }

    #[test]
    fn field_trait_returns_f1() {
        let worley = Worley2D::new(Euclidean);
        let p = Vec2::<()>::new(1.25, 3.5);
        assert_eq!(worley.at(p), worley.f1(p));
    }

    #[test]
    fn serde_roundtrip_keeps_the_kind_format() {
        let worley: Worley2D<MetricKind> = Worley2D::new(MetricKind::Manhattan);
        let json = serde_json::to_string(&worley).unwrap();
        assert_eq!(json, r#"{"metric":"Manhattan"}"#);
        assert_eq!(serde_json::from_str::<Worley2D<MetricKind>>(&json).unwrap(), worley);
    }

    #[test]
    fn typed_metrics_serialize_through_their_kind() {
        let worley = Worley2D::new(Minkowski(Exponent(2.5)));
        let json = serde_json::to_string(&worley).unwrap();
        assert_eq!(json, r#"{"metric":{"Minkowski":2.5}}"#);
        assert_eq!(serde_json::from_str::<Worley2D<Minkowski>>(&json).unwrap(), worley);
    }

    #[test]
    fn deserialize_rejects_a_foreign_kind() {
        assert!(serde_json::from_str::<Worley2D<Manhattan>>(r#"{"metric":"Euclidean"}"#).is_err());
        assert!(serde_json::from_str::<Worley2D<Manhattan>>(r#"{"metric":"Manhattan"}"#).is_ok());
    }
}
