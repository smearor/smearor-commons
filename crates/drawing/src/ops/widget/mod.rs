//! The widget foundation: shared enums, the interaction-state palette
//! and the [`DrawControlOps`] trait for state-driven controls — see
//! `concepts/planned/WIDGETS.md` for the full design.
//!
//! Every trait method carries a default implementation composed over
//! the primitive/text/icon ops (`fill_sectors` precedent): specs are
//! broken down to primitives inside the default, so backend impls of
//! this trait stay empty blocks and may override individual methods
//! for a fused or prettier pass. Defaults compose over trait methods —
//! `draw_button` renders its chrome through [`DrawControlOps::draw_panel`],
//! so a backend overriding `draw_panel` restyles every control.

mod button;
mod button_shape;
mod callout;
mod checkbox;
mod compass;
mod dial;
pub(crate) mod geometry;
mod icon_button;
mod icon_input;
mod orientation;
mod panel;
mod scrollbar;
mod sector_button;
mod segmented;
mod slider;
mod state;
mod stem_side;
mod stepper;
mod thumb_shape;
mod toggle;
mod wheel;

pub use button::Button;
pub use button_shape::ButtonShape;
pub use callout::Callout;
pub use checkbox::Checkbox;
pub use compass::Compass;
pub use dial::Dial;
pub use icon_button::IconButton;
pub use icon_input::IconInput;
pub use icon_input::IconResolver;
pub use orientation::Orientation;
pub use panel::Panel;
pub use scrollbar::ScrollBar;
pub use sector_button::SectorButton;
pub use segmented::SegmentedControl;
pub use slider::Slider;
pub use state::ControlColors;
pub use state::ControlState;
pub use stem_side::StemSide;
pub use stepper::Stepper;
pub use thumb_shape::ThumbShape;
pub use toggle::Toggle;
pub use wheel::Wheel;

use crate::ops::Codepoint;
use crate::ops::DrawBackend;
use crate::ops::DrawIconOps;
use crate::ops::DrawPrimitiveOps;
use crate::ops::DrawTextOps;
use crate::ops::FillCircle;
use crate::ops::FillPolygon;
use crate::ops::FillRect;
use crate::ops::FillSector;
use crate::ops::StrokeArc;
use crate::ops::StrokeCircle;
use crate::ops::StrokePolygon;
use crate::ops::StrokePolyline;
use crate::ops::StrokeRect;
use crate::ops::StrokeSector;
use geometry::CORNER_SEGMENTS;
use geometry::centered_pen;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_color::Luminance;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Polyline;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;

/// State-driven widget controls: buttons, toggles, sliders, dials and
/// friends. See the module docs for the default-composition contract.
pub trait DrawControlOps: DrawBackend {
    /// Draw `panel`: fill, optional border, optional title band.
    /// `corner_radius > 0` renders through the faceted rounded
    /// polygon on both backends.
    fn draw_panel(&mut self, panel: Panel) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_panel(self, panel)
    }

    /// Draw `button`: panel chrome, optional left-edge icon, centered
    /// label. The label centers via the font's real advances when a
    /// font is present, the `0.6 * size` estimate otherwise.
    fn draw_button(&mut self, button: Button<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps + DrawIconOps,
    {
        default_button(self, button)
    }

    /// Draw `toggle`: pill track with the value-side tinted, knob at
    /// [`Toggle::knob_center`].
    fn draw_toggle(&mut self, toggle: Toggle) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_toggle(self, toggle)
    }

    /// Draw `slider`: cross-axis-centered track strip, value fill,
    /// knob at [`Slider::knob_center`].
    fn draw_slider(&mut self, slider: Slider) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_slider(self, slider)
    }

    /// Draw `dial`: track arc over `dial.arc`'s range, value arc, and
    /// an indicator tick pointing at [`Dial::angle_for`]'s direction.
    fn draw_dial(&mut self, dial: Dial) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_dial(self, dial)
    }

    /// Draw `compass`: rim ring, tick bars at `compass.ticks`, hollow
    /// dots at `compass.targets`, the needle at `compass.needle`.
    fn draw_compass(&mut self, compass: Compass<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_compass(self, compass)
    }

    /// Draw `wheel`: rounded body, value-phased grip stripes, the
    /// accent band at [`Wheel::band_rect`], optional center detent.
    fn draw_wheel(&mut self, wheel: Wheel) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_wheel(self, wheel)
    }

    /// Draw `sector_button`: filled wedge with stroke ring, label
    /// centered on the arc bisector at [`SectorButton::label_anchor`].
    fn draw_sector_button(&mut self, button: SectorButton<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_sector_button(self, button)
    }

    /// Draw `checkbox`: tinted box, accent border, check mark fading
    /// in with `checked`.
    fn draw_checkbox(&mut self, checkbox: Checkbox) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_checkbox(self, checkbox)
    }

    /// Draw `segmented`: `track`-tinted cells, the selected cell lit
    /// with the accent stroke color, labels centered per cell.
    fn draw_segmented(&mut self, segmented: SegmentedControl<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_segmented(self, segmented)
    }

    /// Draw `stepper`: panel chrome, `−`/`+` glyphs centered in
    /// [`Stepper::minus_bounds`]/[`Stepper::plus_bounds`], the value
    /// centered in [`Stepper::label_bounds`].
    fn draw_stepper(&mut self, stepper: Stepper<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_stepper(self, stepper)
    }

    /// Draw `callout`: rounded bubble plus stem polygon aiming at
    /// `tip`, label centered in the bubble.
    fn draw_callout(&mut self, callout: Callout<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_callout(self, callout)
    }

    /// Draw `scrollbar`: `track` strip plus the thumb at
    /// [`ScrollBar::thumb_bounds`].
    fn draw_scrollbar(&mut self, scrollbar: ScrollBar) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_scrollbar(self, scrollbar)
    }

    /// Draw `icon_button`: disc or rect chrome plus the glyph —
    /// `IconInput::Named` resolves through `resolve`,
    /// `IconInput::Codepoint` draws the glyph directly.
    fn draw_icon_button(&mut self, button: IconButton<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawIconOps,
    {
        default_icon_button(self, button)
    }
}

