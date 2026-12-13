//! The [`DrawPrimitiveOps`] implementation for `CairoTarget`.
//!
//! One impl for the single cairo target type — unlike the buffer
//! backend there is no second packed-view target to delegate to.

use crate::cairo::CairoTarget;
use crate::cairo::path::polyline_path;
use crate::cairo::path::rounded_rect_path;
use crate::ops::BEZIER_SUBDIVISIONS;
use crate::ops::DrawPrimitiveOps;
use crate::ops::FillBezier;
use crate::ops::FillCircle;
use crate::ops::FillPolygon;
use crate::ops::FillRect;
use crate::ops::FillSector;
use crate::ops::StrokeArc;
use crate::ops::StrokeBezier;
use crate::ops::StrokeCircle;
use crate::ops::StrokePolygon;
use crate::ops::StrokePolyline;
use crate::ops::StrokeRect;
use crate::ops::StrokeSector;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use std::f64::consts::TAU;

impl DrawPrimitiveOps for CairoTarget {
    /// Fill the entire surface with `color`, preserving its alpha like
    /// the buffer `fill`: `Operator::Source` replaces destination pixels
    /// instead of compositing over them. `restore` runs even when
    /// `paint` fails so the context state stays balanced.
    fn fill_background(&mut self, color: impl Into<Color<u8>>) -> Result<(), Self::Error> {
        let color: Color<u8> = color.into();
        color.apply_alpha(&self.ctx, Alpha::from(color.a));
        self.ctx.save()?;
        self.ctx.set_operator(cairo::Operator::Source);
        let result = self.ctx.paint();
        self.ctx.restore()?;
        result
    }

    fn fill_rect(&mut self, spec: FillRect) -> Result<(), Self::Error> {
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        // `fill` preserves the path — start fresh so stale subpaths
        // from earlier ops are not repainted.
        self.ctx.new_path();
        if spec.corner_radius.as_raw() > 0.0 {
            rounded_rect_path(&self.ctx, spec.rect, Pixels::new(f64::from(spec.corner_radius.as_raw())));
        } else {
            self.ctx.rectangle(spec.rect.min.x, spec.rect.min.y, spec.rect.width(), spec.rect.height());
        }
        self.ctx.fill()
    }

