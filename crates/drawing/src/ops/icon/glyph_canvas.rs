use crate::ops::DrawPrimitiveOps;
use crate::ops::FillPolygon;
use crate::ops::StrokePolyline;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polyline;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Segment;
use smearor_commons_geometry::Vec2;
use std::ops::Deref;
use std::ops::DerefMut;

/// The glyph's draw context: the render `target` plus the `swatch`
/// face [`Glyph::draw`](super::Glyph::draw) paints into. Derefs to
/// `T`, so every primitive op is a plain `canvas.fill_rect(...)` call;
/// the icon helpers [`Self::stroke_bar`] and [`Self::arrow_head`] ride
/// along as methods.
pub struct GlyphCanvas<'a, T: DrawPrimitiveOps + ?Sized> {
    target: &'a mut T,
    swatch: Rect<Pixels>,
}

impl<'a, T: DrawPrimitiveOps + ?Sized> GlyphCanvas<'a, T> {
    /// A canvas over `target` whose glyph area is `swatch` - the
    /// payload [`DrawIconOps::draw_glyph_icon`](crate::DrawIconOps::draw_glyph_icon)
    /// hands to [`Glyph::draw`](super::Glyph::draw).
    pub fn new(target: &'a mut T, swatch: Rect<Pixels>) -> Self {
        Self { target, swatch }
    }

    /// The swatch face - the glyph's paint area inside the rim.
    pub fn swatch(&self) -> Rect<Pixels> {
        self.swatch
    }

    /// A thin bar from `from` to `to` - arrow shafts, text strokes,
    /// grid lines the icon glyphs draw.
    pub fn stroke_bar(&mut self, from: Vec2<Pixels>, to: Vec2<Pixels>, color: Color<f64>) -> Result<(), T::Error> {
        self.stroke_polyline(StrokePolyline::new(Polyline::new(vec![from, to]), color, Pixels::new(2.0), 1.0))
    }

    /// A small triangle arrowhead at `tip`, its base pushed `tail`
    /// inward along the shaft - [`Segment::arrow_head`] supplies the
    /// wingspan (`atan(0.5)` wings off the shaft).
    pub fn arrow_head(&mut self, tip: Vec2<Pixels>, tail: Vec2<Pixels>, color: Color<f64>) -> Result<(), T::Error> {
        let shaft = Segment::new(tip + tail, tip);
        self.fill_polygon(FillPolygon::new(shaft.arrow_head(tail.magnitude_f64(), RotationRad::new(0.463648)), color, 1.0))
    }
}

impl<T: DrawPrimitiveOps + ?Sized> Deref for GlyphCanvas<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.target
    }
}

impl<T: DrawPrimitiveOps + ?Sized> DerefMut for GlyphCanvas<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.target
    }
}