fn default_panel<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, panel: Panel) -> Result<(), T::Error> {
    if panel.bounds.is_degenerate() {
        return Ok(());
    }
    if panel.corner_radius > Pixels::new(0.0) {
        let polygon = panel.bounds.rounded_polygon(panel.corner_radius.into(), CORNER_SEGMENTS);
        target.fill_polygon(FillPolygon::new(polygon.clone(), panel.fill, Alpha::OPAQUE))?;
        if let Some(border) = panel.border_color {
            target.stroke_polygon(StrokePolygon::new(polygon, border, panel.border_width, Alpha::OPAQUE))?;
        }
    } else {
        target.fill_rect(FillRect::new(panel.bounds, panel.fill, Alpha::OPAQUE))?;
        if let Some(border) = panel.border_color {
            target.stroke_rect(StrokeRect::new(panel.bounds, border, panel.border_width, Alpha::OPAQUE))?;
        }
    }
    if panel.title_height > Pixels::new(0.0) {
        let band = Rect::new(panel.bounds.min, Vec2::<Pixels>::new(panel.bounds.width(), panel.title_height.as_f64()));
        target.fill_rect(FillRect::new(band, panel.fill.lighten(0.08), Alpha::OPAQUE))?;
    }
    Ok(())
}

fn default_button<T: DrawControlOps + DrawPrimitiveOps + DrawTextOps + DrawIconOps + ?Sized>(target: &mut T, button: Button<'_>) -> Result<(), T::Error> {
    if button.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = button.state.derive(button.accent);
    target.draw_panel(
        Panel::new(button.bounds, colors.fill)
            .with_border(colors.stroke, Pixels::new(1.5))
            .with_corner_radius(button.corner_radius),
    )?;
    let center = button.bounds.center();
    let height = button.bounds.height();
    if let (Some(icon), Some(font)) = (button.icon, button.font) {
        let size = Pixels::new((height * 0.6) as f32);
        let icon_center = Vec2::<Pixels, f32>::new((button.bounds.min.x + height * 0.5) as f32, center.y as f32);
        target.draw_codepoint(Codepoint::new(font, icon, icon_center, size, colors.ink))?;
    }
    if !button.label.is_empty() {
        let font_size = Pixels::new((height * 0.4).max(8.0) as f32);
        let pen = centered_pen(center, button.label, button.font, font_size);
        target.draw_text(button.font, pen, button.label, font_size, colors.ink)?;
    }
    Ok(())
}

