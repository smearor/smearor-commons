//! The GSK primitives painters compose - the `arc`/`fill`/
//! `stroke`/texture idioms as render nodes on a [`Snapshot`],
//! through the [`AppendPrimitiveOps`] extension trait (the GSK
//! counterpart of `CairoTarget`'s `DrawPrimitiveOps`).

use crate::gsk::PathShape;
use gtk4::Snapshot;
use gtk4::gdk::RGBA;
use gtk4::gdk::Texture;
use gtk4::graphene::Point;
use gtk4::graphene::Rect;
use gtk4::gsk::FillRule;
use gtk4::gsk::LineCap;
use gtk4::gsk::PathBuilder;
use gtk4::gsk::Stroke;
use gtk4::gsk::Transform;
use gtk4::prelude::SnapshotExt;
use smearor_commons_color::Color;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// The `append_*` primitive painters on a [`Snapshot`]. Method
/// names stay in the `append_*` family so they sit naturally next
/// to `Snapshot`'s inherent `append_fill`/`append_stroke`/
/// `append_texture`.
pub trait AppendPrimitiveOps {
    /// A filled disc: `arc` + `fill` as a circle-path `FillNode`.
    /// The circle path is cached at the origin - position rides
    /// the transform, so the path object survives frame to frame.
    fn append_disc(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, color: Color<f64>);

    /// A stroked ring of `width` around `radius` - `arc` +
    /// `stroke`. Same cached-circle trick as
    /// [`AppendPrimitiveOps::append_disc`].
    fn append_ring(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, width: Distance<Pixels>, color: Color<f64>);

    /// A stroked arc `a0..a1` around `center` - the cached
    /// [`PathShape::arc`] outline plus a `StrokeNode`. For strokes
    /// whose angles and radius never move between frames.
    fn append_arc(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad, width: Distance<Pixels>, color: Color<f64>);

    /// The wedge `a0..a1` around `center`, filled - an arc plus
    /// the lines back to the center, as one closed cached path.
    fn append_sector(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad, color: Color<f64>);

    /// A radial marker line at `angle` on a disc of `radius` -
    /// round-capped, from 0.55 to 0.92 radii, 0.12 radii wide.
    fn append_spoke(&self, center: Vec2<Pixels>, angle: RotationRad, radius: Distance<Pixels>, color: Color<f64>);

    /// A sprite texture over the square `diameter` x `diameter`,
    /// rotated by `angle` around `center` - the translate-rotate-
    /// translate idiom as `TransformNode` + `TextureNode`.
    fn append_sprite(&self, texture: &Texture, center: Vec2<Pixels>, diameter: Distance<Pixels>, angle: RotationRad);
}

impl AppendPrimitiveOps for Snapshot {
    fn append_disc(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, color: Color<f64>) {
        let Some(path) = PathShape::circle(radius) else { return };
        self.save();
        self.transform(Some(&Transform::new().translate(&Point::new(center.x as f32, center.y as f32))));
        self.append_fill(&path, FillRule::Winding, &RGBA::from(color));
        self.restore();
    }

    fn append_ring(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, width: Distance<Pixels>, color: Color<f64>) {
        let Some(path) = PathShape::circle(radius) else { return };
        let stroke = Stroke::new(width.as_f64() as f32);
        self.save();
        self.transform(Some(&Transform::new().translate(&Point::new(center.x as f32, center.y as f32))));
        self.append_stroke(&path, &stroke, &RGBA::from(color));
        self.restore();
    }

    fn append_arc(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad, width: Distance<Pixels>, color: Color<f64>) {
        let Some(path) = PathShape::arc(center, radius, a0, a1) else { return };
        let stroke = Stroke::new(width.as_f64() as f32);
        self.append_stroke(&path, &stroke, &RGBA::from(color));
    }

    fn append_sector(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad, color: Color<f64>) {
        if let Some(path) = PathShape::sector(center, radius, a0, a1) {
            self.append_fill(&path, FillRule::Winding, &RGBA::from(color));
        }
    }

    fn append_spoke(&self, center: Vec2<Pixels>, angle: RotationRad, radius: Distance<Pixels>, color: Color<f64>) {
        let (sin, cos) = angle.as_f64().sin_cos();
        let radius = radius.as_f64();
        let at = |fraction: f64| Point::new((center.x + cos * radius * fraction) as f32, (center.y + sin * radius * fraction) as f32);
        let builder = PathBuilder::new();
        let from = at(0.55);
        builder.move_to(from.x(), from.y());
        let to = at(0.92);
        builder.line_to(to.x(), to.y());
        let stroke = Stroke::new((radius * 0.12) as f32);
        stroke.set_line_cap(LineCap::Round);
        self.append_stroke(&builder.to_path(), &stroke, &RGBA::from(color));
    }

    fn append_sprite(&self, texture: &Texture, center: Vec2<Pixels>, diameter: Distance<Pixels>, angle: RotationRad) {
        self.save();
        let transform = Transform::new()
            .translate(&Point::new(center.x as f32, center.y as f32))
            .rotate(angle.to_degrees_f32());
        let diameter = diameter.as_f64();
        self.transform(Some(&transform));
        let half = (diameter / 2.0) as f32;
        self.append_texture(texture, &Rect::new(-half, -half, diameter as f32, diameter as f32));
        self.restore();
    }
}
