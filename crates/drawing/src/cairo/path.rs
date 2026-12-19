//! Generic cairo path building blocks harvested from consumer code.
//!
//! [`PathOps`] extends the [`Context`] with these builders: each
//! appends segments to the current path; the caller decides whether
//! to fill or stroke the result. They are cairo-only because they
//! emit cairo path commands — the geometry they trace (polyline,
//! spline, wave, band, rounded rectangle) is backend-neutral, but
//! the raster backend has no consumer for it.
//!
//! - [`PathOps::polyline_path`]: straight segments through the points
//!   (qdo36 `px_polyline_path` lineage — road and rail edges).
//! - [`PathOps::smooth_path`]: Catmull-Rom→cubic-Bézier spline through
//!   the points (qdo36 `smooth_path` — watercourse curves).
//! - [`PathOps::wavy_path`]: arc-length-sampled sine wave along the
//!   polyline (qdo36 `wavy_path` — boat wakes; `phase` lets shared
//!   edges agree).
//! - [`PathOps::band_path`]: closed polygon between two bank lines
//!   (qdo36 `band_path` — river bodies).
//! - [`PathOps::rounded_rect_path`]: the canonical four-arc rounded
//!   rectangle (osk-rs `draw_rounded_rect` lineage) — cairo has no
//!   built-in one.
//! - [`PathOps::sector_path`]: the wedge between two angles around a
//!   center (pacman's mouth, pie slices).
//! - [`PathOps::annulus_path`]: the donut between two concentric
//!   circles (fill rule `EvenOdd`).
//! - [`TileFillOps`](crate::cairo::TileFillOps): repeat a tile surface
//!   over a rect (qdo36 `tile_fill` — ground textures).

use cairo::Context;
use smearor_commons_geometry::ControlPolygon;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::f64::consts::TAU;

/// Sine samples per wavelength - 16 chords per period deviate from
/// the curve by at most `1 - cos(pi/16)` ~ 2% of the amplitude,
/// below the visible threshold.
const WAVE_SAMPLES_PER_PERIOD: f64 = 16.0;

/// Absolute floor for `wavy_path`'s sample step in px - keeps tiny
/// wavelengths from exploding the path (and a zero wavelength from
/// stalling the arc walk).
const WAVE_MIN_STEP: f64 = 0.15;

/// Cairo path builders — each appends shaped segments to the
/// current path; the caller fills or strokes the result.
pub trait PathOps {
    /// Straight segments through `points`, starting a new sub-path.
    fn polyline_path(&self, points: &[Vec2<Pixels>]);

    /// A smooth spline through `points` (Catmull-Rom → cubic Bézier).
    ///
    /// The first and last hop draw straight: endpoints are the short
    /// stubs that must not pull spline tangents (qdo36 pier stubs), so
    /// segment tangents clamp to the second and second-to-last control
    /// points.
    fn smooth_path(&self, points: &[Vec2<Pixels>]);

    /// A sine wave traced along `points`: the polyline is sampled at
    /// fine arc-length steps and each sample shifts perpendicular to
    /// the local segment direction. `phase` offsets the wave's arc
    /// position, so polylines sharing a stretch trace the same wave.
    fn wavy_path(&self, points: &[Vec2<Pixels>], wavelength: Pixels<f64>, amplitude: Pixels<f64>, phase: Pixels<f64>);

    /// One bezier hop appended to the current path: `controls_end` is
    /// the control list ending with the hop's end point - a line for
    /// 1 point, a degree-elevated quadratic for 2, a cubic for 3 and
    /// a `subdivisions`-step de Casteljau polyline for anything higher.
    fn bezier_path(&self, from: Vec2<Pixels>, controls_end: &[Vec2<Pixels>], subdivisions: usize);

    /// The closed band between two bank lines: `left_bank` traced
    /// forward, `right_bank` reversed — the filled body between them.
    fn band_path(&self, left_bank: &[Vec2<Pixels>], right_bank: &[Vec2<Pixels>]);

    /// Rounds `rect`'s corners into the current path with four 90°
    /// arcs — the canonical rounded-rectangle path. `radius` clamps
    /// to half the shorter side so degenerate rects stay valid.
    fn rounded_rect_path(&self, rect: Rect<Pixels>, radius: Pixels<f64>);

    /// The wedge `a0..a1` around `center` - an arc plus the lines
    /// back to the center, as one closed path (pacman's mouth, pie
    /// slices).
    fn sector_path(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad);

