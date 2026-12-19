//! The [`DrawIndicatorOps`] capability trait and its draw specs.
//!
//! Indicators are read-only value displays — they carry no interaction
//! state (unlike the `DrawControlOps` widget family). New indicator
//! specs land as one file per spec; methods that can be composed over
//! the primitive ops come with a default implementation backends may
//! override for a fused or prettier pass.

mod badge;
mod gauge;
mod meter;
mod page_dots;
mod progress_bar;
mod segment_gauge;
mod sparkline;
mod spinner;
mod status_dot;

pub use badge::Badge;
pub use gauge::Gauge;
pub use meter::Meter;
pub use page_dots::PageDots;
pub use progress_bar::PROGRESS_BAR_BOTTOM_MARGIN;
pub use progress_bar::ProgressBar;
pub use segment_gauge::SegmentGauge;
pub use sparkline::Sparkline;
pub use spinner::Spinner;
pub use status_dot::StatusDot;

use crate::ops::DrawBackend;
use crate::ops::DrawPrimitiveOps;
use crate::ops::DrawTextOps;
use crate::ops::FillCircle;
use crate::ops::FillPolygon;
use crate::ops::FillRect;
use crate::ops::FillSector;
use crate::ops::StrokeArc;
use crate::ops::StrokePolyline;
use crate::ops::widget::geometry::centered_pen;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;

/// Fraction-based indicator drawing operations: progress bars,
/// circular gauges and discrete or sweeping value displays. Values
/// are clamped to `[0.0, 1.0]`.
///
/// Formerly `DrawProgressOps`; the old name stays reachable as a
/// deprecated alias via [`crate::ops::DrawProgressOps`].
pub trait DrawIndicatorOps: DrawBackend {
    /// Draw `bar`'s strip at the bottom of the view.
    fn draw_progress_bar(&mut self, bar: ProgressBar) -> Result<(), Self::Error>;

    /// Draw `gauge`: a faint `track` ring plus a `color` arc starting
    /// at 12 o'clock and sweeping `value` of a full turn clockwise
    /// (sysinfo `draw_gauge` lineage, generalized to `Fraction`
    /// semantics).
    ///
    /// Multi-arc gauges (network up/down) and threshold markers
    /// (temperature) stay consumer-side policy built on this primitive.
    fn draw_gauge(&mut self, gauge: Gauge) -> Result<(), Self::Error>;

    /// Draw `gauge` as `round(value·count)` lit [`SegmentGauge`]
    /// segments over a `track`-colored band.
    ///
    /// The default draws one [`FillSector`] for the band plus one per
    /// lit segment — backends may override for a fused pass.
    fn draw_segment_gauge(&mut self, gauge: SegmentGauge) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_segment_gauge(self, gauge)
    }

    /// Draw `meter` as `round(value·segments)` lit cells over a
    /// `track`-colored cell row.
    ///
    /// The default draws one [`FillRect`] per cell in `track` then
    /// overdraws the lit prefix in `color` — backends may override.
    fn draw_meter(&mut self, meter: Meter) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_meter(self, meter)
    }

    /// Draw `spinner`'s arc sweeping `head` of a turn starting at
    /// `angle`.
    ///
    /// The default draws one [`StrokeArc`] — backends may override.
    fn draw_spinner(&mut self, spinner: Spinner) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_spinner(self, spinner)
    }

    /// Draw `dot` plus its optional `halo` ring.
    ///
    /// The default draws two [`FillCircle`]s — backends may override.
    fn draw_status_dot(&mut self, dot: StatusDot) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_status_dot(self, dot)
    }

    /// Draw `dots`: `track`-colored dots, the `index` dot in `color`.
    ///
    /// The default draws one [`FillCircle`] per dot — backends may
    /// override.
    fn draw_page_dots(&mut self, dots: PageDots) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_page_dots(self, dots)
    }

    /// Draw `badge`: disc plus centered counter label.
    ///
    /// The default draws a [`FillCircle`] plus a centered text run —
    /// backends may override.
    fn draw_badge(&mut self, badge: Badge<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_badge(self, badge)
    }

    /// Draw `sparkline`: optional baseline-closed fill plus the
    /// curve stroke — both derive from [`Sparkline::points`].
    ///
    /// The default draws a [`FillPolygon`] (when `fill` is set) and a
    /// [`StrokePolyline`] — backends may override.
    fn draw_sparkline(&mut self, sparkline: Sparkline<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_sparkline(self, sparkline)
    }
}

