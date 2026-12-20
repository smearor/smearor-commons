//! Widget gallery — a contact sheet of every `DrawControlOps` and
//! `DrawIndicatorOps` spec rendered across all `ControlState`s.
//!
//! Renders the sheet on **both** backends — `widget_gallery_raster.png`
//! (software raster) and `widget_gallery_cairo.png` (cairo) — so the
//! documented raster/cairo fidelity gap is visible side by side.
//!
//! Run with:
//! ```sh
//! cargo run --example widget_gallery -p smearor-commons-drawing --features cairo,png
//! ```

use miette::IntoDiagnostic;
use miette::Result;
use miette::miette;
use nerd_fonts_rs::NerdFonts;
use nerd_fonts_rs::fonts::label_font;
use nerd_fonts_rs::fonts::nerd_font;
use nerd_fonts_rs::init;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_color::Color;
use smearor_commons_drawing::Badge;
use smearor_commons_drawing::Button;
use smearor_commons_drawing::ButtonShape;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::Callout;
use smearor_commons_drawing::Checkbox;
use smearor_commons_drawing::Dial;
use smearor_commons_drawing::IconButton;
use smearor_commons_drawing::IconInput;
use smearor_commons_drawing::Meter;
use smearor_commons_drawing::PageDots;
use smearor_commons_drawing::ScrollBar;
use smearor_commons_drawing::SectorButton;
use smearor_commons_drawing::SegmentGauge;
use smearor_commons_drawing::SegmentedControl;
use smearor_commons_drawing::Slider;
use smearor_commons_drawing::Sparkline;
use smearor_commons_drawing::Spinner;
use smearor_commons_drawing::StatusDot;
use smearor_commons_drawing::Stepper;
use smearor_commons_drawing::ThumbShape;
use smearor_commons_drawing::Toggle;
use smearor_commons_drawing::Wheel;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use std::error::Error;
use std::fs::File;

const CELL_W: u32 = 176;
const CELL_H: u32 = 56;
const LABEL_W: u32 = 4;

const STATES: [ControlState; 5] = [
    ControlState::Normal,
    ControlState::Hovered,
    ControlState::Pressed,
    ControlState::Selected,
    ControlState::Disabled,
];

const ACCENT: Color<f64> = Color::<f64>::new(0.2, 0.5, 0.9);
const TRACK: Color<f64> = Color::<f64>::new(0.15, 0.16, 0.18);
const BACKGROUND: Color<f64> = Color::<f64>::new(0.07, 0.08, 0.10);

fn cell_bounds() -> Rect<Pixels> {
    Rect::new(Vec2::<Pixels>::new(6.0, 6.0), Vec2::<Pixels>::new(f64::from(CELL_W) - 12.0, f64::from(CELL_H) - 12.0))
}

/// Resolves a `nf-*` icon name to its codepoint for
/// `IconInput::Named`.
fn resolve_codepoint(name: &str) -> Option<char> {
    NerdFonts::codepoint(name).map(|codepoint| codepoint.as_char())
}

type Scene<T> = fn(&mut T, ControlState) -> Result<(), Box<dyn Error>>;

fn scene_button<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let mut button = Button::new(cell_bounds(), "Apply", state, ACCENT).with_corner_radius(Pixels::new(6.0));
    button.font = label_font();
    target.draw_button(button)?;
    Ok(())
}

fn scene_icon_button<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(60.0, 4.0), Vec2::<Pixels>::new(48.0, 48.0));
    let mut button = IconButton::new(bounds, ButtonShape::Circle, IconInput::Named("nf-fa-play"), state, ACCENT);
    button.font = nerd_font();
    button.resolve = Some(&resolve_codepoint);
    target.draw_icon_button(button)?;
    Ok(())
}

fn scene_toggle<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(50.0, 14.0), Vec2::<Pixels>::new(76.0, 28.0));
    target.draw_toggle(Toggle::new(bounds, Fraction::new(0.7), state, ACCENT, TRACK))?;
    Ok(())
}

fn scene_checkbox<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(70.0, 12.0), Vec2::<Pixels>::new(32.0, 32.0));
    target.draw_checkbox(Checkbox::new(bounds, Fraction::ONE, state, ACCENT))?;
    Ok(())
}

fn scene_slider<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(10.0, 18.0), Vec2::<Pixels>::new(156.0, 20.0));
    target.draw_slider(Slider::new(bounds, Orientation::Horizontal, Fraction::new(0.65), state, ACCENT, TRACK))?;
    Ok(())
}

fn scene_dial<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    use std::f64::consts::PI;
    let circle = Circle::new(Vec2::<Pixels>::new(88.0, 30.0), 20.0);
    let arc = Arc::new(RotationRad::new(PI * 0.75), RotationRad::new(PI * 1.5));
    target.draw_dial(Dial::new(circle, arc, Fraction::new(0.6), state, ACCENT, TRACK, Pixels::new(3.0)))?;
    Ok(())
}