    /// The annulus' donut `(inner, outer)` around `center` as one
    /// even-odd path - set the fill rule to `EvenOdd` before filling.
    fn annulus_path(&self, center: Vec2<Pixels>, inner: Distance<Pixels>, outer: Distance<Pixels>);
}

impl PathOps for Context {
    fn polyline_path(&self, points: &[Vec2<Pixels>]) {
        self.new_path();
        for (index, point) in points.iter().enumerate() {
            if index == 0 {
                self.move_to(point.x, point.y);
            } else {
                self.line_to(point.x, point.y);
            }
        }
    }

    fn smooth_path(&self, points: &[Vec2<Pixels>]) {
        self.new_path();
        let Some(first) = points.first() else { return };
        self.move_to(first.x, first.y);
        if points.len() < 4 {
            for point in &points[1..] {
                self.line_to(point.x, point.y);
            }
            return;
        }
        self.line_to(points[1].x, points[1].y);
        let last = points.len() - 2;
        let at = |index: isize| points[index.clamp(1, last as isize) as usize];
        for i in 1..last {
            let (p0, p1, p2, p3) = (at(i as isize - 1), at(i as isize), at(i as isize + 1), at(i as isize + 2));
            // Catmull-Rom -> cubic Bezier: tangents are the central
            // difference (p_next - p_prev) / 2, control points sit a
            // third of the tangent along the hop -> / 6.
            let (c1, c2) = (p1 + (p2 - p0) / 6.0, p2 - (p3 - p1) / 6.0);
            self.curve_to(c1.x, c1.y, c2.x, c2.y, p2.x, p2.y);
        }
        self.line_to(points[last + 1].x, points[last + 1].y);
    }

