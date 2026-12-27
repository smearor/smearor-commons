use crate::Corners;
use crate::Fraction;
use crate::Interval;
use crate::Polygon;
use crate::RotationRad;
use crate::Scanline;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::fmt::Display;
use std::fmt::Formatter;
use std::hash::Hash;
use std::hash::Hasher;
use std::ops::Add;
use std::ops::AddAssign;
use std::ops::Div;
use std::ops::Sub;
use std::ops::SubAssign;

/// An axis-aligned rectangle tagged with its coordinate unit `U` and
/// numeric component type `T`.
///
/// `min` is the top-left corner, `size` the extent (`size.x` = width,
/// `size.y` = height); `right`/`bottom` are the max edges. The phantom
/// unit keeps millimeter regions and pixel footprints from mixing;
/// `T` defaults to `f64` for domain math while the unit-erased
/// `Rect<(), i32>`/`Rect<(), f32>` forms (alias [`crate::Rectangle`])
/// serve integer and float boundaries - smithay `Rectangle<i32, K>`
/// and graphene `Rect` alike.
///
/// `Rect<(), i32>` is exposed as the GraphQL object type `RectInt`
/// under the `async-graphql` feature - the unit-erased integer form
/// whose `min`/`size` shape matches the serde layout one to one.
///
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Rect<U = (), T = f64> {
    /// Top-left corner in the unit `U`.
    pub min: Vec2<U, T>,
    /// Extent: width in `size.x`, height in `size.y`.
    pub size: Vec2<U, T>,
}

impl<U, T: Copy> Copy for Rect<U, T> {}

impl<U, T: Clone> Clone for Rect<U, T> {
    fn clone(&self) -> Self {
        Self::new(self.min.clone(), self.size.clone())
    }
}

impl<U, T: PartialEq> PartialEq for Rect<U, T> {
    fn eq(&self, other: &Self) -> bool {
        self.min == other.min && self.size == other.size
    }
}

impl<U, T: Eq> Eq for Rect<U, T> {}

impl<U, T: Hash> Hash for Rect<U, T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.min.hash(state);
        self.size.hash(state);
    }
}

impl<U, T> Rect<U, T> {
    /// Creates a rectangle from its top-left corner and its extent.
    pub const fn new(min: Vec2<U, T>, size: Vec2<U, T>) -> Self {
        Self { min, size }
    }

    /// Creates a rectangle from raw top-left coordinates and extent.
    pub const fn from_xywh(x: T, y: T, width: T, height: T) -> Self {
        Self {
            min: Vec2::new(x, y),
            size: Vec2::new(width, height),
        }
    }

    /// The rectangle of `size` anchored at the origin.
    pub fn from_size(size: Vec2<U, T>) -> Self
    where
        T: Default,
    {
        Self::new(Vec2::new(T::default(), T::default()), size)
    }
}

impl<U, T: Copy> Rect<U, T> {
    /// Width of the rectangle.
    pub fn width(&self) -> T {
        self.size.x
    }

    /// Height of the rectangle.
    pub fn height(&self) -> T {
        self.size.y
    }
}

impl<U, T: Copy + Add<Output = T>> Rect<U, T> {
    /// Right edge x-coordinate.
    pub fn right(&self) -> T {
        self.min.x + self.size.x
    }

    /// Bottom edge y-coordinate.
    pub fn bottom(&self) -> T {
        self.min.y + self.size.y
    }

    /// Lower-right corner (`right`, `bottom`).
    pub fn max(&self) -> Vec2<U, T> {
        Vec2::<U, T>::new(self.right(), self.bottom())
    }

    /// Upper-left corner (`min`).
    pub fn top_left(&self) -> Vec2<U, T> {
        self.min
    }

    /// Upper-right corner (`right`, `min.y`).
    pub fn top_right(&self) -> Vec2<U, T> {
        Vec2::<U, T>::new(self.right(), self.min.y)
    }

    /// Lower-right corner (`max`) - the [`Self::bottom_right`] form.
    pub fn bottom_right(&self) -> Vec2<U, T> {
        self.max()
    }

    /// Lower-left corner (`min.x`, `bottom`).
    pub fn bottom_left(&self) -> Vec2<U, T> {
        Vec2::<U, T>::new(self.min.x, self.bottom())
    }

    /// The rectangle translated by `delta`.
    pub fn translated(&self, delta: Vec2<U, T>) -> Self {
        Self::new(self.min + delta, self.size)
    }

    /// The rectangle's center point (`min + size / 2`).
    pub fn center(&self) -> Vec2<U, T>
    where
        T: Div<Output = T> + From<u8>,
    {
        self.min + self.size / T::from(2u8)
    }

    /// The midpoint of the left edge.
    pub fn mid_left(&self) -> Vec2<U, T>
    where
        T: Div<Output = T> + From<u8>,
    {
        Vec2::<U, T>::new(self.min.x, self.center().y)
    }

    /// The midpoint of the right edge.
    pub fn mid_right(&self) -> Vec2<U, T>
    where
        T: Div<Output = T> + From<u8>,
    {
        Vec2::<U, T>::new(self.right(), self.center().y)
    }

    /// The midpoint of the top edge.
    pub fn mid_top(&self) -> Vec2<U, T>
    where
        T: Div<Output = T> + From<u8>,
    {
        Vec2::<U, T>::new(self.center().x, self.min.y)
    }

    /// The midpoint of the bottom edge.
    pub fn mid_bottom(&self) -> Vec2<U, T>
    where
        T: Div<Output = T> + From<u8>,
    {
        Vec2::<U, T>::new(self.center().x, self.bottom())
    }
}

impl<U, T: Copy + PartialOrd + Add<Output = T>> Rect<U, T> {
    /// The smallest axis-aligned rectangle containing all `points` -
    /// `None` when the iterator is empty. Mapping transformed corners
    /// back to a bounding box is the generic shape behind every
    /// "corners through a transform, then AABB" computation.
    pub fn from_points(points: impl IntoIterator<Item = Vec2<U, T>>) -> Option<Self>
    where
        T: Sub<Output = T>,
    {
        let mut points = points.into_iter();
        let first = points.next()?;
        let (mut min, mut max) = (first, first);
        for point in points {
            min = Vec2::<U, T>::new(if point.x < min.x { point.x } else { min.x }, if point.y < min.y { point.y } else { min.y });
            max = Vec2::<U, T>::new(if point.x > max.x { point.x } else { max.x }, if point.y > max.y { point.y } else { max.y });
        }
        Some(Self::new(min, max - min))
    }