fn default_toggle<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, toggle: Toggle) -> Result<(), T::Error> {
    if toggle.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = toggle.state.derive(toggle.accent);
    let pill = toggle.bounds.rounded_polygon(Pixels::new(toggle.bounds.height() / 2.0), CORNER_SEGMENTS);
    target.fill_polygon(FillPolygon::new(pill, toggle.track, Alpha::OPAQUE))?;
    // Value side: the pill portion left of the knob, tinted. Starting
    // the fill at `min.x + knob_radius` keeps it inside the pill's
    // flat middle section — the cap never pokes out.
    if toggle.position.clamped() > Fraction::ZERO {
        let radius = toggle.knob_radius().as_f64();
        let knob_x = toggle.knob_center().x;
        let filled = Rect::<Pixels>::new(
            Vec2::<Pixels>::new(toggle.bounds.min.x + radius, toggle.bounds.min.y),
            Vec2::<Pixels>::new((knob_x - toggle.bounds.min.x - radius).max(0.0), toggle.bounds.height()),
        );
        target.fill_rect(FillRect::new(filled, colors.fill, Alpha::OPAQUE))?;
    }
    let knob = Circle::new(toggle.knob_center(), toggle.knob_radius().as_f64());
    target.fill_circle(FillCircle::new(knob, colors.stroke, Alpha::OPAQUE))?;
    Ok(())
}

fn default_slider<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, slider: Slider) -> Result<(), T::Error> {
    if slider.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = slider.state.derive(slider.accent);
    let thickness = (slider.knob_radius().as_f64() * 0.7).max(1.0);
    let (min, size) = match slider.orientation {
        Orientation::Horizontal => {
            let y = slider.bounds.center().y - thickness / 2.0;
            (Vec2::<Pixels>::new(slider.bounds.min.x, y), Vec2::<Pixels>::new(slider.bounds.width(), thickness))
        }
        Orientation::Vertical => {
            let x = slider.bounds.center().x - thickness / 2.0;
            (Vec2::<Pixels>::new(x, slider.bounds.min.y), Vec2::<Pixels>::new(thickness, slider.bounds.height()))
        }
    };
    target.fill_rect(FillRect::new(Rect::new(min, size), slider.track, Alpha::OPAQUE))?;
    let knob = slider.knob_center();
    let anchor = slider.anchor();
    let fill = match slider.orientation {
        Orientation::Horizontal => Rect::new(Vec2::<Pixels>::new(anchor.x.min(knob.x), min.y), Vec2::<Pixels>::new((knob.x - anchor.x).abs(), size.y)),
        Orientation::Vertical => Rect::new(Vec2::<Pixels>::new(min.x, anchor.y.min(knob.y)), Vec2::<Pixels>::new(size.x, (knob.y - anchor.y).abs())),
    };
    if fill.area() > 0.0 {
        target.fill_rect(FillRect::new(fill, colors.stroke, Alpha::OPAQUE))?;
    }
    for center in slider.notch_centers() {
        let (from, to) = match slider.orientation {
            Orientation::Horizontal => (Vec2::<Pixels>::new(center.x, min.y - 6.0), Vec2::<Pixels>::new(center.x, min.y - 2.0)),
            Orientation::Vertical => (Vec2::<Pixels>::new(center.x - 6.0, center.y), Vec2::<Pixels>::new(center.x - 2.0, center.y)),
        };
        target.stroke_polyline(StrokePolyline::new(Polyline::new(vec![from, to]), colors.stroke, Pixels::new(1.5f32), Alpha::OPAQUE))?;
    }
    match slider.thumb {
        ThumbShape::Round => {
            target.fill_circle(FillCircle::new(Circle::new(knob, slider.knob_radius().as_f64()), colors.stroke, Alpha::OPAQUE))?;
        }
        ThumbShape::Grip => {
            let grip = slider.grip_bounds();
            let radius = Pixels::new((grip.height().min(grip.width()) / 2.0) as f32);
            target.fill_rect(FillRect::new(grip, colors.stroke, Alpha::OPAQUE).with_corner_radius(radius))?;
            let groove = match slider.orientation {
                Orientation::Horizontal => Polyline::new(vec![
                    Vec2::<Pixels>::new(knob.x, grip.min.y + grip.height() * 0.3),
                    Vec2::<Pixels>::new(knob.x, grip.min.y + grip.height() * 0.7),
                ]),
                Orientation::Vertical => Polyline::new(vec![
                    Vec2::<Pixels>::new(grip.min.x + grip.width() * 0.3, knob.y),
                    Vec2::<Pixels>::new(grip.min.x + grip.width() * 0.7, knob.y),
                ]),
            };
            target.stroke_polyline(StrokePolyline::new(groove, colors.ink, Pixels::new(2.5f32), Alpha::new(0.8)))?;
        }
    }
    Ok(())
}

