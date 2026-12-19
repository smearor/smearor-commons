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
use gtk4::gsk::Path;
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

    /// [`AppendPrimitiveOps::append_ring`] with a dash pattern -
    /// e.g. an orbit ring: `&[6.0, 6.0]` gives equal on/off runs.
    fn append_ring_dashed(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, width: Distance<Pixels>, dash: &[f32], color: Color<f64>);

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

    /// A stroked polyline through `points` - `cap` at the ends,
    /// `width` on the stroke. Nothing is cached: for dynamic
    /// geometry that changes every frame.
    fn append_polyline(&self, points: &[Vec2<Pixels>], width: Distance<Pixels>, cap: LineCap, color: Color<f64>);

    /// A closed polygon through `vertices` - filled with `fill`
    /// and/or stroked with (`width`, `color`) when given. Nothing
    /// is cached: for dynamic geometry that changes every frame.
    fn append_polygon(&self, vertices: &[Vec2<Pixels>], fill: Option<Color<f64>>, stroke: Option<(Distance<Pixels>, Color<f64>)>);

    /// A caller-built [`Path`] - filled with `fill` and/or stroked
    /// with `stroke`'s pen in the stroke color when given. The
    /// `Stroke` arrives configured (width, cap, join, dash); the
    /// color stays a parameter because it varies per paint.
    fn append_path(&self, path: &Path, fill: Option<Color<f64>>, stroke: Option<(&Stroke, Color<f64>)>);

    /// `paint` running under `transform` - the save/transform/
    /// restore idiom as one scoped call.
    fn with_transform(&self, transform: &Transform, paint: impl FnOnce(&Snapshot));
}

impl AppendPrimitiveOps for Snapshot {
    fn append_disc(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, color: Color<f64>) {
        let Some(path) = PathShape::circle(radius) else { return };
        self.with_transform(&Transform::new().translate(&Point::new(center.x as f32, center.y as f32)), |snapshot| {
            snapshot.append_fill(&path, FillRule::Winding, &RGBA::from(color));
        });
    }

    fn append_ring(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, width: Distance<Pixels>, color: Color<f64>) {
        let Some(path) = PathShape::circle(radius) else { return };
        let stroke = Stroke::new(width.as_f64() as f32);
        self.with_transform(&Transform::new().translate(&Point::new(center.x as f32, center.y as f32)), |snapshot| {
            snapshot.append_stroke(&path, &stroke, &RGBA::from(color));
        });
    }

    fn append_ring_dashed(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, width: Distance<Pixels>, dash: &[f32], color: Color<f64>) {
        let Some(path) = PathShape::circle(radius) else { return };
        let stroke = Stroke::new(width.as_f64() as f32);
        stroke.set_dash(dash);
        self.with_transform(&Transform::new().translate(&Point::new(center.x as f32, center.y as f32)), |snapshot| {
            snapshot.append_stroke(&path, &stroke, &RGBA::from(color));
        });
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
        let transform = Transform::new()
            .translate(&Point::new(center.x as f32, center.y as f32))
            .rotate(angle.to_degrees_f32());
        let diameter = diameter.as_f64();
        self.with_transform(&transform, |snapshot| {
            let half = (diameter / 2.0) as f32;
            snapshot.append_texture(texture, &Rect::new(-half, -half, diameter as f32, diameter as f32));
        });
    }

    fn append_polyline(&self, points: &[Vec2<Pixels>], width: Distance<Pixels>, cap: LineCap, color: Color<f64>) {
        let Some((first, rest)) = points.split_first() else { return };
        if rest.is_empty() {
            return;
        }
        let builder = PathBuilder::new();
        builder.move_to(first.x as f32, first.y as f32);
        for point in rest {
            builder.line_to(point.x as f32, point.y as f32);
        }
        let stroke = Stroke::new(width.as_f64() as f32);
        stroke.set_line_cap(cap);
        self.append_stroke(&builder.to_path(), &stroke, &RGBA::from(color));
    }

    fn append_polygon(&self, vertices: &[Vec2<Pixels>], fill: Option<Color<f64>>, stroke: Option<(Distance<Pixels>, Color<f64>)>) {
        let Some((first, rest)) = vertices.split_first() else { return };
        if rest.is_empty() {
            return;
        }
        let builder = PathBuilder::new();
        builder.move_to(first.x as f32, first.y as f32);
        for vertex in rest {
            builder.line_to(vertex.x as f32, vertex.y as f32);
        }
        builder.close();
        let path = builder.to_path();
        if let Some(fill) = fill {
            self.append_fill(&path, FillRule::Winding, &RGBA::from(fill));
        }
        if let Some((width, color)) = stroke {
            let stroke = Stroke::new(width.as_f64() as f32);
            self.append_stroke(&path, &stroke, &RGBA::from(color));
        }
    }

    fn append_path(&self, path: &Path, fill: Option<Color<f64>>, stroke: Option<(&Stroke, Color<f64>)>) {
        if let Some(fill) = fill {
            self.append_fill(path, FillRule::Winding, &RGBA::from(fill));
        }
        if let Some((stroke, color)) = stroke {
            self.append_stroke(path, stroke, &RGBA::from(color));
        }
    }

    fn with_transform(&self, transform: &Transform, paint: impl FnOnce(&Snapshot)) {
        self.save();
        self.transform(Some(transform));
        paint(self);
        self.restore();
    }
}