    /// Whether `point` lies inside this rectangle (bounds inclusive).
    pub fn contains(&self, point: &Vec2<U, T>) -> bool {
        point.x >= self.min.x && point.x <= self.right() && point.y >= self.min.y && point.y <= self.bottom()
    }

    /// Whether this rectangle overlaps `other` - two rectangles overlap
    /// when neither lies completely beside or above the other.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.min.x < other.right() && self.right() > other.min.x && self.min.y < other.bottom() && self.bottom() > other.min.y
    }
}

impl<U, T: Copy + PartialOrd + Add<Output = T> + Sub<Output = T>> Rect<U, T> {
    /// The rectangular intersection of two overlapping rectangles -
    /// `None` when they are disjoint.
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        self.overlaps(other).then(|| {
            let max_of = |a: T, b: T| if a >= b { a } else { b };
            let min_of = |a: T, b: T| if a <= b { a } else { b };
            let min = Vec2::<U, T>::new(max_of(self.min.x, other.min.x), max_of(self.min.y, other.min.y));
            let max = Vec2::<U, T>::new(min_of(self.right(), other.right()), min_of(self.bottom(), other.bottom()));
            Self::new(min, Vec2::<U, T>::new(max.x - min.x, max.y - min.y))
        })
    }

    /// The two rectangles a vertical cut at `x` splits this one into -
    /// `(left, right)` sharing `height`; the cut clamps into
    /// `[min.x, right]` so out-of-range cuts yield one empty half.
    pub fn split_at_x(&self, x: T) -> (Self, Self) {
        let x = if x < self.min.x {
            self.min.x
        } else if x > self.right() {
            self.right()
        } else {
            x
        };
        (
            Self::new(self.min, Vec2::<U, T>::new(x - self.min.x, self.size.y)),
            Self::new(Vec2::<U, T>::new(x, self.min.y), Vec2::<U, T>::new(self.right() - x, self.size.y)),
        )
    }

    /// The two rectangles a horizontal cut at `y` splits this one
    /// into - `(top, bottom)` sharing `width`; the cut clamps into
    /// `[min.y, bottom]` so out-of-range cuts yield one empty half.
    pub fn split_at_y(&self, y: T) -> (Self, Self) {
        let y = if y < self.min.y {
            self.min.y
        } else if y > self.bottom() {
            self.bottom()
        } else {
            y
        };
        (
            Self::new(self.min, Vec2::<U, T>::new(self.size.x, y - self.min.y)),
            Self::new(Vec2::<U, T>::new(self.min.x, y), Vec2::<U, T>::new(self.size.x, self.bottom() - y)),
        )
    }
}

impl<U> Rect<U, f64> {
    /// `1.0` at least `fade` units inside the rectangle, smoothstep-
    /// fading to `0.0` at each edge - the product of the four
    /// directional edge masks (GLSL `getEdgeMask` semantics: a soft
    /// alpha taper at the boundary, full coverage inside).
    ///
    /// This is pure coordinate math - the fade distance is measured in
    /// whatever unit `U` the rectangle and point carry (pixels for
    /// texture edges, units for layout vignettes).
    pub fn edge_fade(&self, point: Vec2<U, f64>, fade: f64) -> f64 {
        let fade = fade.max(f64::EPSILON);
        smoothstep(0.0, fade, point.x - self.min.x)
            * smoothstep(0.0, fade, self.right() - point.x)
            * smoothstep(0.0, fade, point.y - self.min.y)
            * smoothstep(0.0, fade, self.bottom() - point.y)
    }
}

/// GLSL `smoothstep` - the hermite ramp `t²(3-2t)` clamped to `[0, 1]`.
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl<U, T: Default> Default for Rect<U, T> {
    /// The empty rectangle at the origin.
    fn default() -> Self {
        Self::new(Vec2::default(), Vec2::default())
    }
}

impl<U, T: Display> Display for Rect<U, T> {
    /// The `Rectangle(min: (x,y), size: (w,h))` spelling.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rectangle(min: {}, size: {})", self.min, self.size)
    }
}

impl<U, T: Copy + AddAssign> AddAssign for Rect<U, T> {
    /// Adds another rectangle component-wise (origin and extent) - the
    /// accumulation form used for damage unions and deltas.
    fn add_assign(&mut self, other: Self) {
        self.min += other.min;
        self.size += other.size;
    }
}

impl<U, T: Copy + Add<Output = T>> Add for Rect<U, T> {
    type Output = Self;

    /// Component-wise sum of two rectangles (origin and extent).
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.min + rhs.min, self.size + rhs.size)
    }
}

impl<U, T: Copy + SubAssign> SubAssign for Rect<U, T> {
    /// Subtracts another rectangle component-wise (origin and extent).
    fn sub_assign(&mut self, other: Self) {
        self.min -= other.min;
        self.size -= other.size;
    }
}

impl<U, T: Copy + Sub<Output = T>> Sub for Rect<U, T> {
    type Output = Self;

    /// Component-wise difference of two rectangles (origin and extent).
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.min - rhs.min, self.size - rhs.size)
    }
}

// ---------------------------------------------------------------------------
// `f32` / `i32` numeric bridges (boundary integer and float coordinates)
// ---------------------------------------------------------------------------

impl<U> Rect<U, f32> {
    /// Rounds to the nearest integer (standard for display coordinates).
    pub fn to_i32_round(&self) -> Rect<U, i32> {
        Rect::new(self.min.to_i32_round(), self.size.to_i32_round())
    }

    /// Rounds down (for clipping/bounding boxes, to not exceed any pixels).
    pub fn to_i32_floor(&self) -> Rect<U, i32> {
        Rect::new(self.min.to_i32_floor(), self.size.to_i32_floor())
    }