fn default_dial<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, dial: Dial) -> Result<(), T::Error> {
    let colors = dial.state.derive(dial.accent);
    target.stroke_arc(StrokeArc::new(dial.circle, dial.arc, dial.track, dial.line_width, Alpha::OPAQUE))?;
    let value = dial.value.clamped();
    if value > Fraction::ZERO {
        let value_arc = Arc::new(dial.arc.start, dial.arc.width * value);
        target.stroke_arc(StrokeArc::new(dial.circle, value_arc, colors.stroke, dial.line_width, Alpha::OPAQUE))?;
    }
    // Tick pointing at the value direction, inset from the rim.
    let direction = dial.angle_for(dial.value);
    let (inner, outer) = (dial.circle.radius * 0.55, dial.circle.radius * 0.85);
    let angle = direction.as_f64();
    let tick = Polyline::new(vec![
        Vec2::<Pixels>::new(dial.circle.center.x + inner * angle.cos(), dial.circle.center.y + inner * angle.sin()),
        Vec2::<Pixels>::new(dial.circle.center.x + outer * angle.cos(), dial.circle.center.y + outer * angle.sin()),
    ]);
    target.stroke_polyline(StrokePolyline::new(tick, colors.stroke, dial.line_width, Alpha::OPAQUE))?;
    Ok(())
}

fn default_compass<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, compass: Compass<'_>) -> Result<(), T::Error> {
    if compass.face.radius <= 0.0 {
        return Ok(());
    }
    let colors = compass.state.derive(compass.accent);
    let face = compass.face;
    // The knob body - an opaque backdrop disc under the rim, so the
    // accent reads against a known surface instead of whatever the
    // widget floats on.
    target.fill_circle(FillCircle::new(face, compass.track, Alpha::OPAQUE))?;
    target.stroke_circle(StrokeCircle::new(face, colors.stroke, Pixels::new(2.0f32), Alpha::OPAQUE))?;
    // The soft-target orbit - a faint guide ring the dots sit on.
    let orbit = face.radius - 18.0;
    if orbit > 0.0 {
        target.stroke_circle(StrokeCircle::new(Circle::new(face.center, orbit), colors.stroke, Pixels::new(1.0f32), Alpha::new(0.25)))?;
    }
    // Binding positions: bold ink tick bars reaching inward from the rim.
    for &angle in compass.ticks {
        let outer = face.center + Vec2::<Pixels>::from_polar(face.radius - 2.0, angle);
        let inner = face.center + Vec2::<Pixels>::from_polar(face.radius - 12.0, angle);
        target.stroke_polyline(StrokePolyline::new(Polyline::new(vec![outer, inner]), colors.ink, Pixels::new(3.0f32), Alpha::OPAQUE))?;
    }
    // Soft targets: hollow rings with a center dot on the orbit.
    for &angle in compass.targets {
        let center = face.center + Vec2::<Pixels>::from_polar(orbit, angle);
        target.stroke_circle(StrokeCircle::new(Circle::new(center, 3.5), colors.stroke, Pixels::new(1.5f32), Alpha::new(0.8)))?;
        target.fill_circle(FillCircle::new(Circle::new(center, 1.2), colors.stroke, Alpha::new(0.8)))?;
    }
    // The needle as a tapered wedge - a short tail, a wide base
    // behind the hub and a tip near the rim.
    let needle = compass.needle;
    let tip = face.center + Vec2::<Pixels>::from_polar(face.radius - 8.0, needle);
    let base = face.center + Vec2::<Pixels>::from_polar(face.radius * -0.14, needle);
    let left = base + Vec2::<Pixels>::from_polar(5.0, needle + RotationRad::new(FRAC_PI_2));
    let right = base + Vec2::<Pixels>::from_polar(5.0, needle - RotationRad::new(FRAC_PI_2));
    let wedge = vec![left, tip, right];
    target.fill_polygon(FillPolygon::new(Polygon::new(wedge.clone()), colors.stroke, Alpha::OPAQUE))?;
    target.stroke_polygon(StrokePolygon::new(Polygon::new(wedge), colors.ink, Pixels::new(1.5f32), Alpha::OPAQUE))?;
    target.stroke_circle(StrokeCircle::new(Circle::new(face.center, 4.5), colors.ink, Pixels::new(1.5f32), Alpha::OPAQUE))?;
    target.fill_circle(FillCircle::new(Circle::new(face.center, 2.0), compass.track, Alpha::OPAQUE))?;
    Ok(())
}

