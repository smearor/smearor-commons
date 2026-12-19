//! The [`DrawIndicatorOps`] implementation for [`CairoTarget`].

use crate::cairo::CairoTarget;
use crate::ops::DrawIndicatorOps;
use crate::ops::Gauge;
use crate::ops::PROGRESS_BAR_BOTTOM_MARGIN;
use crate::ops::ProgressBar;
use smearor_commons_color::Color;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;

impl DrawIndicatorOps for CairoTarget {
    /// The same strip the raster backend draws — `bar.height` tall,
    /// raised `PROGRESS_BAR_BOTTOM_MARGIN` off the bottom edge — as
    /// two rectangles: the filled fraction in `bar.color`, the rest
    /// darkened to a third.
    fn draw_progress_bar(&mut self, bar: ProgressBar) -> Result<(), Self::Error> {
        let ProgressBar { value, color, height } = bar;
        let size = self.size().to_f64();
        let bar_height = height.as_f64().max(0.0);
        let bar_y = (size.y - bar_height - PROGRESS_BAR_BOTTOM_MARGIN.as_f64()).max(0.0);
        let fill_width = size.x * value.clamped().as_f64();
        let track = Rect::new(Vec2::<Pixels>::y_axis(bar_y), Vec2::<Pixels>::new(size.x, bar_height));
        let (fill, rest) = track.split_at_x(fill_width);
        let rgba: Color<u8> = color.into();

        self.set_source_rgba(rgba);
        self.rectangle(fill);
        self.ctx.fill()?;

        if !rest.is_degenerate() {
            let track_color = rgba.darken(2.0 / 3.0).opaque();
            self.set_source_rgba(track_color);
            self.rectangle(rest);
            self.ctx.fill()?;
        }
        Ok(())
    }