    /// Rounds up (for damage tracking, to capture all affected pixels).
    pub fn to_i32_ceil(&self) -> Rect<U, i32> {
        Rect::new(self.min.to_i32_ceil(), self.size.to_i32_ceil())
    }

    /// The smallest integer rect covering the float extent - `min`
    /// floored, `max` ceiled, so every touched pixel is inside.
    /// Unlike [`Self::to_i32_floor`]/[`Self::to_i32_ceil`], which
    /// round `min` and `size` in one direction and can under- or
    /// overshoot on fractional coordinates, this is the covering
    /// rect rasterizers want (input regions, damage, masks).
    pub fn to_i32_enclosing(&self) -> Rect<U, i32> {
        let min = self.min.to_i32_floor();
        let max = self.max().to_i32_ceil();
        Rect::new(min, max - min)
    }
}

impl<U> Rect<U, i32> {
    /// The rectangle as `f32` components.
    pub fn to_f32(&self) -> Rect<U, f32> {
        Rect::new(self.min.to_f32(), self.size.to_f32())
    }

    /// The rectangle as `f64` components.
    pub fn to_f64(&self) -> Rect<U, f64> {
        Rect::new(self.min.to_f64(), self.size.to_f64())
    }
}

impl<U> Rect<U, f32> {
    /// The rectangle as `f64` components.
    pub fn to_f64(&self) -> Rect<U, f64> {
        Rect::new(self.min.to_f64(), self.size.to_f64())
    }
}

impl<U> Rect<U, f64> {
    /// Rounds to the nearest integer (standard for display coordinates).
    pub fn to_i32_round(&self) -> Rect<U, i32> {
        Rect::new(self.min.to_i32_round(), self.size.to_i32_round())
    }

    /// Rounds down (for clipping/bounding boxes, to not exceed any pixels).
    pub fn to_i32_floor(&self) -> Rect<U, i32> {
        Rect::new(self.min.to_i32_floor(), self.size.to_i32_floor())
    }

    /// Rounds up (for damage tracking, to capture all affected pixels).
    pub fn to_i32_ceil(&self) -> Rect<U, i32> {
        Rect::new(self.min.to_i32_ceil(), self.size.to_i32_ceil())
    }

    /// The smallest integer rect covering the float extent - `min`
    /// floored, `max` ceiled, so every touched pixel is inside.
    /// Unlike [`Self::to_i32_floor`]/[`Self::to_i32_ceil`], which
    /// round `min` and `size` in one direction and can under- or
    /// overshoot on fractional coordinates, this is the covering
    /// rect rasterizers want (input regions, damage, masks).
    pub fn to_i32_enclosing(&self) -> Rect<U, i32> {
        let min = self.min.to_i32_floor();
        let max = self.max().to_i32_ceil();
        Rect::new(min, max - min)
    }

    /// The rectangle as `f32` components.
    pub fn to_f32(&self) -> Rect<U, f32> {
        Rect::new(self.min.to_f32(), self.size.to_f32())
    }
}

// ---------------------------------------------------------------------------
// `f64` domain math - only available for the default component type
// ---------------------------------------------------------------------------

impl<U> Rect<U, f64> {
    /// Creates the rectangle of the given `size` centered at `center`.
    pub fn centered(center: Vec2<U>, size: Vec2<U>) -> Self {
        Self {
            min: Vec2::<U>::new(center.x - size.x / 2.0, center.y - size.y / 2.0),
            size,
        }
    }

    /// Creates the rectangle of the given `size` whose `fraction`
    /// point lands on `anchor`: `min = anchor - size . fraction`.
    /// `(0, 0)` anchors the min corner, `(0.5, 0.5)` equals
    /// [`Self::centered`], `(1, 1)` the max corner - the generic form
    /// for placing a document extent by an interior reference point.
    pub fn anchored(anchor: Vec2<U>, size: Vec2<U>, fraction: Vec2<Fraction>) -> Self {
        Self {
            min: Vec2::<U>::new(anchor.x - size.x * fraction.x, anchor.y - size.y * fraction.y),
            size,
        }
    }

    /// The rectangle's four corners, starting at `top_left` (the
    /// rect's `min`).
    pub fn corners(&self) -> Corners<U> {
        Corners {
            top_left: self.top_left(),
            top_right: self.top_right(),
            bottom_right: self.bottom_right(),
            bottom_left: self.bottom_left(),
        }
    }

    /// Whether the rectangle is degenerate: non-positive extent or
    /// non-finite coordinates. A degenerate rectangle contains no points.
    pub fn is_degenerate(&self) -> bool {
        let finite = [self.min.x, self.min.y, self.size.x, self.size.y].iter().all(|v| v.is_finite());
        !finite || self.size.x <= 0.0 || self.size.y <= 0.0
    }

    /// The rectangle's area (`width * height`; `0.0` for degenerate
    /// rects).
    pub fn area(&self) -> f64 {
        self.width() * self.height()
    }

    /// Fraction of this rectangle's area covered by `other`:
    /// `Fraction::ZERO` when the rectangles are disjoint or this
    /// rectangle is degenerate, `Fraction::ONE` when it is fully
    /// covered. The result is clamped to `0.0..=1.0`.
    pub fn overlap_fraction(&self, other: &Self) -> Fraction {
        let area = self.area();
        if area <= 0.0 {
            return Fraction::ZERO;
        }
        Fraction::new(self.intersection(other).map(|rect| rect.area()).unwrap_or(0.0) / area).clamped()
    }

    /// Whether the rectangle has no positive extent - a zero or
    /// negative width or height leaves nothing to fill or hit-test.
    pub fn is_empty(&self) -> bool {
        self.size.x <= 0.0 || self.size.y <= 0.0
    }

    /// The rectangle shrunk by `margin` (a scalar in the unit `U`) on
    /// every side - negative or degenerate results clamp to an empty
    /// extent.
    pub fn inset(&self, margin: U) -> Self
    where
        U: Into<f64>,
    {
        let margin = margin.into();
        let min = Vec2::<U>::new(self.min.x + margin, self.min.y + margin);
        let size = Vec2::<U>::new((self.size.x - 2.0 * margin).max(0.0), (self.size.y - 2.0 * margin).max(0.0));
        Self::new(min, size)
    }

