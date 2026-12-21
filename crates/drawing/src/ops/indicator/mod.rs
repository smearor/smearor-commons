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
mod status_tile;
mod tile_cell;
mod tile_grid;
mod tile_icon;
mod tile_layout;
mod tile_lines;
mod tile_text;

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
pub use status_tile::STATUS_TILE_ICON_ANCHOR;
pub use status_tile::STATUS_TILE_ICON_MAX;
pub use status_tile::STATUS_TILE_INFO_ANCHOR;
pub use status_tile::STATUS_TILE_MAIN_ANCHOR;
pub use status_tile::StatusTile;
pub use tile_cell::TileCell;
pub use tile_grid::TILE_GRID_ICON_FILL;
pub use tile_grid::TILE_GRID_STACK_ICON_ANCHOR;
pub use tile_grid::TILE_GRID_STACK_ICON_FILL;
pub use tile_grid::TILE_GRID_STACK_TEXT_ANCHOR;
pub use tile_grid::TILE_GRID_STACK_TEXT_SCALE;
pub use tile_grid::TILE_GRID_TEXT_ANCHOR;
pub use tile_grid::TILE_GRID_TEXT_SCALE;
pub use tile_grid::TileGrid;
pub use tile_icon::TileIcon;
pub use tile_layout::TileLayout;
pub use tile_lines::TILE_MAX_LINES;
pub use tile_lines::TileLines;
pub use tile_text::TileText;