fn default_wheel<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, wheel: Wheel) -> Result<(), T::Error> {
    if wheel.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = wheel.state.derive(wheel.accent);
    let radius = wheel.corner_radius();
    let body = wheel.bounds.rounded_polygon(radius, CORNER_SEGMENTS);
    target.fill_polygon(FillPolygon::new(body, colors.fill, Alpha::OPAQUE))?;
    let stripe_width = Pixels::new((wheel.stripe_gap().as_f64() / 3.0).clamp(1.5, 3.0) as f32);
    for stripe in wheel.stripes() {
        target.stroke_polyline(StrokePolyline::new(Polyline::new(vec![stripe.from, stripe.to]), wheel.track, stripe_width, Alpha::OPAQUE))?;
    }
    let band_radius = Pixels::new((wheel.band_height().as_f64() / 2.0).min(4.0) as f32);
    target.fill_rect(FillRect::new(wheel.band_rect(), colors.stroke, Alpha::OPAQUE).with_corner_radius(band_radius))?;
    if wheel.detent {
        let inset = wheel.bounds.inset(Pixels::new(4.0));
        let center_y = wheel.bounds.center().y;
        target.stroke_polyline(StrokePolyline::new(
            Polyline::new(vec![Vec2::<Pixels>::new(inset.min.x, center_y), Vec2::<Pixels>::new(inset.right(), center_y)]),
            colors.ink,
            Pixels::new(1.5f32),
            Alpha::new(0.35),
        ))?;
    }
    Ok(())
}

fn default_sector_button<T: DrawControlOps + DrawPrimitiveOps + DrawTextOps + ?Sized>(target: &mut T, button: SectorButton<'_>) -> Result<(), T::Error> {
    let colors = button.state.derive(button.accent);
    target.fill_sector(FillSector::new(button.annulus, button.arc, colors.fill, Alpha::OPAQUE))?;
    target.stroke_sector(StrokeSector::new(button.annulus, button.arc, colors.stroke, Pixels::new(1.5), Alpha::OPAQUE))?;
    if !button.label.is_empty() {
        let font_size = Pixels::new((button.annulus.width_f64() * 0.45).max(8.0) as f32);
        let pen = centered_pen(button.label_anchor(), button.label, button.font, font_size);
        target.draw_text(button.font, pen, button.label, font_size, colors.ink)?;
    }
    Ok(())
}

fn default_checkbox<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, checkbox: Checkbox) -> Result<(), T::Error> {
    if checkbox.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = checkbox.state.derive(checkbox.accent);
    target.fill_rect(FillRect::new(checkbox.bounds, colors.fill, Alpha::OPAQUE))?;
    target.stroke_rect(StrokeRect::new(checkbox.bounds, colors.stroke, Pixels::new(1.5), Alpha::OPAQUE))?;
    let checked = checkbox.checked.clamped().as_f64();
    if checked > 0.0 {
        let width = (checkbox.bounds.width() * 0.12).max(1.0);
        target.stroke_polyline(StrokePolyline::new(
            checkbox.check_mark(),
            checkbox.ink.unwrap_or(colors.ink),
            Pixels::new(width as f32),
            checked,
        ))?;
    }
    Ok(())
}

fn default_segmented<T: DrawControlOps + DrawPrimitiveOps + DrawTextOps + ?Sized>(target: &mut T, segmented: SegmentedControl<'_>) -> Result<(), T::Error> {
    let cells = segmented.cells();
    if segmented.bounds.is_degenerate() || cells.is_empty() {
        return Ok(());
    }
    let colors = segmented.state.derive(segmented.accent);
    for (i, cell) in cells.iter().enumerate() {
        let fill = if Some(i) == segmented.selected_index() { colors.stroke } else { colors.fill };
        target.fill_rect(FillRect::new(*cell, fill, Alpha::OPAQUE))?;
    }
    target.stroke_rect(StrokeRect::new(segmented.bounds, colors.stroke, Pixels::new(1.5), Alpha::OPAQUE))?;
    let font_size = Pixels::new((segmented.bounds.height() * 0.4).max(8.0) as f32);
    for (i, (cell, label)) in cells.iter().zip(segmented.labels.iter()).enumerate() {
        if label.is_empty() {
            continue;
        }
        // The selected cell carries the solid accent — its label needs
        // a luminance-aware ink, the state ink would vanish on it.
        let ink = if Some(i) == segmented.selected_index() {
            if segmented.accent.luminance_709() > Luminance::HALF {
                Color::<f64>::BLACK.fade(0.82)
            } else {
                Color::<f64>::WHITE
            }
        } else {
            colors.ink
        };
        let pen = centered_pen(cell.center(), label, segmented.font, font_size);
        target.draw_text(segmented.font, pen, label, font_size, ink)?;
    }
    Ok(())
}