    /// The rectangle shrunk by `horizontal` on the left/right edges
    /// and `vertical` on the top/bottom edges - the axis-specific
    /// form of [`Self::inset`].
    pub fn inset_xy(&self, horizontal: U, vertical: U) -> Self
    where
        U: Into<f64>,
    {
        let horizontal = horizontal.into();
        let vertical = vertical.into();
        let min = Vec2::<U>::new(self.min.x + horizontal, self.min.y + vertical);
        let size = Vec2::<U>::new((self.size.x - 2.0 * horizontal).max(0.0), (self.size.y - 2.0 * vertical).max(0.0));
        Self::new(min, size)
    }

    /// The rectangle grown by `margin` (a scalar in the unit `U`) on
    /// every side - the counterpart of [`Self::inset`].
    pub fn outset(&self, margin: U) -> Self
    where
        U: From<f64> + Into<f64>,
    {
        self.inset(U::from(-margin.into()))
    }

    /// Faceted rounded-corner approximation as a convex [`Polygon`] -
    /// `segments` samples per quarter-arc, for pipelines without true
    /// arc joins (raster targets). `corner_radius` clamps to half the
    /// shorter side; a degenerate rect or non-positive radius yields
    /// an empty polygon.
    pub fn rounded_polygon(&self, corner_radius: U, segments: usize) -> Polygon<U>
    where
        U: From<f64> + Into<f64>,
    {
        let radius = corner_radius.into().min(self.width() / 2.0).min(self.height() / 2.0).max(0.0);
        let mut points = Vec::with_capacity(4 * (segments + 1));
        if radius <= 0.0 || self.is_degenerate() {
            return Polygon::new(points);
        }
        // Corner arc centers are the corners of the rect inset by
        // `radius`; the arcs sweep a quarter turn each in y-down space.
        let corners = self.inset(U::from(radius)).corners();
        for (center, start) in [
            (corners.top_left, PI),
            (corners.top_right, PI + FRAC_PI_2),
            (corners.bottom_right, 0.0),
            (corners.bottom_left, FRAC_PI_2),
        ] {
            for step in 0..=segments {
                let angle = start + FRAC_PI_2 * step as f64 / segments as f64;
                points.push(center + Vec2::<U>::new(angle.cos(), angle.sin()) * radius);
            }
        }
        Polygon::new(points)
    }

    /// The size of the axis-aligned bounding box of this rectangle's
    /// extent rotated by `rotation` around its center (position is
    /// irrelevant for the bounding box).
    pub fn rotated_bounds(&self, rotation: RotationRad) -> Vec2<U> {
        self.size.rotated_bounds(rotation)
    }

    /// Rasterizes this rectangle's extent rotated by `rotation` around its
    /// center into horizontal scanline strips.
    ///
    /// Returns [`Scanline`]s relative to the rectangle's center (y-down
    /// screen coordinates); each strip is one pixel high. Callers add the
    /// actual center to map the strips onto `cairo::RectangleInt`s or
    /// similar integer regions.
    pub fn rotated_region_scanlines(&self, rotation: RotationRad) -> Vec<Scanline> {
        let half_width = self.size.x / 2.0;
        let half_height = self.size.y / 2.0;
        let corners = [
            Vec2::<U>::new(-half_width, -half_height),
            Vec2::<U>::new(half_width, -half_height),
            Vec2::<U>::new(half_width, half_height),
            Vec2::<U>::new(-half_width, half_height),
        ];
        let transformed: Vec<(f64, f64)> = corners
            .iter()
            .map(|c| {
                let r = c.rotated(rotation);
                (r.x, r.y)
            })
            .collect();
        let y_range = Interval::of(transformed.iter().map(|(_, y)| *y)).unwrap_or(Interval::UNIT);
        let (min_y, max_y) = (y_range.min.floor() as i32, y_range.max.ceil() as i32);
        let mut strips = Vec::with_capacity((max_y - min_y).max(0) as usize);
        for y in min_y..max_y {
            let current_y = y as f64 + 0.5;
            let mut intersections = Vec::with_capacity(4);
            for i in 0..4 {
                let p1 = transformed[i];
                let p2 = transformed[(i + 1) % 4];
                if (p1.1 <= current_y && p2.1 > current_y) || (p2.1 <= current_y && p1.1 > current_y) {
                    intersections.push(p1.0 + (current_y - p1.1) * (p2.0 - p1.0) / (p2.1 - p1.1));
                }
            }
            if intersections.len() >= 2 {
                intersections.sort_by(f64::total_cmp);
                strips.push(Scanline {
                    y,
                    x: Interval::new(intersections[0].round() as i32, intersections[intersections.len() - 1].round() as i32),
                });
            }
        }
        strips
    }

    /// Rasterizes the rectangle rotated by `rotation` around its center
    /// into a cairo [`Region`](cairo::Region) in the rectangle's own
    /// coordinate space - one 1-px-high [`RectangleInt`](cairo::RectangleInt)
    /// per [`rotated_region_scanlines`](Self::rotated_region_scanlines)
    /// strip, offset by the rect's center.
    ///
    /// Used e.g. to describe the input region of a rotated GTK widget on
    /// a wayland surface.
    ///
    /// # Errors
    ///
    /// Propagates [`cairo::Error`]s from `Region` construction.
    #[cfg(feature = "cairo")]
    pub fn rotated_region(&self, rotation: RotationRad) -> Result<cairo::Region, cairo::Error> {
        let region = cairo::Region::create();
        let center = self.center();
        for strip in self.rotated_region_scanlines(rotation) {
            region.union_rectangle(&cairo::RectangleInt::new(
                (center.x + f64::from(strip.x.min)).round() as i32,
                (center.y + f64::from(strip.y)).round() as i32,
                strip.width(),
                1,
            ))?;
        }
        Ok(region)
    }

