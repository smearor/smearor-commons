//! A closed one-dimensional value range — see [`Interval`].

use crate::Fraction;

use serde::Deserialize;
use serde::Serialize;

use std::ops::Range;
use std::ops::RangeInclusive;
use std::ops::Sub;

/// A `[min, max]` value range over a scalar domain `T` — the
/// one-dimensional counterpart of `Rect`'s extent: the domain a
/// value lives in, e.g. the sample bounds a sparkline maps onto its
/// pixel box (`T = f64`) or a polygon's projection span on a SAT
/// axis (`T = Distance<U>`).
///
/// `new` swaps inverted bounds, so `min <= max` always holds and
/// [`Self::span`] is never negative. Unlike [`std::ops::Range`] the
/// interval is a measure, not an iterator: both ends are inclusive
/// and inversion normalizes instead of silently emptying. (Callers
/// needing a deliberately inverted sentinel — e.g. an
/// "always-separated" projection — can still write the `pub` fields
/// directly.)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Interval<T = f64> {
    /// Lower bound.
    pub min: T,
    /// Upper bound — `>= min` for `new`-built intervals.
    pub max: T,
}

impl<T: PartialOrd> Interval<T> {
    /// An interval over `min..=max` — inverted bounds swap, so the
    /// `min <= max` invariant always holds.
    pub fn new(min: T, max: T) -> Self {
        if min <= max { Self { min, max } } else { Self { min: max, max: min } }
    }
}

impl<T: PartialOrd + Copy> Interval<T> {
    /// Whether `value` lies inside the range (inclusive).
    pub fn contains(&self, value: T) -> bool {
        self.min <= value && value <= self.max
    }

    /// `value` clamped into the range.
    pub fn clamp(&self, value: T) -> T {
        if value < self.min {
            self.min
        } else if value > self.max {
            self.max
        } else {
            value
        }
    }
}

impl<T: PartialOrd + Copy + Sub<Output = T>> Interval<T> {
    /// The range's width — `>= 0` unless the bounds were written
    /// inverted through the `pub` fields.
    pub fn span(&self) -> T {
        self.max - self.min
    }

    /// The width both intervals share — negative when they are
    /// separated (the SAT overlap test).
    pub fn overlap(&self, other: &Self) -> T {
        let hi = if self.max < other.max { self.max } else { other.max };
        let lo = if self.min > other.min { self.min } else { other.min };
        hi - lo
    }
}

impl Interval<f64> {
    /// The `[0, 1]` unit interval.
    pub const UNIT: Self = Self { min: 0.0, max: 1.0 };

    /// The tightest interval holding every `sample` — `None` for an
    /// empty or non-finite series. `f64::min`/`max` skip NaN, so a
    /// stray non-finite sample is ignored rather than poisoning the
    /// range; only a series without any finite value yields `None`.
    pub fn of(samples: impl IntoIterator<Item = f64>) -> Option<Self> {
        let (mut min, mut max) = (f64::INFINITY, f64::NEG_INFINITY);
        for sample in samples {
            min = min.min(sample);
            max = max.max(sample);
        }
        (min.is_finite() && max.is_finite()).then(|| Self::new(min, max))
    }

    /// The range's midpoint.
    pub fn center(&self) -> f64 {
        (self.min + self.max) / 2.0
    }

    /// Whether both bounds are finite.
    pub fn is_finite(&self) -> bool {
        self.min.is_finite() && self.max.is_finite()
    }

    /// Whether the range holds no width — the scalar-level
    /// counterpart of `Rect`/`Vec2::is_degenerate`.
    pub fn is_degenerate(&self) -> bool {
        self.span() <= 0.0
    }

    /// The range widened to `span` around its center when
    /// numerically flat (`< f64::EPSILON`) — a point range becomes a
    /// `span`-wide band instead of blowing up downstream divisions.
    pub fn widen_if_flat(&self, span: f64) -> Self {
        if self.span() < f64::EPSILON {
            Self::new(self.center() - span / 2.0, self.center() + span / 2.0)
        } else {
            *self
        }
    }

    /// `value`'s fraction along the range — `(value - min) / span`,
    /// deliberately unclamped: out-of-range values extrapolate like
    /// easing curves past `Fraction::ONE`.
    pub fn normalize(&self, value: f64) -> Fraction {
        Fraction::new((value - self.min) / self.span())
    }

    /// The value at fraction `t` along the range —
    /// [`Self::normalize`]'s inverse.
    pub fn lerp(&self, t: impl Into<Fraction>) -> f64 {
        self.min + t.into().as_f64() * self.span()
    }
}

impl<T: PartialOrd> From<(T, T)> for Interval<T> {
    fn from((min, max): (T, T)) -> Self {
        Self::new(min, max)
    }
}

impl<T> From<Interval<T>> for (T, T) {
    fn from(range: Interval<T>) -> Self {
        (range.min, range.max)
    }
}

impl<T: PartialOrd> From<Range<T>> for Interval<T> {
    /// The `start..end` range — its open end closes.
    fn from(range: Range<T>) -> Self {
        Self::new(range.start, range.end)
    }
}

impl<T: PartialOrd + Clone> From<RangeInclusive<T>> for Interval<T> {
    fn from(range: RangeInclusive<T>) -> Self {
        Self::new(range.start().clone(), range.end().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_swaps_inverted_bounds() {
        let range = Interval::new(10.0, -10.0);
        assert_eq!(range.min, -10.0);
        assert_eq!(range.max, 10.0);
    }

    #[test]
    fn of_derives_the_tightest_bounds() {
        assert_eq!(Interval::of([3.0, 1.0, 2.0]), Some(Interval::new(1.0, 3.0)));
        assert_eq!(Interval::of([]), None);
        // `f64::min`/`max` skip NaN — a stray non-finite sample is
        // ignored rather than poisoning the range; only a series
        // without any finite value yields `None`.
        assert_eq!(Interval::of([1.0, f64::NAN, 3.0]), Some(Interval::new(1.0, 3.0)));
        assert_eq!(Interval::of([f64::NAN]), None);
    }

    #[test]
    fn normalize_maps_the_endpoints() {
        assert_eq!(Interval::new(-10.0, 10.0).normalize(-10.0), Fraction::ZERO);
        assert_eq!(Interval::new(-10.0, 10.0).normalize(10.0), Fraction::ONE);
        assert_eq!(Interval::new(-10.0, 10.0).normalize(0.0), Fraction::HALF);
    }

    #[test]
    fn widen_if_flat_bands_a_point_range() {
        let flat = Interval::new(5.0, 5.0).widen_if_flat(1.0);
        assert_eq!(flat, Interval::new(4.5, 5.5));
        let wide = Interval::new(0.0, 3.0).widen_if_flat(1.0);
        assert_eq!(wide, Interval::new(0.0, 3.0));
    }

    #[test]
    fn lerp_is_normalizes_inverse() {
        let range = Interval::new(-10.0, 10.0);
        assert_eq!(range.lerp(0.25), -5.0);
        assert_eq!(range.normalize(range.lerp(0.25)), Fraction::new(0.25));
    }

    #[test]
    fn generic_domains_share_the_shape() {
        let range = Interval::<i32>::new(1, 5);
        assert_eq!(range.span(), 4);
        assert!(range.contains(3) && !range.contains(6));
        assert_eq!(range.clamp(9), 5);
        // The SAT overlap test: shared width, negative when separated.
        assert_eq!(range.overlap(&Interval::new(3, 7)), 2);
        assert_eq!(range.overlap(&Interval::new(6, 9)), -1);
    }
}