fn scene_fader<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(60.0, 6.0), Vec2::<Pixels>::new(56.0, 44.0));
    let slider = Slider::new(bounds, Orientation::Vertical, Fraction::new(0.65), state, ACCENT, TRACK)
        .with_thumb(ThumbShape::Grip)
        .with_inverted(true);
    target.draw_slider(slider)?;
    Ok(())
}

fn scene_drawbar<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(80.0, 6.0), Vec2::<Pixels>::new(40.0, 44.0));
    let slider = Slider::new(bounds, Orientation::Vertical, Fraction::new(0.5), state, ACCENT, TRACK)
        .with_thumb(ThumbShape::Grip)
        .with_notches(9);
    target.draw_slider(slider)?;
    Ok(())
}

fn scene_wheel<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(70.0, 4.0), Vec2::<Pixels>::new(36.0, 48.0));
    target.draw_wheel(Wheel::new(bounds, Fraction::new(0.6), state, ACCENT, TRACK).with_detent(true))?;
    Ok(())
}

fn scene_stepper<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let mut stepper = Stepper::new(cell_bounds(), 3, state, ACCENT);
    stepper.font = label_font();
    target.draw_stepper(stepper)?;
    Ok(())
}

fn scene_stepper_vertical<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(70.0, 4.0), Vec2::<Pixels>::new(36.0, 48.0));
    let mut stepper = Stepper::new(bounds, 3, state, ACCENT).with_orientation(Orientation::Vertical);
    stepper.font = label_font();
    target.draw_stepper(stepper)?;
    Ok(())
}

fn scene_segmented<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let mut segmented = SegmentedControl::new(cell_bounds(), Orientation::Horizontal, &["Low", "Mid", "High"], 1, state, ACCENT);
    segmented.font = label_font();
    target.draw_segmented(segmented)?;
    Ok(())
}

fn scene_scrollbar<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(6.0, 22.0), Vec2::<Pixels>::new(164.0, 12.0));
    target.draw_scrollbar(ScrollBar::new(bounds, Orientation::Horizontal, Fraction::new(0.4), Fraction::new(0.3), state, ACCENT, TRACK))?;
    Ok(())
}

fn scene_sector_button<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let annulus = Annulus::new(Vec2::<Pixels>::new(88.0, 34.0), 12.0, 26.0);
    let mut button = SectorButton::new(annulus, Arc::new(RotationRad::new(-1.9), RotationRad::new(2.6)), "A", state, ACCENT);
    button.font = label_font();
    target.draw_sector_button(button)?;
    Ok(())
}

fn scene_callout<T>(target: &mut T, state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(30.0, 6.0), Vec2::<Pixels>::new(110.0, 30.0));
    let mut callout = Callout::new(bounds, Vec2::<Pixels>::new(140.0, 52.0), "Hint", state, ACCENT);
    callout.font = label_font();
    target.draw_callout(callout)?;
    Ok(())
}

fn scene_meter<T>(target: &mut T, _state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(6.0, 16.0), Vec2::<Pixels>::new(164.0, 24.0));
    target.draw_meter(Meter::new(bounds, Orientation::Horizontal, 12, Pixels::new(2.0), Fraction::new(0.65), ACCENT, TRACK))?;
    Ok(())
}

fn scene_segment_gauge<T>(target: &mut T, _state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let annulus = Annulus::new(Vec2::<Pixels>::new(88.0, 32.0), 14.0, 24.0);
    target.draw_segment_gauge(SegmentGauge::new(annulus, Arc::FULL, 16, RotationRad::new(0.06), Fraction::new(0.6), ACCENT, TRACK))?;
    Ok(())
}

fn scene_spinner<T>(target: &mut T, _state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    target.draw_spinner(Spinner::new(
        Circle::new(Vec2::<Pixels>::new(88.0, 28.0), 16.0),
        RotationRad::new(0.8),
        Fraction::new(0.7),
        ACCENT,
        Pixels::new(3.0),
    ))?;
    Ok(())
}

fn scene_status_dot<T>(target: &mut T, _state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    target.draw_status_dot(StatusDot::new(Circle::new(Vec2::<Pixels>::new(88.0, 28.0), 8.0), ACCENT).with_halo(ACCENT.fade(0.3)))?;
    Ok(())
}

fn scene_page_dots<T>(target: &mut T, _state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let bounds = Rect::new(Vec2::<Pixels>::new(20.0, 20.0), Vec2::<Pixels>::new(136.0, 16.0));
    target.draw_page_dots(PageDots::new(bounds, 5, 2, ACCENT, TRACK))?;
    Ok(())
}

fn scene_badge<T>(target: &mut T, _state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let mut badge = Badge::new(Circle::new(Vec2::<Pixels>::new(88.0, 28.0), 14.0), "3", ACCENT, Color::<f64>::new(1.0, 1.0, 1.0));
    badge.font = label_font();
    target.draw_badge(badge)?;
    Ok(())
}