    /// The minimal translation needed so that at least `min_visible`
    /// (a scalar in the unit `U`) of this rectangle overlaps `bounds`
    /// on each axis.
    ///
    /// Applying the returned offset to the rectangle's position moves it
    /// back inside the bounds. The overlap requirement is capped at half
    /// the bounds size so it stays satisfiable on very small bounds.
    pub fn clamp_offset(&self, bounds: &Self, min_visible: U) -> Vec2<U>
    where
        U: Into<f64>,
    {
        let min_visible = min_visible.into();
        Vec2::<U>::new(
            clamp_axis(self.min.x, self.size.x, bounds.min.x, bounds.size.x, min_visible),
            clamp_axis(self.min.y, self.size.y, bounds.min.y, bounds.size.y, min_visible),
        )
    }

    /// The minimal translation needed so that this rectangle lies
    /// entirely inside `bounds`.
    ///
    /// On axes where the rectangle is larger than the bounds it is
    /// centered, so it stays reachable instead of snapping to one edge.
    pub fn contain_offset(&self, bounds: &Self) -> Vec2<U> {
        Vec2::<U>::new(
            contain_axis(self.min.x, self.size.x, bounds.min.x, bounds.size.x),
            contain_axis(self.min.y, self.size.y, bounds.min.y, bounds.size.y),
        )
    }
}

/// Per-axis part of [`Rect::clamp_offset`]: clamps the rectangle's start
/// coordinate so it keeps `min_visible` units inside the bounds, capped at
/// half the bounds size.
fn clamp_axis(rect_min: f64, rect_size: f64, bounds_min: f64, bounds_size: f64, min_visible: f64) -> f64 {
    let overlap = min_visible.min(bounds_size / 2.0);
    let allowed_min = bounds_min + overlap - rect_size;
    let allowed_max = bounds_min + bounds_size - overlap;
    rect_min.clamp(allowed_min, allowed_max) - rect_min
}

/// Per-axis part of [`Rect::contain_offset`]: clamps the rectangle's start
/// coordinate fully inside the bounds, or centers it when larger.
fn contain_axis(rect_min: f64, rect_size: f64, bounds_min: f64, bounds_size: f64) -> f64 {
    if rect_size >= bounds_size {
        return bounds_min + (bounds_size - rect_size) / 2.0 - rect_min;
    }
    rect_min.clamp(bounds_min, bounds_min + bounds_size - rect_size) - rect_min
}

// ---------------------------------------------------------------------------
// gtk4 gate — graphene rect conversions
//
// Unit-generic like the [`Vec2`] point conversions: the boundary call
// interprets the components in GTK's coordinate space.
// ---------------------------------------------------------------------------

/// The `f32` rectangle as a `graphene::Rect`.
#[cfg(feature = "gtk4")]
impl<U> From<Rect<U, f32>> for gtk4::graphene::Rect {
    fn from(rectangle: Rect<U, f32>) -> Self {
        Self::new(rectangle.min.x, rectangle.min.y, rectangle.size.x, rectangle.size.y)
    }
}

/// A `graphene::Rect` as a `Rect` in the caller-chosen unit `U` -
/// GTK render geometry (widget bounds, allocations); the boundary
/// call interprets the components in GTK's coordinate space.
#[cfg(feature = "gtk4")]
impl<U> From<gtk4::graphene::Rect> for Rect<U, f64> {
    fn from(rectangle: gtk4::graphene::Rect) -> Self {
        Self::from_xywh(
            f64::from(rectangle.x()),
            f64::from(rectangle.y()),
            f64::from(rectangle.width()),
            f64::from(rectangle.height()),
        )
    }
}

/// The `i32` rectangle as a `graphene::Rect`.
#[cfg(feature = "gtk4")]
impl<U> From<Rect<U, i32>> for gtk4::graphene::Rect {
    fn from(rectangle: Rect<U, i32>) -> Self {
        Self::new(rectangle.min.x as f32, rectangle.min.y as f32, rectangle.size.x as f32, rectangle.size.y as f32)
    }
}

/// A `gdk::Rectangle` as a `Rect` in the caller-chosen unit `U` -
/// integer device geometry (monitor layout, workarea).
#[cfg(feature = "gtk4")]
impl<U> From<gtk4::gdk::Rectangle> for Rect<U, i32> {
    fn from(rectangle: gtk4::gdk::Rectangle) -> Self {
        Self::from_xywh(rectangle.x(), rectangle.y(), rectangle.width(), rectangle.height())
    }
}

/// The `i32` rectangle as a `gdk::Rectangle` - integer device geometry
/// (monitor layout, workarea); the boundary call interprets the
/// components in GTK's coordinate space regardless of the unit `U`.
#[cfg(feature = "gtk4")]
impl<U> From<Rect<U, i32>> for gtk4::gdk::Rectangle {
    fn from(rectangle: Rect<U, i32>) -> Self {
        Self::new(rectangle.min.x, rectangle.min.y, rectangle.size.x, rectangle.size.y)
    }
}

// ---------------------------------------------------------------------------

/// The `f32` rectangle as an `ab_glyph::Rect` (min/max corner form).
#[cfg(feature = "ab_glyph")]
impl<U> From<Rect<U, f32>> for ab_glyph::Rect {
    fn from(rectangle: Rect<U, f32>) -> Self {
        let max = rectangle.min + rectangle.size;
        Self {
            min: ab_glyph::Point {
                x: rectangle.min.x,
                y: rectangle.min.y,
            },
            max: ab_glyph::Point { x: max.x, y: max.y },
        }
    }
}

/// An `ab_glyph::Rect` as a `Rect` in the caller-chosen unit `U` -
/// min/size form, so the corner difference is computed here.
#[cfg(feature = "ab_glyph")]
impl<U> From<ab_glyph::Rect> for Rect<U, f32> {
    fn from(rectangle: ab_glyph::Rect) -> Self {
        Self::new(
            Vec2::new(rectangle.min.x, rectangle.min.y),
            Vec2::new(rectangle.max.x - rectangle.min.x, rectangle.max.y - rectangle.min.y),
        )
    }
}

/// A float `Rect` as a `cairo::Rectangle` - the unit-erased f64
/// boundary form for cairo/rsvg render calls.
#[cfg(feature = "cairo")]
impl<U> From<Rect<U, f64>> for cairo::Rectangle {
    fn from(rectangle: Rect<U, f64>) -> Self {
        Self::new(rectangle.min.x, rectangle.min.y, rectangle.size.x, rectangle.size.y)
    }
}