    /// Stroke centered on the rect edge — cairo already centers strokes
    /// on the path, so the rectangle is emitted at `spec.rect` itself (the
    /// buffer impl needs the `inset(±w/2)` ring for its pixel scan).
    fn stroke_rect(&mut self, spec: StrokeRect) -> Result<(), Self::Error> {
        if spec.line_width.as_raw() <= 0.0 {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        self.ctx.new_path();
        if spec.corner_radius.as_raw() > 0.0 {
            rounded_rect_path(&self.ctx, spec.rect, Pixels::new(f64::from(spec.corner_radius.as_raw())));
        } else {
            self.ctx.rectangle(spec.rect.min.x, spec.rect.min.y, spec.rect.width(), spec.rect.height());
        }
        self.ctx.set_line_width(f64::from(spec.line_width.as_raw()));
        self.ctx.stroke()
    }

    fn stroke_circle(&mut self, spec: StrokeCircle) -> Result<(), Self::Error> {
        if spec.line_width.as_raw() <= 0.0 {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        self.ctx.new_path();
        self.ctx.arc(spec.circle.center.x, spec.circle.center.y, spec.circle.radius, 0.0, TAU);
        self.ctx.set_line_width(f64::from(spec.line_width.as_raw()));
        self.ctx.stroke()
    }

    fn stroke_polygon(&mut self, spec: StrokePolygon) -> Result<(), Self::Error> {
        if spec.line_width.as_raw() <= 0.0 {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        self.ctx.new_path();
        polyline_path(&self.ctx, &spec.polygon);
        self.ctx.close_path();
        self.ctx.set_line_width(f64::from(spec.line_width.as_raw()));
        self.ctx.stroke()
    }

    fn fill_circle(&mut self, spec: FillCircle) -> Result<(), Self::Error> {
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        // `arc` chains onto a stale current point with a stray chord -
        // each spec is a self-contained primitive like on the buffer
        // backend, so it starts on a fresh path.
        self.ctx.new_path();
        self.ctx.arc(spec.circle.center.x, spec.circle.center.y, spec.circle.radius, 0.0, TAU);
        self.ctx.fill()
    }

    fn stroke_arc(&mut self, spec: StrokeArc) -> Result<(), Self::Error> {
        if spec.line_width.as_raw() <= 0.0 {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        self.ctx.new_path();
        self.ctx.arc(
            spec.circle.center.x,
            spec.circle.center.y,
            spec.circle.radius,
            spec.arc.start.as_f64(),
            spec.arc.start.as_f64() + spec.arc.width.as_f64(),
        );
        self.ctx.set_line_width(f64::from(spec.line_width.as_raw()));
        self.ctx.set_line_cap(spec.cap.into());
        self.ctx.stroke()
    }

    fn fill_polygon(&mut self, spec: FillPolygon) -> Result<(), Self::Error> {
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        self.ctx.new_path();
        polyline_path(&self.ctx, &spec.polygon);
        self.ctx.close_path();
        self.ctx.fill()
    }

    /// Stroke centered on the segments like cairo — the open path
    /// gets `line_width` symmetric around the vertex polyline.
    fn stroke_polyline(&mut self, spec: StrokePolyline) -> Result<(), Self::Error> {
        if spec.line_width.as_raw() <= 0.0 {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        self.ctx.new_path();
        polyline_path(&self.ctx, spec.polyline.points());
        self.ctx.set_line_width(f64::from(spec.line_width.as_raw()));
        self.ctx.set_line_cap(spec.cap.into());
        self.ctx.stroke()
    }

    /// Vector-fidelity override: 2/3/4 control points map onto
    /// `line_to`/`curve_to` natively (a quadratic is promoted to its
    /// equivalent cubic); higher-order curves flatten to the default
    /// polyline.
    fn stroke_bezier(&mut self, spec: StrokeBezier) -> Result<(), Self::Error> {
        if spec.line_width.as_raw() <= 0.0 || spec.points.len() < 2 {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        let p = spec.points.as_slice();
        self.ctx.new_path();
        self.ctx.move_to(p[0].x, p[0].y);
        match p.len() {
            2 => self.ctx.line_to(p[1].x, p[1].y),
            3 => {
                // Quadratic → cubic: c1 = p0 + ⅔(p1−p0), c2 = p2 + ⅔(p1−p2).
                let (a, b, c) = (p[0], p[1], p[2]);
                let c1 = a + (b - a) * (2.0 / 3.0);
                let c2 = c + (b - c) * (2.0 / 3.0);
                self.ctx.curve_to(c1.x, c1.y, c2.x, c2.y, c.x, c.y);
            }
            4 => self.ctx.curve_to(p[1].x, p[1].y, p[2].x, p[2].y, p[3].x, p[3].y),
            _ => {
                let flattened = spec.flatten(BEZIER_SUBDIVISIONS);
                for point in flattened.points().iter().skip(1) {
                    self.ctx.line_to(point.x, point.y);
                }
            }
        }
        self.ctx.set_line_width(f64::from(spec.line_width.as_raw()));
        self.ctx.set_line_cap(spec.cap.into());
        self.ctx.stroke()
    }

    /// Vector-fidelity override: segment lengths 1/2/3 map onto
    /// `line_to`/promoted-cubic/`curve_to` natively (a quadratic is
    /// promoted to its equivalent cubic); higher-order segments
    /// flatten to `line_to` chains. The outline closes implicitly.
    fn fill_bezier(&mut self, spec: FillBezier) -> Result<(), Self::Error> {
        if spec.segments.is_empty() {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        self.ctx.new_path();
        self.ctx.move_to(spec.start.x, spec.start.y);
        let mut from = spec.start;
        for segment in &spec.segments {
            match segment.as_slice() {
                [] => {}
                [end] => self.ctx.line_to(end.x, end.y),
                [q, end] => {
                    // Quadratic → cubic: c1 = from + ⅔(q−from), c2 = end + ⅔(q−end).
                    let c1 = from + (*q - from) * (2.0 / 3.0);
                    let c2 = *end + (*q - *end) * (2.0 / 3.0);
                    self.ctx.curve_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y);
                }
                [c1, c2, end] => self.ctx.curve_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y),
                _ => {
                    let flattened = FillBezier::new(from, vec![segment.clone()], spec.color, spec.alpha).flatten(BEZIER_SUBDIVISIONS);
                    for point in flattened.0.iter().skip(1) {
                        self.ctx.line_to(point.x, point.y);
                    }
                }
            }
            if let Some(&end) = segment.last() {
                from = end;
            }
        }
        self.ctx.close_path();
        self.ctx.fill()
    }

    /// The sector outline: the same `arc`/`arc_negative` boundary as
    /// `fill_sector`, stroked instead of filled.
    fn stroke_sector(&mut self, spec: StrokeSector) -> Result<(), Self::Error> {
        if spec.line_width.as_raw() <= 0.0 {
            return Ok(());
        }
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        let center = spec.annulus.center;
        let (start, end) = (spec.arc.start.as_f64(), spec.arc.start.as_f64() + spec.arc.width.as_f64());
        self.ctx.new_path();
        self.ctx.arc(center.x, center.y, spec.annulus.outer, start, end);
        self.ctx.arc_negative(center.x, center.y, spec.annulus.inner, end, start);
        self.ctx.close_path();
        self.ctx.set_line_width(f64::from(spec.line_width.as_raw()));
        self.ctx.stroke()
    }

    /// The annulus sector as outer arc swept forward (`arc`) and
    /// inner arc swept back — `arc_negative` handles the wrap across
    /// the full turn through the un-normalized end direction. The spec
    /// is a self-contained primitive: it starts on a fresh path so a
    /// stale current point can't chain a stray chord into the sector.
    fn fill_sector(&mut self, spec: FillSector) -> Result<(), Self::Error> {
        spec.color.apply_alpha(&self.ctx, spec.alpha * spec.color.a);
        let center = spec.annulus.center;
        let (start, end) = (spec.arc.start.as_f64(), spec.arc.start.as_f64() + spec.arc.width.as_f64());
        self.ctx.new_path();
        self.ctx.arc(center.x, center.y, spec.annulus.outer, start, end);
        self.ctx.arc_negative(center.x, center.y, spec.annulus.inner, end, start);
        self.ctx.close_path();
        self.ctx.fill()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::Context;
    use cairo::Format;
    use cairo::ImageSurface;
    use smearor_commons_geometry::Circle;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    /// Render through a `CairoTarget` onto a fresh `ImageSurface` and
    /// return the raw surface bytes (ARgb32 = BGRA, premultiplied).
    fn render(size: Size<u32>, draw: impl FnOnce(&mut CairoTarget) -> Result<(), cairo::Error>) -> Vec<u8> {
        let mut surface = ImageSurface::create(Format::ARgb32, size.x as i32, size.y as i32).expect("image surface");
        {
            let ctx = Context::new(&surface).expect("context");
            let mut target = CairoTarget::new(&ctx, size);
            draw(&mut target).expect("draw operation");
        }
        surface.flush();
        surface.data().expect("surface data").to_vec()
    }

    fn px(data: &[u8], size: Size<u32>, x: u32, y: u32) -> [u8; 4] {
        let idx = (y * size.x + x) as usize * 4;
        data[idx..idx + 4].try_into().expect("pixel")
    }

    #[test]
    fn fill_background_paints_all_pixels() {
        let size = Size::new(8, 8);
        let data = render(size, |t| t.fill_background(Color::<u8>::new_rgba(255, 0, 0, 255)));
        // ARgb32 stores BGRA premultiplied: red = [B=0, G=0, R=255, A=255]
        assert_eq!(px(&data, size, 0, 0), [0, 0, 255, 255]);
        assert_eq!(px(&data, size, 7, 7), [0, 0, 255, 255]);
    }

    #[test]
    fn fill_background_preserves_alpha() {
        let size = Size::new(4, 4);
        let data = render(size, |t| t.fill_background(Color::<u8>::new_rgba(255, 0, 0, 128)));
        let pixel = px(&data, size, 1, 1);
        assert_eq!(pixel[3], 128, "alpha channel should be replaced, not composited");
        assert!((pixel[2] as i32 - 128).abs() <= 1, "premultiplied red should be ~128, got {}", pixel[2]);
    }

    #[test]
    fn fill_rect_covers_interior_only() {
        let size = Size::new(16, 16);
        let rect = Rect::<Pixels>::new(Vec2::new(4.0, 4.0), Vec2::new(8.0, 8.0));
        let data = render(size, |t| t.fill_rect(FillRect::new(rect, Color::<f64>::new(0.0, 1.0, 0.0), Alpha::OPAQUE)));
        assert_eq!(px(&data, size, 8, 8), [0, 255, 0, 255], "interior pixel");
        assert_eq!(px(&data, size, 0, 0), [0, 0, 0, 0], "outside corner");
        assert_eq!(px(&data, size, 15, 15), [0, 0, 0, 0], "outside edge");
    }

    #[test]
    fn fill_rect_rounded_clips_corners() {
        let size = Size::new(16, 16);
        let rect = Rect::<Pixels>::new(Vec2::new(2.0, 2.0), Vec2::new(12.0, 12.0));
        let data = render(size, |t| {
            t.fill_rect(FillRect::new(rect, Color::<f64>::new(0.0, 1.0, 0.0), Alpha::OPAQUE).with_corner_radius(Pixels::new(5.0)))
        });
        assert_eq!(px(&data, size, 8, 8), [0, 255, 0, 255], "interior pixel");
        assert_eq!(px(&data, size, 2, 2)[3], 0, "rounded corner stays empty");
    }

    #[test]
    fn stroke_rect_rounded_strokes_the_corner_arc() {
        let size = Size::new(16, 16);
        let rect = Rect::<Pixels>::new(Vec2::new(2.0, 2.0), Vec2::new(12.0, 12.0));
        let data = render(size, |t| {
            t.stroke_rect(StrokeRect::new(rect, Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(2.0), Alpha::OPAQUE).with_corner_radius(Pixels::new(4.0)))
        });
        // The corner arc passes through (6-4/√2, 6-4/√2) ~ (3.2, 3.2);
        // a sharp rect's inner exclusion band would leave it empty.
        assert!(px(&data, size, 3, 3)[3] > 0, "corner arc is stroked");
        assert!(px(&data, size, 2, 8)[3] > 0, "straight edge is stroked");
        assert_eq!(px(&data, size, 8, 8)[3], 0, "interior stays empty");
    }

    #[test]
    fn stroke_rect_covers_edges_only() {
        let size = Size::new(16, 16);
        let rect = Rect::<Pixels>::new(Vec2::new(4.0, 4.0), Vec2::new(8.0, 8.0));
        let data = render(size, |t| {
            t.stroke_rect(StrokeRect::new(rect, Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(2.0), Alpha::OPAQUE))
        });
        assert_eq!(px(&data, size, 4, 8)[3], 255, "left edge should be stroked");
        assert_eq!(px(&data, size, 8, 8), [0, 0, 0, 0], "center should be empty");
        assert_eq!(px(&data, size, 0, 0), [0, 0, 0, 0], "outside should be empty");
    }

    #[test]
    fn stroke_rect_zero_width_is_noop() {
        let size = Size::new(8, 8);
        let rect = Rect::<Pixels>::new(Vec2::new(1.0, 1.0), Vec2::new(6.0, 6.0));
        let data = render(size, |t| {
            t.stroke_rect(StrokeRect::new(rect, Color::<f64>::new(1.0, 1.0, 1.0), Pixels::new(0.0), Alpha::OPAQUE))
        });
        assert!(data.iter().all(|&b| b == 0));
    }

    #[test]
    fn fill_circle_covers_center_only() {
        let size = Size::new(16, 16);
        let circle = Circle::<Pixels>::new(Vec2::new(8.0, 8.0), 5.0);
        let data = render(size, |t| t.fill_circle(FillCircle::new(circle, Color::<f64>::new(0.0, 0.0, 1.0), Alpha::OPAQUE)));
        assert_eq!(px(&data, size, 8, 8), [255, 0, 0, 255], "center pixel");
        assert_eq!(px(&data, size, 0, 0), [0, 0, 0, 0], "corner outside");
    }

    #[test]
    fn fill_rect_alpha_composites() {
        let size = Size::new(4, 4);
        let rect = Rect::<Pixels>::new(Vec2::new(0.0, 0.0), Vec2::new(4.0, 4.0));
        let data = render(size, |t| t.fill_rect(FillRect::new(rect, Color::<f64>::new(1.0, 0.0, 0.0), Alpha::new(0.5))));
        let pixel = px(&data, size, 2, 2);
        assert!((pixel[3] as i32 - 128).abs() <= 1, "alpha ~128, got {}", pixel[3]);
        assert!((pixel[2] as i32 - 128).abs() <= 1, "premultiplied red ~128, got {}", pixel[2]);
    }
    #[test]
    fn stroke_bezier_paints_quadratic_and_cubic_natively() {
        let orange = Color::<f64>::new(1.0, 0.5, 0.0);
        for points in [
            vec![Vec2::<Pixels>::new(4.0, 40.0), Vec2::<Pixels>::new(24.0, 4.0), Vec2::<Pixels>::new(44.0, 40.0)],
            vec![
                Vec2::<Pixels>::new(4.0, 40.0),
                Vec2::<Pixels>::new(14.0, 4.0),
                Vec2::<Pixels>::new(34.0, 4.0),
                Vec2::<Pixels>::new(44.0, 40.0),
            ],
        ] {
            let data = render(Size::new(48, 48), |target| target.stroke_bezier(StrokeBezier::new(points, orange, Pixels::new(2.0), 1.0)));
            assert!(data.iter().any(|byte| *byte > 0));
        }
    }

    /// cairo `fill`/`stroke` preserve the current path — every op must
    /// open a fresh one, or later fills repaint earlier shapes.
    #[test]
    fn ops_do_not_repaint_stale_paths() {
        let red = Color::<f64>::new(1.0, 0.0, 0.0);
        let green = Color::<f64>::new(0.0, 1.0, 0.0);
        let blue = Color::<f64>::new(0.0, 0.0, 1.0);
        let data = render(Size::new(96, 48), |target| {
            target.fill_circle(FillCircle::new(Circle::new(Vec2::<Pixels>::new(12.0, 12.0), 6.0), red, 1.0))?;
            target.stroke_polyline(StrokePolyline::new(
                smearor_commons_geometry::Polyline::new(vec![Vec2::<Pixels>::new(24.0, 24.0), Vec2::<Pixels>::new(36.0, 24.0)]),
                red,
                Pixels::new(3.0),
                1.0,
            ))?;
            target.fill_rect(FillRect::new(Rect::new(Vec2::<Pixels>::new(48.0, 8.0), Vec2::<Pixels>::new(12.0, 12.0)), blue, 1.0))?;
            target.fill_polygon(FillPolygon::new(
                smearor_commons_geometry::Polygon::new(vec![Vec2::<Pixels>::new(70.0, 20.0), Vec2::<Pixels>::new(82.0, 20.0), Vec2::<Pixels>::new(76.0, 8.0)]),
                green,
                1.0,
            ))?;
            target.stroke_rect(StrokeRect::new(
                Rect::new(Vec2::<Pixels>::new(60.0, 30.0), Vec2::<Pixels>::new(12.0, 12.0)),
                blue,
                Pixels::new(2.0),
                1.0,
            ))
        });
        // BGRA premultiplied: the circle stays red, the polyline stays
        // red — nothing downstream repaints them in blue or green.
        let px = |x: usize, y: usize| &data[(y * 96 + x) * 4..(y * 96 + x) * 4 + 4];
        let circle = px(12, 12);
        assert!(circle[2] > 200 && circle[1] < 40, "circle repainted: {circle:?}");
        let polyline = px(30, 24);
        assert!(polyline[2] > 200 && polyline[0] < 40, "polyline restroked: {polyline:?}");
        let rect = px(54, 14);
        assert!(rect[0] > 200 && rect[2] < 40, "rect repainted: {rect:?}");
    }
}