use crate::ops::Codepoint;
use crate::ops::DrawBackend;
use crate::ops::DrawPrimitiveOps;
use crate::ops::DrawTarget;
use crate::ops::DrawTextOps;
use crate::ops::FillCircle;
use crate::ops::FillPolygon;
use crate::ops::FillRect;
use crate::ops::FillSector;
use crate::ops::StrokeArc;
use crate::ops::StrokePolyline;
use crate::ops::widget::geometry::centered_pen;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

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

    /// Draw `tile`: the status-button composition — an icon slot over
    /// a main line over an info line, each optional, anchored as
    /// fractions of `tile.bounds`.
    fn draw_status_tile(&mut self, tile: StatusTile<'_>) -> Result<(), Self::Error>
    where
        Self: DrawTarget,
    {
        default_status_tile(self, tile)
    }

    /// Draw `tile_grid`: `tile_grid.bounds` partitioned by its
    /// [`smearor_commons_geometry::Grid`], each cell rendering its
    /// [`TileCell`] content.
    fn draw_tile_grid(&mut self, tile_grid: TileGrid<'_>) -> Result<(), Self::Error>
    where
        Self: DrawTarget,
    {
        default_tile_grid(self, tile_grid)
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
        let pen = centered_pen(badge.circle.center, badge.label, badge.font, font_size);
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

fn default_status_tile<T: DrawTarget + ?Sized>(target: &mut T, tile: StatusTile<'_>) -> Result<(), T::Error> {
    if tile.bounds.is_degenerate() {
        return Ok(());
    }
    if let Some(icon) = tile.icon {
        match icon.font {
            Some(font) => {
                let center = Vec2::<Pixels, f32>::new(
                    (tile.bounds.min.x + tile.bounds.size.x * 0.5) as f32,
                    (tile.bounds.min.y + tile.bounds.size.y * tile.icon_anchor().0) as f32,
                );
                let color: Color<u8> = icon.color.map(|c| c.into()).unwrap_or_else(|| target.default_text_color(tile.is_active));
                target.draw_codepoint(Codepoint::new(font, icon.codepoint, center, tile.icon_size(), color))?;
            }
            None => target.draw_icon_placeholder(tile.is_active, icon.color)?,
        }
    }
    for (index, line) in tile.lines.iter().enumerate() {
        if line.text.is_empty() {
            continue;
        }
        let baseline = (tile.bounds.min.y + tile.bounds.size.y * tile.line_anchor(index).0) as f32;
        target.draw_text_centered(line.font, line.text, Pixels::new(baseline), tile.line_size(index), line.color)?;
    }
    Ok(())
}

fn default_tile_grid<T: DrawTarget + ?Sized>(target: &mut T, tile_grid: TileGrid<'_>) -> Result<(), T::Error> {
    if tile_grid.bounds.is_degenerate() {
        return Ok(());
    }
    for (index, cell) in tile_grid.cells.iter().enumerate() {
        let Some(rect) = tile_grid.cell_rect(index as u32) else { break };
        let (w, h) = (rect.size.x as f32, rect.size.y as f32);
        let cell_x = |anchor: f64| (rect.min.x + rect.size.x * anchor) as f32;
        let cell_y = |anchor: f64| (rect.min.y + rect.size.y * anchor) as f32;
        match cell {
            TileCell::Empty => {}
            TileCell::Icon(icon) => {
                let center = Vec2::<Pixels, f32>::new(cell_x(0.5), cell_y(icon.anchor.map(|a| a.0 as f32).unwrap_or(0.5) as f64));
                draw_cell_icon(target, *icon, center, Pixels::new(w.min(h) * TILE_GRID_ICON_FILL), tile_grid.is_active)?;
            }
            TileCell::Text(line) => {
                if line.text.is_empty() {
                    continue;
                }
                let baseline = cell_y(line.anchor.map(|a| a.0).unwrap_or(TILE_GRID_TEXT_ANCHOR.0));
                let size = line.size.unwrap_or_else(|| TILE_GRID_TEXT_SCALE.resolve(Pixels::new(h)));
                draw_cell_text(target, *line, rect.min.x as f32, w, Pixels::new(baseline), size)?;
            }
            TileCell::Stack { icon, text } => {
                let center = Vec2::<Pixels, f32>::new(cell_x(0.5), cell_y(icon.anchor.map(|a| a.0).unwrap_or(TILE_GRID_STACK_ICON_ANCHOR.0)));
                draw_cell_icon(target, *icon, center, Pixels::new(w.min(h) * TILE_GRID_STACK_ICON_FILL), tile_grid.is_active)?;
                if !text.text.is_empty() {
                    let baseline = cell_y(text.anchor.map(|a| a.0).unwrap_or(TILE_GRID_STACK_TEXT_ANCHOR.0));
                    let size = text.size.unwrap_or_else(|| TILE_GRID_STACK_TEXT_SCALE.resolve(Pixels::new(h)));
                    draw_cell_text(target, *text, rect.min.x as f32, w, Pixels::new(baseline), size)?;
                }
            }
        }
    }
    Ok(())
}

/// Cell-local centered text. `draw_text_centered` centers on the whole
/// target, so each cell measures its run via `text_extent` and anchors
/// the pen at the cell's midpoint — clamped to the cell's left edge
/// when the run is wider than the cell.
fn draw_cell_text<T: DrawTarget + ?Sized>(
    target: &mut T,
    line: TileText<'_>,
    cell_min_x: f32,
    cell_width: f32,
    baseline: Pixels<f32>,
    size: Pixels<f32>,
) -> Result<(), T::Error> {
    let width = target
        .text_extent(line.font, line.text, size)
        .map(|extent| extent.x as f32)
        .unwrap_or(cell_width);
    let x = cell_min_x + ((cell_width - width).max(0.0)) / 2.0;
    target.draw_text(line.font, Vec2::<Pixels, f32>::new(x, baseline.as_raw()), line.text, size, line.color)
}

/// An icon slot inside a grid cell: the font glyph via
/// [`DrawIconOps::draw_codepoint`], or a small centered disc as the
/// cell-local placeholder when no font is attached.
fn draw_cell_icon<T: DrawTarget + ?Sized>(
    target: &mut T,
    icon: TileIcon,
    center: Vec2<Pixels, f32>,
    size: Pixels<f32>,
    is_active: bool,
) -> Result<(), T::Error> {
    let color: Color<u8> = icon.color.map(|c| c.into()).unwrap_or_else(|| target.default_text_color(is_active));
    match icon.font {
        Some(font) => target.draw_codepoint(Codepoint::new(font, icon.codepoint, center, icon.size.unwrap_or(size), color)),
        None => target.fill_circle(FillCircle::new(
            Circle::new(Vec2::<Pixels>::new(center.x.into(), center.y.into()), f64::from(size.0) / 2.0),
            color,
            Alpha::OPAQUE,
        )),
    }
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

    fn draw_status_tile(&mut self, tile: StatusTile<'_>) -> Result<(), Self::Error>
    where
        Self: DrawTarget,
    {
        default_status_tile(self, tile)
    }

    fn draw_tile_grid(&mut self, tile_grid: TileGrid<'_>) -> Result<(), Self::Error>
    where
        Self: DrawTarget,
    {
        default_tile_grid(self, tile_grid)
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
    use smearor_commons_geometry::Grid;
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
    fn draw_tile_grid_renders_cell_contents() {
        let mut buffer = buffer();
        let bounds = Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(160.0, 120.0));
        let cells = [
            TileCell::Text(TileText::new("a", accent())),
            TileCell::Stack {
                icon: TileIcon::new('x'),
                text: TileText::new("b", accent()),
            },
            TileCell::Empty,
            TileCell::Icon(TileIcon::new('y')),
        ];
        let tile_grid = TileGrid::new(bounds, Grid::new(2, 2)).with_cells(&cells).with_active(true);
        buffer.draw_tile_grid(tile_grid).unwrap();
        assert!(painted(&buffer) > 0);
        // Cell rects partition the bounds — adjacent edges coincide.
        assert_eq!(tile_grid.cell_rect(0).unwrap(), Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(80.0, 60.0)));
        assert!(tile_grid.cell_rect(4).is_none());
    }

    #[test]
    fn draw_tile_grid_empty_cells_still_paint_nothing() {
        let mut buffer = buffer();
        let bounds = Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(160.0, 120.0));
        buffer
            .draw_tile_grid(TileGrid::new(bounds, Grid::new(2, 2)).with_cells(&[TileCell::Empty]))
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

    #[test]
    fn draw_status_tile_renders_main_line_without_font() {
        let mut buffer = buffer();
        let tile = StatusTile::new(Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(160.0, 120.0)))
            .with_line(TileText::new("42%", accent()))
            .with_line(TileText::new("label", accent()).with_anchor(Fraction::HALF));
        buffer.draw_status_tile(tile).unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_status_tile_empty_is_noop() {
        let mut buffer = buffer();
        buffer
            .draw_status_tile(StatusTile::new(Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(160.0, 120.0))))
            .unwrap();
        assert_eq!(painted(&buffer), 0);
    }
}
