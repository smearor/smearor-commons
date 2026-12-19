//! A closed one-dimensional value range — see [`Interval`].

use crate::Fraction;

use serde::Deserialize;
use serde::Serialize;

use std::ops::Bound;
use std::ops::Range;
use std::ops::RangeBounds;
use std::ops::RangeInclusive;
use std::ops::Sub;

/// A `[min, max]` value range over a scalar domain `T` — the
/// one-dimensional counterpart of `Rect`'s extent: the domain a
/// value lives in, e.g. the sample bounds a sparkline maps onto its
/// pixel box (`T = f64`) or a polygon's projection span on a SAT
/// axis (`T = Distance<U>`).
///
/// `new` stores the bounds verbatim — `const`-callable like
/// [`std::ops::RangeInclusive::new`], which equally keeps an
/// inverted `start > end` as the empty range. [`Self::ordered`]
/// normalizes the order on demand; [`Self::span`] is negative on
/// inverted intervals (and [`Self::contains`] then holds nothing).
/// Callers may also write the `pub` fields directly, e.g. for an
/// "always-separated" sentinel projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Interval<T = f64> {
    /// Lower bound.
    pub min: T,
    /// Upper bound — `>= min` for `ordered()`-normalized intervals.
    pub max: T,
}

impl<T> Interval<T> {
    /// An interval over `min..=max` — `const`-callable because it
    /// stores the bounds verbatim, like [`std::ops::RangeInclusive::new`].
    /// Use [`Self::ordered`] where inverted input must normalize.
    pub const fn new(min: T, max: T) -> Self {
        Self { min, max }
    }
}

impl<T: PartialOrd> Interval<T> {
    /// The interval with `min <= max` — `self` verbatim when
    /// already ordered, bounds swapped when inverted.
    pub fn ordered(self) -> Self {
        if self.min <= self.max { self } else { Self { min: self.max, max: self.min } }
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
    /// The range's width — negative on inverted intervals.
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
        Self::new(min, max).ordered()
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
        Self::new(range.start, range.end).ordered()
    }
}

impl<T: PartialOrd + Clone> From<RangeInclusive<T>> for Interval<T> {
    fn from(range: RangeInclusive<T>) -> Self {
        Self::new(range.start().clone(), range.end().clone()).ordered()
    }
}

impl From<Interval<f32>> for Interval<f64> {
    /// Lossless `f32 → f64` widening of both bounds — mirrors
    /// `From<Vec2<U, f32>> for Vec2<U, f64>`.
    fn from(range: Interval<f32>) -> Self {
        Self::new(f64::from(range.min), f64::from(range.max))
    }
}

impl<T> RangeBounds<T> for Interval<T> {
    /// Both bounds report `Included` — every `RangeBounds` consumer
    /// (samplers, clamp loops, `..=` in tests) accepts an interval.
    fn start_bound(&self) -> Bound<&T> {
        Bound::Included(&self.min)
    }

    fn end_bound(&self) -> Bound<&T> {
        Bound::Included(&self.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stores_verbatim_ordered_normalizes() {
        // `new` is const and stores as-given — the
        // `RangeInclusive::new` precedent.
        const RANGE: Interval = Interval::new(10.0, -10.0);
        assert_eq!(RANGE.min, 10.0);
        // `ordered` restores the invariant on demand.
        let ordered = RANGE.ordered();
        assert_eq!((ordered.min, ordered.max), (-10.0, 10.0));
        assert_eq!(Interval::new(1.0, 3.0).ordered(), Interval::new(1.0, 3.0));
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