    /// The gauge as two cairo arcs: the full `track` circle stroked,
    /// then the `value` arc stroked on top from 12 o'clock clockwise —
    /// cairo `arc` angles run clockwise in y-down user space, matching
    /// the raster backend's `RotationRad` convention.
    fn draw_gauge(&mut self, gauge: Gauge) -> Result<(), Self::Error> {
        let Gauge {
            center,
            radius,
            line_width,
            value,
            color,
            track,
        } = gauge;
        if line_width.is_degenerate() || radius <= line_width / 2.0 {
            return Ok(());
        }
        self.set_line_width(line_width);

        self.set_source_rgba(track);
        self.arc(center, radius, Arc::FULL);
        self.ctx.stroke()?;

        let sweep = RotationRad::FULL_TURN * value.clamped();
        if sweep > RotationRad::ZERO {
            self.set_source_rgba(color);
            self.arc(center, radius, Arc::new(RotationRad::new(-FRAC_PI_2), sweep));
            self.ctx.stroke()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::Context;
    use cairo::Format;
    use cairo::ImageSurface;
    use smearor_commons_geometry::Fraction;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    #[test]
    fn draw_progress_bar_fills_fraction() {
        let size = Size::new(10, 10);
        let surface = ImageSurface::create(Format::ARgb32, 10, 10).unwrap();
        let mut target = CairoTarget::new(&Context::new(&surface).unwrap(), size);
        target
            .draw_progress_bar(ProgressBar::new(Fraction::new(0.5), Color::<f64>::RED, Pixels::new(4.0)))
            .unwrap();
        drop(target);

        let mut surface = surface;
        surface.flush();
        let stride = surface.stride() as usize;
        let data = surface.data().unwrap();
        // Bar row y = 4 (10 - 4 - 2): left half filled red, right half
        // dimmed to a third. ARgb32 memory order is B,G,R,A.
        let filled = 4 * stride + 2 * 4;
        assert_eq!(data[filled + 2], 255, "filled part should be the bar color");
        let track = 4 * stride + 8 * 4;
        assert_eq!(data[track + 2], 85, "unfilled part should be a third of the color");
        assert_eq!(data[track + 3], 255, "track stays opaque");
    }

    #[test]
    fn draw_gauge_strokes_track_and_arc() {
        let size = Size::new(48, 48);
        let surface = ImageSurface::create(Format::ARgb32, 48, 48).unwrap();
        let mut target = CairoTarget::new(&Context::new(&surface).unwrap(), size);
        target
            .draw_gauge(Gauge::new(
                Vec2::<Pixels, f32>::new(24.0, 24.0),
                Pixels::new(16.0),
                Pixels::new(4.0),
                Fraction::new(0.25),
                Color::<f64>::RED,
                Color::<f64>::new(0.3, 0.3, 0.3),
            ))
            .unwrap();
        drop(target);

        let mut surface = surface;
        surface.flush();
        let stride = surface.stride() as usize;
        let data = surface.data().unwrap();
        // 12 o'clock point on the ring (24, 8): quarter arc covers it → red.
        let top = 8 * stride + 24 * 4;
        assert_eq!(data[top + 2], 255, "arc should paint the top of the ring");
        // 6 o'clock point on the ring (24, 40): outside the quarter →
        // the gray track (0.3 → ~76 per channel, R == B).
        let bottom = 40 * stride + 24 * 4;
        assert!(data[bottom + 3] > 0, "track should paint the bottom of the ring");
        assert_eq!(data[bottom + 2], data[bottom], "track is gray — equal red and blue channels");
    }
}

#[cfg(test)]
mod smoke_tests {
    use super::*;
    use crate::ops::Badge;
    use crate::ops::Gauge;
    use crate::ops::Meter;
    use crate::ops::Orientation;
    use crate::ops::PageDots;
    use crate::ops::ProgressBar;
    use crate::ops::SegmentGauge;
    use crate::ops::Sparkline;
    use crate::ops::Spinner;
    use crate::ops::StatusDot;
    use cairo::Context;
    use cairo::Format;
    use cairo::ImageSurface;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Annulus;
    use smearor_commons_geometry::Arc;
    use smearor_commons_geometry::Circle;
    use smearor_commons_geometry::Fraction;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::RotationRad;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    fn accent() -> Color<f64> {
        Color::<f64>::new(0.2, 0.5, 0.9)
    }

    fn bounds(x: f64, y: f64, w: f64, h: f64) -> Rect<Pixels> {
        Rect::new(Vec2::<Pixels>::new(x, y), Vec2::<Pixels>::new(w, h))
    }

    /// Renders `draw` on a fresh surface and counts non-zero bytes —
    /// the cairo analogue of the buffer-side `painted` smoke tests.
    fn painted_on_cairo(draw: impl FnOnce(&mut CairoTarget)) -> usize {
        let surface = ImageSurface::create(Format::ARgb32, 60, 60).unwrap();
        let context = Context::new(&surface).unwrap();
        {
            let mut target = CairoTarget::new(&context, Size::new(60, 60));
            draw(&mut target);
        }
        drop(context); // release the borrow before pixel readback
        let mut surface = surface;
        crate::cairo::pixel_buffer_from_surface(&mut surface)
            .unwrap()
            .pixels()
            .iter()
            .filter(|byte| **byte != 0)
            .count()
    }

    #[test]
    fn draw_progress_bar_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_progress_bar(ProgressBar::new(Fraction::new(0.6), accent(), Pixels::new(8.0)))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_gauge_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_gauge(Gauge::new(
                        Vec2::<Pixels, f32>::new(30.0, 30.0),
                        Pixels::new(20.0),
                        Pixels::new(4.0),
                        Fraction::new(0.7),
                        accent(),
                        Color::<f64>::new(0.15, 0.15, 0.15),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_segment_gauge_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_segment_gauge(SegmentGauge::new(
                        Annulus::new(Vec2::<Pixels>::new(30.0, 30.0), 14.0, 24.0),
                        Arc::FULL,
                        12,
                        RotationRad::new(0.06),
                        Fraction::new(0.6),
                        accent(),
                        Color::<f64>::new(0.15, 0.15, 0.15),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_meter_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_meter(Meter::new(
                        bounds(4.0, 20.0, 52.0, 20.0),
                        Orientation::Horizontal,
                        10,
                        Pixels::new(2.0),
                        Fraction::new(0.6),
                        accent(),
                        Color::<f64>::new(0.15, 0.15, 0.15),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_spinner_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_spinner(Spinner::new(
                        Circle::new(Vec2::<Pixels>::new(30.0, 30.0), 18.0),
                        RotationRad::new(0.8),
                        Fraction::new(0.7),
                        accent(),
                        Pixels::new(3.0),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_status_dot_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_status_dot(StatusDot::new(Circle::new(Vec2::<Pixels>::new(30.0, 30.0), 10.0), accent()).with_halo(accent().fade(0.3)))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_page_dots_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_page_dots(PageDots::new(bounds(6.0, 24.0, 48.0, 12.0), 5, 2, accent(), Color::<f64>::new(0.15, 0.15, 0.15)))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_badge_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_badge(Badge::new(
                        Circle::new(Vec2::<Pixels>::new(30.0, 30.0), 14.0),
                        "3",
                        accent(),
                        Color::<f64>::new(1.0, 1.0, 1.0),
                    ))
                    .unwrap();
            }) > 0
        );
    }

    #[test]
    fn draw_sparkline_renders_pixels() {
        assert!(
            painted_on_cairo(|target| {
                target
                    .draw_sparkline(
                        Sparkline::new(bounds(4.0, 10.0, 52.0, 40.0), &[1.0, 3.0, 2.0, 5.0, 4.0], accent(), Pixels::new(1.5)).with_fill(accent().fade(0.25)),
                    )
                    .unwrap();
            }) > 0
        );
    }
}