fn default_stepper<T: DrawControlOps + DrawPrimitiveOps + DrawTextOps + ?Sized>(target: &mut T, stepper: Stepper<'_>) -> Result<(), T::Error> {
    if stepper.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = stepper.state.derive(stepper.accent);
    target.draw_panel(Panel::new(stepper.bounds, colors.fill).with_border(colors.stroke, Pixels::new(1.5)))?;
    let cross = match stepper.orientation {
        Orientation::Horizontal => stepper.bounds.height(),
        Orientation::Vertical => stepper.bounds.width(),
    };
    let glyph_size = Pixels::new((cross * 0.5).max(8.0) as f32);
    for (sub, glyph) in [(stepper.minus_bounds(), "−"), (stepper.plus_bounds(), "+")] {
        let pen = centered_pen(sub.center(), glyph, stepper.font, glyph_size);
        target.draw_text(stepper.font, pen, glyph, glyph_size, colors.ink)?;
    }
    let label = stepper.label_bounds();
    if !label.is_degenerate() {
        let font_size = Pixels::new((cross * 0.4).max(8.0) as f32);
        let text = stepper.value.to_string();
        let pen = centered_pen(label.center(), &text, stepper.font, font_size);
        target.draw_text(stepper.font, pen, &text, font_size, colors.ink)?;
    }
    Ok(())
}

fn default_callout<T: DrawControlOps + DrawPrimitiveOps + DrawTextOps + ?Sized>(target: &mut T, callout: Callout<'_>) -> Result<(), T::Error> {
    if callout.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = callout.state.derive(callout.accent);
    target.fill_polygon(FillPolygon::new(callout.stem_polygon(), colors.fill, Alpha::OPAQUE))?;
    target.draw_panel(
        Panel::new(callout.bounds, colors.fill)
            .with_border(colors.stroke, Pixels::new(1.5))
            .with_corner_radius(callout.corner_radius),
    )?;
    if !callout.label.is_empty() {
        let font_size = Pixels::new((callout.bounds.height() * 0.4).max(8.0) as f32);
        let pen = centered_pen(callout.bounds.center(), callout.label, callout.font, font_size);
        target.draw_text(callout.font, pen, callout.label, font_size, colors.ink)?;
    }
    Ok(())
}

fn default_scrollbar<T: DrawControlOps + DrawPrimitiveOps + ?Sized>(target: &mut T, scrollbar: ScrollBar) -> Result<(), T::Error> {
    if scrollbar.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = scrollbar.state.derive(scrollbar.accent);
    target.fill_rect(FillRect::new(scrollbar.bounds, scrollbar.track, Alpha::OPAQUE))?;
    let thumb = scrollbar.thumb_bounds();
    target.fill_rect(FillRect::new(thumb, colors.stroke, Alpha::OPAQUE))
}

fn default_icon_button<T: DrawControlOps + DrawPrimitiveOps + DrawIconOps + ?Sized>(target: &mut T, button: IconButton<'_>) -> Result<(), T::Error> {
    if button.bounds.is_degenerate() {
        return Ok(());
    }
    let colors = button.state.derive(button.accent);
    match button.shape {
        ButtonShape::Circle => {
            target.fill_circle(FillCircle::new(button.circle(), colors.fill, Alpha::OPAQUE))?;
        }
        ButtonShape::Rect => {
            target.draw_panel(
                Panel::new(button.bounds, colors.fill)
                    .with_border(colors.stroke, Pixels::new(1.5))
                    .with_corner_radius(button.corner_radius),
            )?;
        }
    }
    let center = button.bounds.center();
    let size = Pixels::new((button.bounds.height().min(button.bounds.width()) * 0.6) as f32);
    let center_f32 = Vec2::<Pixels, f32>::new(center.x as f32, center.y as f32);
    let codepoint = match button.icon {
        IconInput::Named(name) => button.resolve.and_then(|resolve| resolve(name)),
        IconInput::Codepoint(codepoint) => Some(codepoint),
    };
    match (button.font, codepoint) {
        (Some(font), Some(codepoint)) => {
            target.draw_codepoint(Codepoint::new(font, codepoint, center_f32, size, colors.ink))?;
        }
        // Unresolvable glyph or missing font: the placeholder disc, at
        // button scale (not `draw_icon` — that op fills the whole
        // target, it is meant for icon-driven tiles).
        _ => {
            let placeholder = smearor_commons_geometry::Circle::new(center, size.as_f64() * 0.55);
            target.fill_circle(FillCircle::new(placeholder, colors.ink, 0.35))?;
        }
    }
    Ok(())
}

