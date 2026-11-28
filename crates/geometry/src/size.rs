//! `Size<T>` - the unit-erased extent form for framework boundaries.
//!
//! `Size<T>` is an alias of [`Vec2`]`<(), T>`: a width/height pair
//! (`size.x` = width, `size.y` = height, same convention as
//! [`crate::Rect`]'s `size` field) that deliberately carries no
//! coordinate-space claim. It converts into smithay `Size<i32, K>` of
//! any space kind or describes texture extents at the GTK boundary.

#[cfg(feature = "gtk4")]
use crate::Pixels;
#[cfg(feature = "gtk4")]
use crate::Position;
#[cfg(feature = "gtk4")]
use crate::Rect;
#[cfg(feature = "gtk4")]
use crate::ScaleFactor;
use crate::Vec2;

/// A 2D extent on an integer or float coordinate grid, generic over the
/// numeric type `T`. Alias of [`Vec2`]`<(), T>` - the unit-erased
/// boundary form; `x` is the width, `y` the height.
pub type Size<T> = Vec2<(), T>;

// ---------------------------------------------------------------------------
// gtk4 gate — texture extents
// ---------------------------------------------------------------------------

/// The pixel extent of a `gdk::Texture`.
#[cfg(feature = "gtk4")]
impl From<&gtk4::gdk::Texture> for Size<i32> {
    fn from(texture: &gtk4::gdk::Texture) -> Self {
        use gtk4::prelude::TextureExt;
        Self::new(texture.width(), texture.height())
    }
}

/// Convenience geometry accessors for `gtk4::Widget`s.
///
/// Import this trait to call [`WidgetSizeExt::allocated_size`] on any
/// widget. Named after `gtk_widget_get_allocated_*` rather than `size`,
/// which collides with `gtk4::prelude::WidgetExt::size`.
#[cfg(feature = "gtk4")]
pub trait WidgetSizeExt {
    /// The widget's allocated pixel extent.
    fn allocated_size(&self) -> Size<i32>;

    /// The widget's measured minimum and natural pixel extents as
    /// `(minimum, natural)`, measured unconstrained (`for_size = -1`)
    /// in both orientations.
    fn measure_size(&self) -> (Size<i32>, Size<i32>);

    /// The widget's measured minimum and natural extent on one axis
    /// (`x` = minimum, `y` = natural) for a concrete `for_size`
    /// constraint - e.g. the height a widget reports given a fixed
    /// width, which `measure_size` cannot express.
    fn measure_axis(&self, orientation: gtk4::Orientation, for_size: i32) -> Vec2<(), i32>;

    /// The center of the widget's allocated area in pixel
    /// coordinates - the natural origin for pointer hit tests and
    /// radial layouts.
    fn center(&self) -> Vec2<crate::Pixels, f64> {
        self.allocated_size().with_unit::<crate::Pixels>().to_f64().half()
    }

    /// The widget's surface scale factor - `ScaleFactor::ONE` at
    /// minimum: unrealized widgets can report `0`.
    fn device_scale(&self) -> ScaleFactor;

    /// The widget's allocated extent in device pixels -
    /// [`allocated_size`](Self::allocated_size) scaled by
    /// [`device_scale`](Self::device_scale), rounded to whole pixels.
    fn device_size(&self) -> Size<u32> {
        (self.allocated_size().to_f64() * self.device_scale()).map(|v| v.round().max(0.0) as u32)
    }

    /// The widget's footprint in device pixels, anchored at the
    /// logical `position` - the region a device-pixel buffer of the
    /// containing surface would crop to capture this widget.
    fn device_rect(&self, position: Position<f64>) -> Rect<Pixels, i32> {
        let min = (position * self.device_scale()).to_i32_round().with_unit();
        Rect::new(min, self.device_size().to_i32().with_unit())
    }

    /// The device-pixel `extent` as a logical extent - the inverse of
    /// [`device_size`](Self::device_size), rounded to whole pixels.
    /// `measure` uses it to report a device-pixel texture as the
    /// widget's natural logical size.
    fn logical_size(&self, extent: Size<u32>) -> Size<i32> {
        (extent.map(f64::from) / self.device_scale()).to_i32_round()
    }
}

#[cfg(feature = "gtk4")]
impl<W: gtk4::prelude::IsA<gtk4::Widget>> WidgetSizeExt for W {
    fn allocated_size(&self) -> Size<i32> {
        use gtk4::prelude::Cast;
        use gtk4::prelude::WidgetExt;
        let widget = self.upcast_ref::<gtk4::Widget>();
        Size::new(widget.width(), widget.height())
    }

    fn measure_size(&self) -> (Size<i32>, Size<i32>) {
        use gtk4::prelude::Cast;
        use gtk4::prelude::WidgetExt;
        let widget = self.upcast_ref::<gtk4::Widget>();
        let (min_w, nat_w, _, _) = widget.measure(gtk4::Orientation::Horizontal, -1);
        let (min_h, nat_h, _, _) = widget.measure(gtk4::Orientation::Vertical, -1);
        (Size::new(min_w, min_h), Size::new(nat_w, nat_h))
    }

    fn measure_axis(&self, orientation: gtk4::Orientation, for_size: i32) -> Vec2<(), i32> {
        use gtk4::prelude::Cast;
        use gtk4::prelude::WidgetExt;
        let widget = self.upcast_ref::<gtk4::Widget>();
        let (minimum, natural, _, _) = widget.measure(orientation, for_size);
        Vec2::new(minimum, natural)
    }

    fn device_scale(&self) -> ScaleFactor {
        use gtk4::prelude::Cast;
        use gtk4::prelude::WidgetExt;
        let widget = self.upcast_ref::<gtk4::Widget>();
        ScaleFactor::new(f64::from(widget.scale_factor().max(1)))
    }
}

// ---------------------------------------------------------------------------
// smithay gate — utils::Size conversions
//
// `Size` is space-erased like [`crate::Position`]: it converts into
// `Size<N, K>` for any coordinate space `K`.
// ---------------------------------------------------------------------------

/// The `i32` size as a smithay size of the given space kind.
#[cfg(feature = "smithay")]
impl<K> From<Size<i32>> for smithay::utils::Size<i32, K> {
    fn from(size: Size<i32>) -> Self {
        Self::new(size.x, size.y)
    }
}

/// The `i32` size as a smithay size of the given space kind.
#[cfg(feature = "smithay")]
impl<K> From<&Size<i32>> for smithay::utils::Size<i32, K> {
    fn from(size: &Size<i32>) -> Self {
        Self::new(size.x, size.y)
    }
}

/// A smithay `i32` size as a unit-erased [`Size`].
#[cfg(feature = "smithay")]
impl<K> From<smithay::utils::Size<i32, K>> for Size<i32> {
    fn from(size: smithay::utils::Size<i32, K>) -> Self {
        Self::new(size.w, size.h)
    }
}

/// A smithay `i32` size as a unit-erased [`Size`].
#[cfg(feature = "smithay")]
impl<K> From<&smithay::utils::Size<i32, K>> for Size<i32> {
    fn from(size: &smithay::utils::Size<i32, K>) -> Self {
        Self::new(size.w, size.h)
    }
}