/// A `cairo::RectangleInt` as a `Rect` in the caller-chosen unit `U` -
/// integer device geometry read back from a [`cairo::Region`]
/// (`extents`, `rectangle(i)`); the boundary call interprets the
/// components in cairo's coordinate space.
#[cfg(feature = "cairo")]
impl<U> From<cairo::RectangleInt> for Rect<U, i32> {
    fn from(rectangle: cairo::RectangleInt) -> Self {
        Self::from_xywh(rectangle.x(), rectangle.y(), rectangle.width(), rectangle.height())
    }
}

/// The `i32` rectangle as a `cairo::RectangleInt` - integer device
/// geometry for region unions (e.g. wayland input regions); the
/// boundary call interprets the components in cairo's coordinate
/// space regardless of the unit `U`.
#[cfg(feature = "cairo")]
impl<U> From<Rect<U, i32>> for cairo::RectangleInt {
    fn from(rectangle: Rect<U, i32>) -> Self {
        Self::new(rectangle.min.x, rectangle.min.y, rectangle.size.x, rectangle.size.y)
    }
}

/// `min` and `size` serialize as two `Vec2` structures - the skipped
/// `PhantomData<U>` unit marker keeps `U` out of the signature.
#[cfg(feature = "zbus")]
impl<U, T> zbus::Type for Rect<U, T>
where
    T: zbus::Type,
{
    const SIGNATURE: &'static zbus::Signature = <(Vec2<U, T>, Vec2<U, T>) as zbus::Type>::SIGNATURE;
}

/// `Rect<(), i32>` is exposed as the GraphQL object type `RectInt` -
/// `min`/`size` resolved against the concrete instantiation so the
/// generic `U`/`T` parameters stay `OutputType`-free.
#[cfg(feature = "async-graphql")]
#[async_graphql::Object(name = "RectInt")]
impl Rect<(), i32> {
    /// Top-left corner.
    async fn min(&self) -> Vec2<(), i32> {
        self.min
    }