fn scene_sparkline<T>(target: &mut T, _state: ControlState) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    static SAMPLES: [f64; 16] = [1.0, 3.0, 2.0, 5.0, 4.0, 7.0, 5.0, 8.0, 6.0, 9.0, 7.0, 6.0, 8.0, 5.0, 7.0, 9.0];
    let bounds = Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(156.0, 36.0));
    target.draw_sparkline(Sparkline::new(bounds, &SAMPLES, ACCENT, Pixels::new(1.5)).with_fill(ACCENT.fade(0.25)))?;
    Ok(())
}

fn scenes<T>() -> Vec<(&'static str, Scene<T>)>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    vec![
        ("button", scene_button),
        ("icon_button", scene_icon_button),
        ("toggle", scene_toggle),
        ("checkbox", scene_checkbox),
        ("slider", scene_slider),
        ("fader", scene_fader),
        ("drawbar", scene_drawbar),
        ("wheel", scene_wheel),
        ("dial", scene_dial),
        ("stepper", scene_stepper),
        ("stepper_v", scene_stepper_vertical),
        ("segmented", scene_segmented),
        ("scrollbar", scene_scrollbar),
        ("sector_button", scene_sector_button),
        ("callout", scene_callout),
        ("meter", scene_meter),
        ("segment_gauge", scene_segment_gauge),
        ("spinner", scene_spinner),
        ("status_dot", scene_status_dot),
        ("page_dots", scene_page_dots),
        ("badge", scene_badge),
        ("sparkline", scene_sparkline),
    ]
}

/// Renders the sheet on the raster backend: one `PixelBuffer` per
/// cell, row-copied into the sheet, dumped via `SnapshotOps`.
fn render_raster(path: &str) -> Result<()> {
    let columns = scenes::<PixelBuffer<Rgba>>().len() as u32;
    let sheet_size = Size::new(CELL_W * columns + LABEL_W, CELL_H * STATES.len() as u32 + LABEL_W);
    let mut sheet = PixelBuffer::<Rgba>::new(sheet_size);
    sheet.fill_background(BACKGROUND).into_diagnostic()?;

    for (column, (name, scene)) in scenes::<PixelBuffer<Rgba>>().iter().enumerate() {
        for (row, state) in STATES.iter().enumerate() {
            let mut cell = PixelBuffer::<Rgba>::new(Size::new(CELL_W, CELL_H));
            scene(&mut cell, *state).map_err(|error| miette!("scene {name}/{state:?} failed: {error}"))?;
            // BlitOps composites the cell into the sheet — the
            // Write-side counterpart of `SnapshotOps` below.
            let dest = Rect::new(
                Vec2::<Pixels>::new((LABEL_W + column as u32 * CELL_W) as f64, (LABEL_W + row as u32 * CELL_H) as f64),
                Vec2::<Pixels>::new(f64::from(CELL_W), f64::from(CELL_H)),
            );
            sheet.draw_buffer(&cell, dest).into_diagnostic()?;
        }
    }
    sheet.dump_png(path).into_diagnostic()?;
    Ok(())
}

/// Renders the same sheet on cairo: one surface, per-cell
/// `translate`/`save`/`restore` so each scene sees a local origin.
fn render_cairo(path: &str) -> Result<()> {
    let columns = scenes::<CairoTarget>().len() as u32;
    let sheet_size = Size::new(CELL_W * columns + LABEL_W, CELL_H * STATES.len() as u32 + LABEL_W);
    let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, sheet_size.x as i32, sheet_size.y as i32).into_diagnostic()?;
    let context = cairo::Context::new(&surface).into_diagnostic()?;
    CairoTarget::new(&context, sheet_size).fill_background(BACKGROUND).into_diagnostic()?;

    for (column, (name, scene)) in scenes::<CairoTarget>().iter().enumerate() {
        for (row, state) in STATES.iter().enumerate() {
            context.save().into_diagnostic()?;
            context.translate(LABEL_W as f64 + column as f64 * f64::from(CELL_W), LABEL_W as f64 + row as f64 * f64::from(CELL_H));
            let mut target = CairoTarget::new(&context, Size::new(CELL_W, CELL_H));
            scene(&mut target, *state).map_err(|error| miette!("scene {name}/{state:?} failed: {error}"))?;
            context.restore().into_diagnostic()?;
        }
    }
    surface.write_to_png(&mut File::create(path).into_diagnostic()?).into_diagnostic()?;
    Ok(())
}

fn main() -> Result<()> {
    gtk4::init().into_diagnostic()?;
    init().into_diagnostic()?;
    render_raster("widget_gallery_raster.png")?;
    render_cairo("widget_gallery_cairo.png")?;
    println!("wrote widget_gallery_raster.png and widget_gallery_cairo.png");
    Ok(())
}