fn default_segment_gauge<T: DrawIndicatorOps + DrawPrimitiveOps + ?Sized>(target: &mut T, gauge: SegmentGauge) -> Result<(), T::Error> {
    target.fill_sector(FillSector::new(gauge.annulus, gauge.arc, gauge.track, Alpha::OPAQUE))?;
    for arc in gauge.arc.segments(gauge.count, gauge.gap).iter().take(gauge.filled_segments()) {
        target.fill_sector(FillSector::new(gauge.annulus, *arc, gauge.color, Alpha::OPAQUE))?;
    }
    Ok(())
}

fn default_meter<T: DrawIndicatorOps + DrawPrimitiveOps + ?Sized>(target: &mut T, meter: Meter) -> Result<(), T::Error> {
    let cells = crate::ops::segments::segment_rects(meter.bounds, meter.orientation, meter.segments, meter.gap);
    for cell in &cells {
        target.fill_rect(FillRect::new(*cell, meter.track, Alpha::OPAQUE))?;
    }
    for cell in cells.iter().take(meter.filled_segments()) {
        target.fill_rect(FillRect::new(*cell, meter.color, Alpha::OPAQUE))?;
    }
    Ok(())
}

fn default_spinner<T: DrawIndicatorOps + DrawPrimitiveOps + ?Sized>(target: &mut T, spinner: Spinner) -> Result<(), T::Error> {
    if spinner.head.clamped() == Fraction::ZERO {
        return Ok(());
    }
    if let Some(track) = spinner.track {
        target.stroke_arc(StrokeArc::new(spinner.circle, Arc::FULL, track, spinner.line_width, Alpha::OPAQUE))?;
    }
    target.stroke_arc(StrokeArc::new(spinner.circle, spinner.arc(), spinner.color, spinner.line_width, Alpha::OPAQUE))
}

fn default_status_dot<T: DrawIndicatorOps + DrawPrimitiveOps + ?Sized>(target: &mut T, dot: StatusDot) -> Result<(), T::Error> {
    if let Some(halo) = dot.halo {
        target.fill_circle(FillCircle::new(dot.halo_circle(), halo, Alpha::OPAQUE))?;
    }
    target.fill_circle(FillCircle::new(dot.circle, dot.color, Alpha::OPAQUE))
}

fn default_page_dots<T: DrawIndicatorOps + DrawPrimitiveOps + ?Sized>(target: &mut T, dots: PageDots) -> Result<(), T::Error> {
    if dots.bounds.is_degenerate() || dots.count == 0 {
        return Ok(());
    }
    let radius = dots.dot_radius();
    let lit = dots.index_clamped();
    for i in 0..dots.count {
        let color = if Some(i) == lit { dots.color } else { dots.track };
        target.fill_circle(FillCircle::new(Circle::new(dots.dot_center(i), radius), color, Alpha::OPAQUE))?;
    }
    Ok(())
}

fn default_badge<T: DrawIndicatorOps + DrawPrimitiveOps + DrawTextOps + ?Sized>(target: &mut T, badge: Badge<'_>) -> Result<(), T::Error> {
    if badge.circle.radius <= 0.0 {
        return Ok(());
    }
    target.fill_circle(FillCircle::new(badge.circle, badge.color, Alpha::OPAQUE))?;
    if !badge.label.is_empty() {
        let font_size = badge.font_size();
        let pen = centered_pen(badge.circle.center, badge.label, badge.font, font_size.as_raw());
        target.draw_text(badge.font, pen, badge.label, font_size, badge.ink)?;
    }
    Ok(())
}

fn default_sparkline<T: DrawIndicatorOps + DrawPrimitiveOps + ?Sized>(target: &mut T, sparkline: Sparkline<'_>) -> Result<(), T::Error> {
    if sparkline.samples.len() < 2 || sparkline.bounds.is_degenerate() {
        return Ok(());
    }
    if let Some(fill) = sparkline.fill {
        target.fill_polygon(FillPolygon::new(sparkline.fill_polygon(), fill, Alpha::OPAQUE))?;
    }
    target.stroke_polyline(StrokePolyline::new(sparkline.polyline(), sparkline.color, sparkline.line_width, Alpha::OPAQUE))
}

impl<T: DrawIndicatorOps + ?Sized> DrawIndicatorOps for &mut T {
    fn draw_progress_bar(&mut self, bar: ProgressBar) -> Result<(), Self::Error> {
        (**self).draw_progress_bar(bar)
    }