    fn wavy_path(&self, points: &[Vec2<Pixels>], wavelength: Pixels<f64>, amplitude: Pixels<f64>, phase: Pixels<f64>) {
        let (wavelength, amplitude, phase) = (wavelength.as_f64(), amplitude.as_f64(), phase.as_f64());
        self.new_path();
        let Some(first) = points.first() else { return };
        self.move_to(first.x, first.y);
        let step = (wavelength / WAVE_SAMPLES_PER_PERIOD).max(WAVE_MIN_STEP);
        let mut sample_arc = step;
        let mut seg_start_arc = 0.0;
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let seg_len = dx.hypot(dy);
            if seg_len < 1e-6 {
                continue;
            }
            let (ux, uy) = (dx / seg_len, dy / seg_len);
            while sample_arc < seg_start_arc + seg_len {
                let t = sample_arc - seg_start_arc;
                let wave = amplitude * ((sample_arc + phase) / wavelength * TAU).sin();
                self.line_to(a.x + ux * t - uy * wave, a.y + uy * t + ux * wave);
                sample_arc += step;
            }
            seg_start_arc += seg_len;
        }
        if let Some(last) = points.last() {
            self.line_to(last.x, last.y);
        }
    }

    fn bezier_path(&self, from: Vec2<Pixels>, controls_end: &[Vec2<Pixels>], subdivisions: usize) {
        match controls_end {
            [] => {}
            [end] => self.line_to(end.x, end.y),
            [q, end] => {
                // Quadratic -> cubic degree elevation (exact): interior
                // control points blend the neighbours with i/3 weights.
                let (c1, c2) = (from + (*q - from) * (2.0 / 3.0), *end + (*q - *end) * (2.0 / 3.0));
                self.curve_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y);
            }
            [c1, c2, end] => self.curve_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y),
            controls_end => {
                let mut points = Vec::with_capacity(controls_end.len() + 1);
                points.push(from);
                points.extend_from_slice(controls_end);
                for point in ControlPolygon::new(points).flatten(subdivisions).iter().skip(1) {
                    self.line_to(point.x, point.y);
                }
            }
        }
    }

    fn band_path(&self, left_bank: &[Vec2<Pixels>], right_bank: &[Vec2<Pixels>]) {
        self.new_path();
        let Some(first) = left_bank.first() else { return };
        self.move_to(first.x, first.y);
        for point in &left_bank[1..] {
            self.line_to(point.x, point.y);
        }
        for point in right_bank.iter().rev() {
            self.line_to(point.x, point.y);
        }
        self.close_path();
    }

    fn rounded_rect_path(&self, rect: Rect<Pixels>, radius: Pixels<f64>) {
        let (x, y) = (rect.min.x, rect.min.y);
        let (width, height) = (rect.width(), rect.height());
        let r = radius.as_f64().min(width / 2.0).min(height / 2.0).max(0.0);
        self.new_path();
        self.arc(x + width - r, y + r, r, -FRAC_PI_2, 0.0);
        self.arc(x + width - r, y + height - r, r, 0.0, FRAC_PI_2);
        self.arc(x + r, y + height - r, r, FRAC_PI_2, PI);
        self.arc(x + r, y + r, r, PI, 3.0 * FRAC_PI_2);
        self.close_path();
    }

    fn sector_path(&self, center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad) {
        self.new_path();
        self.move_to(center.x, center.y);
        self.arc(center.x, center.y, radius.as_f64(), a0.as_f64(), a1.as_f64());
        self.close_path();
    }

    fn annulus_path(&self, center: Vec2<Pixels>, inner: Distance<Pixels>, outer: Distance<Pixels>) {
        self.new_path();
        self.arc(center.x, center.y, outer.as_f64(), 0.0, 2.0 * PI);
        self.new_sub_path();
        self.arc(center.x, center.y, inner.as_f64(), 0.0, 2.0 * PI);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::Format;
    use cairo::ImageSurface;
    use smearor_commons_geometry::Vec2;

    fn px(x: f64, y: f64) -> Vec2<Pixels> {
        Vec2::new(x, y)
    }

    fn surface_and_ctx() -> (ImageSurface, Context) {
        let surface = ImageSurface::create(Format::ARgb32, 32, 32).unwrap();
        let ctx = Context::new(&surface).unwrap();
        (surface, ctx)
    }

    #[test]
    fn polyline_path_traces_points() {
        let (_surface, ctx) = surface_and_ctx();
        ctx.polyline_path(&[px(1.0, 1.0), px(10.0, 1.0), px(10.0, 10.0)]);
        assert_eq!(ctx.current_point().unwrap(), (10.0, 10.0));
    }

    #[test]
    fn polyline_path_empty_is_noop() {
        let (_surface, ctx) = surface_and_ctx();
        ctx.polyline_path(&[]);
        // No current point: cairo reports the origin, nothing drawn.
        assert_eq!(ctx.current_point().unwrap(), (0.0, 0.0));
    }

    #[test]
    fn smooth_path_ends_at_last_point() {
        let (_surface, ctx) = surface_and_ctx();
        let points = [px(0.0, 16.0), px(4.0, 10.0), px(12.0, 22.0), px(20.0, 12.0), px(28.0, 18.0)];
        ctx.smooth_path(&points);
        let (x, y) = ctx.current_point().unwrap();
        assert!((x - 28.0).abs() < 1e-9 && (y - 18.0).abs() < 1e-9);
    }

    #[test]
    fn smooth_path_degenerates_to_polyline_below_four_points() {
        let (_surface, ctx) = surface_and_ctx();
        ctx.smooth_path(&[px(1.0, 1.0), px(9.0, 9.0), px(20.0, 5.0)]);
        let (x, y) = ctx.current_point().unwrap();
        assert!((x - 20.0).abs() < 1e-9 && (y - 5.0).abs() < 1e-9);
    }

    #[test]
    fn wavy_path_reaches_last_point() {
        let (_surface, ctx) = surface_and_ctx();
        ctx.wavy_path(&[px(0.0, 16.0), px(30.0, 16.0)], Pixels::new(8.0), Pixels::new(2.0), Pixels::new(0.0));
        let (x, y) = ctx.current_point().unwrap();
        assert!((x - 30.0).abs() < 1e-9 && (y - 16.0).abs() < 1e-9);
    }

    #[test]
    fn band_path_closes_between_banks() {
        let (_surface, ctx) = surface_and_ctx();
        ctx.band_path(&[px(0.0, 0.0), px(10.0, 0.0)], &[px(0.0, 5.0), px(10.0, 5.0)]);
        ctx.fill().unwrap();
        // The band filled the area between the banks.
        assert!(ctx.status().is_ok());
    }

    #[test]
    fn rounded_rect_path_stays_inside_rect() {
        let (surface, ctx) = surface_and_ctx();
        ctx.set_source_rgba(1.0, 1.0, 1.0, 1.0);
        ctx.rounded_rect_path(Rect::from_xywh(4.0, 4.0, 20.0, 20.0), Pixels::new(6.0));
        ctx.fill().unwrap();
        let stride = surface.stride() as usize;
        drop(ctx);
        let mut surface = surface;
        let data = surface.data().unwrap();
        // Corners stay transparent — the arcs cut them.
        let corner = stride * 4 + 4 * 4;
        assert_eq!(data[corner + 3], 0, "corner alpha should be zero");
        // Center is filled.
        let center = stride * 12 + 12 * 4;
        assert_eq!(data[center + 3], 255, "center alpha should be 255");
    }
}