impl<T: DrawControlOps + ?Sized> DrawControlOps for &mut T {
    fn draw_panel(&mut self, panel: Panel) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_panel(self, panel)
    }

    fn draw_button(&mut self, button: Button<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps + DrawIconOps,
    {
        default_button(self, button)
    }

    fn draw_toggle(&mut self, toggle: Toggle) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_toggle(self, toggle)
    }

    fn draw_slider(&mut self, slider: Slider) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_slider(self, slider)
    }

    fn draw_dial(&mut self, dial: Dial) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_dial(self, dial)
    }

    fn draw_sector_button(&mut self, button: SectorButton<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_sector_button(self, button)
    }

    fn draw_checkbox(&mut self, checkbox: Checkbox) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_checkbox(self, checkbox)
    }

    fn draw_segmented(&mut self, segmented: SegmentedControl<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_segmented(self, segmented)
    }

    fn draw_stepper(&mut self, stepper: Stepper<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_stepper(self, stepper)
    }

    fn draw_callout(&mut self, callout: Callout<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawTextOps,
    {
        default_callout(self, callout)
    }

    fn draw_scrollbar(&mut self, scrollbar: ScrollBar) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps,
    {
        default_scrollbar(self, scrollbar)
    }

    fn draw_icon_button(&mut self, button: IconButton<'_>) -> Result<(), Self::Error>
    where
        Self: DrawPrimitiveOps + DrawIconOps,
    {
        default_icon_button(self, button)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Annulus;
    use smearor_commons_geometry::Circle;
    use smearor_commons_geometry::Fraction;
    use smearor_commons_geometry::RotationRad;
    use smearor_commons_geometry::Size;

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
    fn draw_panel_renders_pixels() {
        let mut buffer = buffer();
        buffer
            .draw_panel(Panel::new(Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(80.0, 40.0)), accent().fade(0.3)))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_panel_rounded_renders_faceted() {
        let mut buffer = buffer();
        buffer
            .draw_panel(
                Panel::new(Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(80.0, 40.0)), accent().fade(0.3))
                    .with_corner_radius(Pixels::new(8.0)),
            )
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_button_renders_label_and_chrome() {
        let mut buffer = buffer();
        buffer
            .draw_button(Button::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(80.0, 30.0)),
                "Apply",
                ControlState::Normal,
                accent(),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_toggle_renders_knob() {
        let mut buffer = buffer();
        buffer
            .draw_toggle(Toggle::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(60.0, 24.0)),
                Fraction::ONE,
                ControlState::Normal,
                accent(),
                Color::<f64>::new(0.2, 0.2, 0.2),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_slider_renders_track_and_knob() {
        let mut buffer = buffer();
        buffer
            .draw_slider(Slider::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 50.0), Vec2::<Pixels>::new(140.0, 20.0)),
                Orientation::Horizontal,
                Fraction::new(0.6),
                ControlState::Normal,
                accent(),
                Color::<f64>::new(0.2, 0.2, 0.2),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_dial_renders_arc_and_tick() {
        let mut buffer = buffer();
        buffer
            .draw_dial(Dial::new(
                Circle::new(Vec2::<Pixels>::new(80.0, 60.0), 40.0),
                Arc::new(RotationRad::new(-2.3), RotationRad::new(4.6)),
                Fraction::new(0.7),
                ControlState::Normal,
                accent(),
                Color::<f64>::new(0.2, 0.2, 0.2),
                Pixels::new(4.0),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_compass_renders_rim_ticks_and_needle() {
        let ticks = [RotationRad::new(0.0), RotationRad::new(std::f64::consts::FRAC_PI_2)];
        let targets = [RotationRad::new(std::f64::consts::PI)];
        let mut buffer = buffer();
        buffer
            .draw_compass(Compass::new(
                Circle::new(Vec2::<Pixels>::new(80.0, 60.0), 40.0),
                &ticks,
                &targets,
                RotationRad::new(1.0),
                ControlState::Normal,
                accent(),
                Color::<f64>::new(0.9, 0.9, 0.9),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_sector_button_renders_wedge() {
        let mut buffer = buffer();
        buffer
            .draw_sector_button(SectorButton::new(
                Annulus::new(Vec2::<Pixels>::new(80.0, 60.0), 20.0, 50.0),
                Arc::new(RotationRad::new(0.0), RotationRad::new(1.5)),
                "A",
                ControlState::Selected,
                accent(),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_checkbox_renders_box_and_check() {
        let mut buffer = buffer();
        buffer
            .draw_checkbox(Checkbox::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(24.0, 24.0)),
                Fraction::ONE,
                ControlState::Normal,
                accent(),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_segmented_renders_cells_and_labels() {
        let mut buffer = buffer();
        buffer
            .draw_segmented(SegmentedControl::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(140.0, 30.0)),
                Orientation::Horizontal,
                &["Low", "Mid", "High"],
                1,
                ControlState::Normal,
                accent(),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_stepper_renders_glyphs_and_value() {
        let mut buffer = buffer();
        buffer
            .draw_stepper(Stepper::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(140.0, 30.0)),
                3,
                ControlState::Normal,
                accent(),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_callout_renders_bubble_and_stem() {
        let mut buffer = buffer();
        buffer
            .draw_callout(Callout::new(
                Rect::new(Vec2::<Pixels>::new(20.0, 10.0), Vec2::<Pixels>::new(100.0, 40.0)),
                Vec2::<Pixels>::new(70.0, 100.0),
                "Hint",
                ControlState::Normal,
                accent(),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_scrollbar_renders_thumb() {
        let mut buffer = buffer();
        buffer
            .draw_scrollbar(ScrollBar::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(140.0, 10.0)),
                Orientation::Horizontal,
                Fraction::new(0.4),
                Fraction::new(0.3),
                ControlState::Normal,
                accent(),
                Color::<f64>::new(0.1, 0.1, 0.1),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn draw_icon_button_renders_disc() {
        let mut buffer = buffer();
        buffer
            .draw_icon_button(IconButton::new(
                Rect::new(Vec2::<Pixels>::new(50.0, 30.0), Vec2::<Pixels>::new(48.0, 48.0)),
                ButtonShape::Circle,
                IconInput::Named("play"),
                ControlState::Normal,
                accent(),
            ))
            .unwrap();
        assert!(painted(&buffer) > 0);
    }

    #[test]
    fn degenerate_specs_render_nothing() {
        let mut buffer = buffer();
        let zero = Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::ZERO);
        buffer.draw_panel(Panel::new(zero, accent())).unwrap();
        buffer.draw_button(Button::new(zero, "x", ControlState::Normal, accent())).unwrap();
        buffer
            .draw_toggle(Toggle::new(zero, Fraction::ONE, ControlState::Normal, accent(), accent()))
            .unwrap();
        buffer
            .draw_slider(Slider::new(zero, Orientation::Horizontal, Fraction::ONE, ControlState::Normal, accent(), accent()))
            .unwrap();
        assert_eq!(painted(&buffer), 0);
    }
}

#[cfg(all(test, feature = "png"))]
mod golden_tests {
    use super::*;
    use crate::ops::SnapshotOps;
    use smearor_commons_buffer::PixelBuffer;
    use smearor_commons_buffer::Rgba;
    use smearor_commons_color::Color;
    use smearor_commons_geometry::Fraction;
    use smearor_commons_geometry::Size;

    fn decode_rgba(png_bytes: &[u8]) -> (usize, usize, Vec<u8>) {
        let mut reader = png::Decoder::new(std::io::Cursor::new(png_bytes)).read_info().unwrap();
        let mut out = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut out).unwrap();
        (info.width as usize, info.height as usize, out)
    }

    fn pixel_at(rgba: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
        let offset = (y * width + x) * 4;
        [rgba[offset], rgba[offset + 1], rgba[offset + 2], rgba[offset + 3]]
    }

    /// Raster rendering is deterministic — decode the snapshot and
    /// check the pixels the default composition is contractually
    /// obliged to paint: accent knob + filled prefix, track-colored
    /// remainder, untouched background.
    #[test]
    fn slider_golden_pixel_spots() {
        let mut buffer = PixelBuffer::<Rgba>::new(Size::new(160, 120));
        let accent = Color::<f64>::new(0.2, 0.5, 0.9);
        let track = Color::<f64>::new(0.2, 0.2, 0.2);
        buffer
            .draw_slider(Slider::new(
                Rect::new(Vec2::<Pixels>::new(10.0, 50.0), Vec2::<Pixels>::new(140.0, 20.0)),
                Orientation::Horizontal,
                Fraction::HALF,
                ControlState::Normal,
                accent,
                track,
            ))
            .unwrap();
        let (width, _height, rgba) = decode_rgba(&buffer.snapshot_png().unwrap());

        // Knob center at value 0.5: mid-travel = x 80, center y 60.
        let knob = pixel_at(&rgba, width, 80, 60);
        assert!((knob[0] as i32 - 51).abs() <= 2, "knob r: {knob:?}");
        assert!((knob[1] as i32 - 128).abs() <= 2, "knob g: {knob:?}");
        assert!((knob[2] as i32 - 230).abs() <= 2, "knob b: {knob:?}");

        // Unfilled track beyond the knob (x 140, y 60): track color.
        let rest = pixel_at(&rgba, width, 140, 60);
        assert!((rest[0] as i32 - 51).abs() <= 2, "track: {rest:?}");
        assert_eq!(rest[0], rest[1]);
        assert_eq!(rest[1], rest[2]);

        // Untouched background stays transparent.
        assert_eq!(pixel_at(&rgba, width, 10, 10), [0, 0, 0, 0]);
    }
}