    fn draw_gauge(&mut self, gauge: Gauge) -> Result<(), Self::Error> {
        (**self).draw_gauge(gauge)
    }

    fn draw_segment_gauge(&mut self, gauge: SegmentGauge) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_segment_gauge(self, gauge)
    }

    fn draw_meter(&mut self, meter: Meter) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_meter(self, meter)
    }

    fn draw_spinner(&mut self, spinner: Spinner) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_spinner(self, spinner)
    }

    fn draw_status_dot(&mut self, dot: StatusDot) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_status_dot(self, dot)
    }

    fn draw_page_dots(&mut self, dots: PageDots) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_page_dots(self, dots)
    }

    fn draw_badge(&mut self, badge: Badge<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_badge(self, badge)
    }

    fn draw_sparkline(&mut self, sparkline: Sparkline<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_sparkline(self, sparkline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::widget::Orientation;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Annulus;
    use smearor_commons_geometry::Arc;
    use smearor_commons_geometry::Circle;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::RotationRad;
    use smearor_commons_geometry::Size;
    use smearor_commons_geometry::Vec2;

    fn buffer() -> PixelBuffer<Rgba> {
        PixelBuffer::<Rgba>::new(Size::new(160, 120))
    }

    fn painted(buffer: &PixelBuffer<Rgba>) -> usize {
        buffer.pixels().as_chunks::<4>().0.iter().filter(|px| px.iter().any(|&b| b != 0)).count()
    }

    fn accent() -> Color<f64> {
        Color::<f64>::new(0.2, 0.5, 0.9)
    }

    #[test]
    fn draw_segment_gauge_lits_only_filled_prefix() {
        let mut buffer = buffer();
        let annulus = Annulus::new(Vec2::<Pixels>::new(80.0, 60.0), 30.0, 50.0);
        buffer
            .draw_segment_gauge(SegmentGauge::new(
                annulus,
                Arc::FULL,
                12,
                RotationRad::new(0.05),
                Fraction::HALF,
                accent(),
                Color::<f64>::new(0.1, 0.1, 0.1),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_meter_renders_cells() {
        let mut buffer = buffer();
        buffer
            .draw_meter(Meter::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 50.0), Vec2::<Pixels>::new(140.0, 12.0)),
                Orientation::Horizontal,
                10,
                Pixels::new(2.0),
                Fraction::new(0.6),
                accent(),
                Color::<f64>::new(0.1, 0.1, 0.1),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_spinner_renders_arc() {
        let mut buffer = buffer();
        buffer
            .draw_spinner(Spinner::new(
                Circle::new(Vec2::<Pixels>::new(80.0, 60.0), 30.0),
                RotationRad::new(1.0),
                Fraction::new(0.3),
                accent(),
                Pixels::new(4.0),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_spinner_zero_head_is_noop() {
        let mut buffer = buffer();
        buffer
            .draw_spinner(Spinner::new(
                Circle::new(Vec2::<Pixels>::new(80.0, 60.0), 30.0),
                RotationRad::ZERO,
                Fraction::ZERO,
                accent(),
                Pixels::new(4.0),
            ))
            .unwrap();
        assert_eq!(painted(&buffer), 0);
    }

    #[test]
    fn draw_page_dots_lits_index_dot() {
        let mut buffer = buffer();
        buffer
            .draw_page_dots(PageDots::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 50.0), Vec2::<Pixels>::new(120.0, 12.0)),
                4,
                2,
                accent(),
                Color::<f64>::new(0.1, 0.1, 0.1),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_badge_renders_disc_and_label() {
        let mut buffer = buffer();
        buffer
            .draw_badge(Badge::new(
                Circle::new(Vec2::<Pixels>::new(80.0, 60.0), 12.0),
                "3",
                accent(),
                Color::<f64>::new(1.0, 1.0, 1.0),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_sparkline_renders_curve_and_fill() {
        let mut buffer = buffer();
        let samples = [1.0, 4.0, 2.0, 5.0, 3.0];
        buffer
            .draw_sparkline(
                Sparkline::new(
                    Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(140.0, 40.0)),
                    &samples,
                    accent(),
                    Pixels::new(2.0),
                )
                .with_fill(accent().fade(0.3)),
            )
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_status_dot_renders_disc_and_halo() {
        let mut buffer = buffer();
        buffer
            .draw_status_dot(StatusDot::new(Circle::new(Vec2::<Pixels>::new(80.0, 60.0), 8.0), accent()).with_halo(accent().fade(0.3)))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }
}