    /// Extent: `x` is the width, `y` the height.
    async fn size(&self) -> Vec2<(), i32> {
        self.size
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::Variant<'_>> for Rect<(), i32> {
    type Error = zbus::Error;

    /// An `(iiii)` structure (`x, y, width, height`) - the shape the
    /// contract interfaces marshal rectangles as inside `a(iiii)`.
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        <(i32, i32, i32, i32)>::try_from(value)
            .map(|(x, y, width, height)| Rect::from_xywh(x, y, width, height))
            .map_err(|_| zbus::Error::IncorrectType)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pixels;
    use crate::Rectangle;

    const EPSILON: f64 = 1e-9;

    #[test]
    fn accessors() {
        let rect = Rect::<Pixels>::from_xywh(10.0, 20.0, 100.0, 50.0);
        assert_eq!(rect.right(), 110.0);
        assert_eq!(rect.bottom(), 70.0);
        assert_eq!(rect.max(), Vec2::new(110.0, 70.0));
        assert_eq!(rect.width(), 100.0);
        assert_eq!(rect.height(), 50.0);
        assert_eq!(rect.center(), Vec2::new(60.0, 45.0));
        assert_eq!(rect.corners().bottom_right, Vec2::new(110.0, 70.0));
        assert!(!rect.is_degenerate());
    }

    /// Integer rectangles share the accessor API - the former
    /// `Rectangle<i32>` boundary type is the same value.
    #[test]
    fn integer_rect_accessors() {
        let rect = Rectangle::<i32>::from_xywh(10, 20, 100, 50);
        assert_eq!(rect.min, Vec2::<(), i32>::new(10, 20));
        assert_eq!(rect.size, Vec2::<(), i32>::new(100, 50));
        assert_eq!(rect.width(), 100);
        assert_eq!(rect.right(), 110);
        assert_eq!(rect.bottom(), 70);
        assert_eq!(rect.max(), Vec2::<(), i32>::new(110, 70));
        assert!(rect.contains(&Vec2::new(60, 45)));
        assert!(!rect.contains(&Vec2::new(120, 45)));
        let b = Rectangle::<i32>::from_xywh(50, 25, 100, 50);
        assert_eq!(rect.intersection(&b), Some(Rectangle::<i32>::from_xywh(50, 25, 60, 45)));
        let mut acc = rect;
        acc += Rectangle::<i32>::from_xywh(1, 2, 3, 4);
        assert_eq!(acc, Rectangle::<i32>::from_xywh(11, 22, 103, 54));
        acc -= Rectangle::<i32>::from_xywh(1, 2, 3, 4);
        assert_eq!(acc, rect);
    }

    /// `f32` rectangles round to `i32` in all three modes - unit
    /// preserved, matching the old `Rectangle<f32>` boundary API.
    #[test]
    fn float_rect_rounding() {
        let rect = Rectangle::<f32>::from_xywh(10.4, 20.6, 100.5, 50.5);
        assert_eq!(rect.to_i32_round(), Rectangle::<i32>::from_xywh(10, 21, 101, 51));
        assert_eq!(rect.to_i32_floor(), Rectangle::<i32>::from_xywh(10, 20, 100, 50));
        assert_eq!(rect.to_i32_ceil(), Rectangle::<i32>::from_xywh(11, 21, 101, 51));
        assert_eq!(Rectangle::<i32>::from_xywh(10, 20, 100, 50).to_f32(), Rectangle::<f32>::from_xywh(10.0, 20.0, 100.0, 50.0));
    }

    /// `to_i32_enclosing` covers every touched pixel - `min` floored,
    /// `max` ceiled: a 0.9..2.1 extent becomes 0..3, not 0..2.
    #[test]
    fn enclosing_i32_covers_all_touched_pixels() {
        let rect = Rectangle::<f64>::from_xywh(0.9, 0.9, 1.2, 1.2);
        assert_eq!(rect.to_i32_enclosing(), Rectangle::<i32>::from_xywh(0, 0, 3, 3));
    }

    /// The gtk4 gate converts `gdk::Rectangle` in both directions.
    #[cfg(feature = "gtk4")]
    #[test]
    fn gdk_rectangle_conversion() {
        let rectangle = Rectangle::<i32>::from(gtk4::gdk::Rectangle::new(10, 20, 100, 50));
        assert_eq!(rectangle, Rectangle::<i32>::from_xywh(10, 20, 100, 50));
        let back = gtk4::gdk::Rectangle::from(rectangle);
        assert_eq!((back.x(), back.y(), back.width(), back.height()), (10, 20, 100, 50));
    }

    /// `Rectangle` displays position and extent of both corners.
    #[test]
    fn display_format() {
        let rect = Rectangle::<i32>::from_xywh(10, 20, 100, 200);
        assert_eq!(format!("{}", rect), "Rectangle(min: (10,20), size: (100,200))");
    }

    #[test]
    fn detects_degenerate_rects() {
        for (width, height) in [(0.0, 10.0), (10.0, 0.0), (-5.0, 10.0), (f64::NAN, 1.0)] {
            assert!(Rect::<Pixels>::from_xywh(0.0, 0.0, width, height).is_degenerate());
        }
    }

    #[test]
    fn contains_inside_and_on_bounds() {
        let rect = Rect::<Pixels>::from_xywh(0.0, 0.0, 500.0, 1000.0);
        assert!(rect.contains(&Vec2::new(0.0, 10.0)));
        assert!(rect.contains(&Vec2::new(500.0, 10.0)));
        assert!(rect.contains(&Vec2::new(250.0, 900.0)));
        assert!(!rect.contains(&Vec2::new(501.0, 10.0)));
        assert!(!rect.contains(&Vec2::new(-1.0, 10.0)));
    }

    #[test]
    fn intersection_is_the_overlap_rect() {
        let a = Rect::<Pixels>::from_xywh(0.0, 0.0, 100.0, 100.0);
        let b = Rect::<Pixels>::from_xywh(50.0, 25.0, 100.0, 50.0);
        assert_eq!(a.intersection(&b), Some(Rect::<Pixels>::from_xywh(50.0, 25.0, 50.0, 50.0)));
        assert_eq!(a.intersection(&Rect::<Pixels>::from_xywh(200.0, 0.0, 100.0, 10.0)), None);
    }

    #[test]
    fn overlap_fraction_measures_coverage() {
        let a = Rect::<Pixels>::from_xywh(0.0, 0.0, 100.0, 100.0);
        let half = Rect::<Pixels>::from_xywh(50.0, 0.0, 100.0, 100.0);
        assert_eq!(a.overlap_fraction(&half), Fraction::HALF);
        // Disjoint rects and degenerate self yield zero.
        assert_eq!(a.overlap_fraction(&Rect::<Pixels>::from_xywh(200.0, 0.0, 10.0, 10.0)), Fraction::ZERO);
        assert_eq!(Rect::<Pixels>::from_xywh(0.0, 0.0, 0.0, 10.0).overlap_fraction(&a), Fraction::ZERO);
        // Full containment yields one.
        assert_eq!(a.overlap_fraction(&Rect::<Pixels>::from_xywh(-50.0, -50.0, 500.0, 500.0)), Fraction::ONE);
    }

    #[test]
    fn from_points_is_the_bounding_box() {
        let rect =
            Rect::<Pixels>::from_points([Vec2::<Pixels>::new(1.0, 2.0), Vec2::<Pixels>::new(5.0, 3.0), Vec2::<Pixels>::x_axis(-1.0)]).unwrap_or_default();
        assert_eq!(rect, Rect::<Pixels>::from_xywh(-1.0, 0.0, 6.0, 3.0));
        assert!(Rect::<Pixels>::from_points([]).is_none());
    }

    #[test]
    fn outset_grows_all_sides() {
        assert_eq!(
            Rect::<Pixels>::from_xywh(10.0, 20.0, 100.0, 50.0).outset(Pixels::new(5.0)),
            Rect::<Pixels>::from_xywh(5.0, 15.0, 110.0, 60.0)
        );
    }

    #[test]
    fn inset_shrinks_all_sides() {
        let rect = Rect::<Pixels>::from_xywh(10.0, 20.0, 100.0, 50.0);
        assert_eq!(rect.inset(Pixels::new(5.0)), Rect::<Pixels>::from_xywh(15.0, 25.0, 90.0, 40.0));
    }

    #[test]
    fn inset_xy_shrinks_each_axis() {
        let rect = Rect::<Pixels>::from_xywh(10.0, 20.0, 100.0, 50.0);
        assert_eq!(rect.inset_xy(Pixels::new(5.0), Pixels::new(2.0)), Rect::<Pixels>::from_xywh(15.0, 22.0, 90.0, 46.0));
    }

    #[test]
    fn is_empty_on_degenerate_extent() {
        assert!(Rect::<Pixels>::from_xywh(0.0, 0.0, 0.0, 50.0).is_empty());
        assert!(Rect::<Pixels>::from_xywh(0.0, 0.0, 100.0, -5.0).is_empty());
        assert!(!Rect::<Pixels>::from_xywh(0.0, 0.0, 1.0, 1.0).is_empty());
    }

    #[test]
    fn translated_moves_origin() {
        let rect = Rect::<Pixels>::from_xywh(10.0, 20.0, 100.0, 50.0);
        assert_eq!(rect.translated(Vec2::new(5.0, -10.0)), Rect::<Pixels>::from_xywh(15.0, 10.0, 100.0, 50.0));
    }

    #[test]
    fn rotated_bounds_zero_degrees() {
        let size = Rect::<Pixels>::from_xywh(0.0, 0.0, 100.0, 50.0).rotated_bounds(RotationRad::from_degrees(0.0));
        assert!((size.x - 100.0).abs() < EPSILON && (size.y - 50.0).abs() < EPSILON);
    }

    #[test]
    fn rotated_bounds_ninety_degrees() {
        let size = Rect::<Pixels>::from_xywh(0.0, 0.0, 100.0, 50.0).rotated_bounds(RotationRad::from_degrees(90.0));
        assert!((size.x - 50.0).abs() < EPSILON && (size.y - 100.0).abs() < EPSILON);
    }

    #[test]
    fn rotated_bounds_forty_five_degrees() {
        let size = Rect::<Pixels>::from_xywh(0.0, 0.0, 100.0, 100.0).rotated_bounds(RotationRad::from_degrees(45.0));
        let expected = 100.0 * std::f64::consts::SQRT_2;
        assert!((size.x - expected).abs() < EPSILON && (size.y - expected).abs() < EPSILON);
    }

    #[test]
    fn scanlines_cover_unrotated_rect() {
        let strips = Rect::<Pixels>::from_xywh(0.0, 0.0, 10.0, 6.0).rotated_region_scanlines(RotationRad::from_degrees(0.0));
        assert_eq!(strips.len(), 6);
        for strip in &strips {
            assert_eq!(strip.x, Interval::new(-5, 5), "y={}", strip.y);
        }
    }

    #[test]
    fn scanlines_cover_rotated_square() {
        let strips = Rect::<Pixels>::from_xywh(0.0, 0.0, 10.0, 10.0).rotated_region_scanlines(RotationRad::from_degrees(45.0));
        // The diamond is widest at its horizontal diagonal.
        let widest = strips.iter().map(|s| s.width()).max().unwrap_or_default();
        assert!(widest > 10);
        assert!(!strips.is_empty());
    }

    #[cfg(feature = "cairo")]
    #[test]
    fn rotated_region_covers_rotated_square() {
        let region = Rect::<Pixels>::from_xywh(0.0, 0.0, 10.0, 10.0)
            .rotated_region(RotationRad::from_degrees(45.0))
            .unwrap_or_else(|_| cairo::Region::create());
        assert!(!region.is_empty());
        // The rotated square's diagonal is wider than its axis-aligned side.
        assert!(region.num_rectangles() > 10);
    }

    #[test]
    fn anchored_places_the_fraction_point_on_the_anchor() {
        let anchor = Vec2::<Pixels>::new(50.0, 40.0);
        let size = Vec2::<Pixels>::new(20.0, 10.0);
        let fraction = Vec2::<Fraction>::new(0.5, 0.95);
        let rect = Rect::<Pixels>::anchored(anchor, size, fraction);
        // min = anchor - size * fraction, per axis.
        assert_eq!(rect.min, Vec2::new(40.0, 30.5));
        assert_eq!(rect.size, size);
        // fraction (0.5, 0.5) equals `centered`.
        assert_eq!(
            Rect::<Pixels>::anchored(anchor, size, Vec2::<Fraction>::new(0.5, 0.5)),
            Rect::<Pixels>::centered(anchor, size)
        );
    }

    #[test]
    fn clamp_offset_keeps_min_visible() {
        let bounds = Rect::<Pixels>::from_xywh(0.0, 0.0, 1000.0, 800.0);
        let footprint = Rect::<Pixels>::from_xywh(100.0, 100.0, 200.0, 100.0);
        assert_eq!(footprint.clamp_offset(&bounds, Pixels::new(40.0)), Vec2::ZERO);
        let footprint = Rect::<Pixels>::from_xywh(990.0, 100.0, 200.0, 100.0);
        let offset = footprint.clamp_offset(&bounds, Pixels::new(40.0));
        assert_eq!(offset.y, 0.0);
        assert_eq!(offset.x, -30.0); // 40 px stay inside the bounds
        let footprint = Rect::<Pixels>::from_xywh(-190.0, 100.0, 200.0, 100.0);
        let offset = footprint.clamp_offset(&bounds, Pixels::new(40.0));
        assert_eq!(offset.x, 30.0);
    }

    #[test]
    fn contain_offset_centers_oversized() {
        let bounds = Rect::<Pixels>::from_xywh(0.0, 0.0, 100.0, 100.0);
        let footprint = Rect::<Pixels>::from_xywh(0.0, 0.0, 200.0, 50.0);
        let offset = footprint.contain_offset(&bounds);
        // Wider than bounds on x: centered (-50 shift); fits on y: clamped.
        assert_eq!(offset.x, -50.0);
        assert_eq!(offset.y, 0.0);
    }

    /// `center` returns `min + size / 2`.
    #[test]
    fn center_returns_midpoint() {
        let rect = Rect::<Pixels>::from_xywh(10.0, 20.0, 30.0, 40.0);
        assert_eq!(rect.center(), Vec2::<Pixels>::new(25.0, 40.0));
    }

    /// `ab_glyph::Rect` converts between min/max corners and min/size
    /// in both directions.
    #[cfg(feature = "ab_glyph")]
    #[test]
    fn ab_glyph_rect_conversions() {
        let source = ab_glyph::Rect {
            min: ab_glyph::Point { x: 1.0, y: 2.0 },
            max: ab_glyph::Point { x: 5.0, y: 9.0 },
        };
        let rect = Rect::<Pixels, f32>::from(source);
        assert_eq!((rect.min.x, rect.min.y, rect.size.x, rect.size.y), (1.0, 2.0, 4.0, 7.0));
        let back = ab_glyph::Rect::from(rect);
        assert_eq!((back.min.x, back.min.y, back.max.x, back.max.y), (1.0, 2.0, 5.0, 9.0));
    }

    #[cfg(feature = "schemars")]
    #[test]
    fn json_schema_is_min_size_object() {
        let schema = serde_json::to_value(schemars::schema_for!(Rect<Pixels>)).unwrap();
        let text = schema.to_string();
        assert!(text.contains("\"min\"") && text.contains("\"size\""));
    }

    #[cfg(feature = "zbus")]
    #[test]
    fn wire_signature_and_round_trip() {
        assert_eq!(<Rect<Pixels> as zbus::Type>::SIGNATURE.to_string(), "((dd)(dd))");
        let rect = Rect::<Pixels>::new(Vec2::new(1.0, 2.0), Vec2::new(3.0, 4.0));
        let context = zbus::wire::serialized::Context::new(zbus::wire::LE, 0);
        let bytes = zbus::wire::to_bytes(context, &rect).unwrap();
        let decoded: Rect<Pixels> = bytes.deserialize().unwrap().0;
        assert_eq!((decoded.min.x, decoded.min.y, decoded.size.x, decoded.size.y), (1.0, 2.0, 3.0, 4.0));
    }
}
