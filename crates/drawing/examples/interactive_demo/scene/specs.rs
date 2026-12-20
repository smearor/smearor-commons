//! The `Specs` set — every widget spec for one frame, built purely
//! from the inputs so damage diffing can rebuild them.

use nerd_fonts_rs::NerdFonts;
use nerd_fonts_rs::fonts::label_font;
use nerd_fonts_rs::fonts::nerd_font;
use smearor_commons_drawing::Badge;
use smearor_commons_drawing::Button;
use smearor_commons_drawing::ButtonShape;
use smearor_commons_drawing::Callout;
use smearor_commons_drawing::Checkbox;
use smearor_commons_drawing::Dial;
use smearor_commons_drawing::FillSectors;
use smearor_commons_drawing::IconButton;
use smearor_commons_drawing::IconInput;
use smearor_commons_drawing::Meter;
use smearor_commons_drawing::PageDots;
use smearor_commons_drawing::Panel;
use smearor_commons_drawing::ScrollBar;
use smearor_commons_drawing::SegmentGauge;
use smearor_commons_drawing::SegmentedControl;
use smearor_commons_drawing::Slider;
use smearor_commons_drawing::Sparkline;
use smearor_commons_drawing::Spinner;
use smearor_commons_drawing::StatusDot;
use smearor_commons_drawing::Stepper;
use smearor_commons_drawing::StrokeBezier;
use smearor_commons_drawing::StrokeSectors;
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
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Vec2;

use std::time::Duration;

use crate::model::ACCENT_LABELS;
use crate::model::CANVAS;
use crate::model::Demo;
use crate::model::DemoColor;
use crate::model::Hit;
use crate::model::PAGES;
use crate::model::color;

/// The spec set for one frame — geometry is the single source of
/// truth for rendering *and* hit-testing.
pub struct Specs<'a> {
    pub panel: Panel,
    pub title: &'a str,
    pub button: Button<'a>,
    pub icon_button: IconButton<'a>,
    pub toggle: Toggle,
    pub checkbox: Checkbox,
    pub segmented: SegmentedControl<'a>,
    pub stepper: Stepper<'a>,
    pub slider: Slider,
    pub dial: Dial,
    pub fader: Slider,
    pub drawbar: Slider,
    pub wheel: Wheel,
    pub scrollbar: ScrollBar,
    pub meter: Meter,
    pub segment_gauge: SegmentGauge,
    pub spinner: Spinner,
    pub status_dot: StatusDot,
    pub page_dots: PageDots,
    pub badge: Badge<'a>,
    pub callout: Callout<'a>,
    pub sparkline: Sparkline<'a>,
    pub gauge: Gauge,
    pub sectors: FillSectors,
    pub sector_outlines: StrokeSectors,
    pub swoosh: StrokeBezier,
    pub progress: ProgressBar,
}

/// `IconInput::Named` resolver — maps a nerd-font icon name to its
/// codepoint so `draw_codepoint` can rasterize the glyph.
fn resolve_codepoint(name: &str) -> Option<char> {
    NerdFonts::codepoint(name).map(|c| c.as_char())
}

/// Builds every spec for this frame — `state`/`accent`/shared values
/// flow in exactly once, so `scene` is pure trait calls.
pub fn specs<'a>(demo: &Demo, secs: Duration, badge_label: &'a str, samples: &'a [f64], z: ScaleFactor) -> Specs<'a> {
    let accent = demo.accent();
    let w = f64::from(CANVAS.x);
    // Logical → device: raster renders at `CANVAS * z`, all coords are scaled.
    let px = |v: f64| Pixels::new((v * z.as_f64()) as f32);
    let pt = |x: f64, y: f64| Vec2::<Pixels>::new(x * z.as_f64(), y * z.as_f64());
    let r = |x: f64, y: f64, w: f64, h: f64| Rect::new(pt(x, y), pt(w, h));
    let c = |x: f64, y: f64, radius: f64| Circle::new(pt(x, y), radius * z.as_f64());
    let ann = |x: f64, y: f64, inner: f64, outer: f64| Annulus::new(pt(x, y), inner * z.as_f64(), outer * z.as_f64());
    let state_of = |hit: Hit| {
        if demo.pressed == Some(hit) {
            ControlState::Pressed
        } else if demo.hover == Some(hit) {
            ControlState::Hovered
        } else {
            ControlState::Normal
        }
    };
    let stepper_state = match (demo.pressed, demo.hover) {
        (Some(p @ (Hit::Minus | Hit::Plus)), h) if h == Some(p) => ControlState::Pressed,
        (_, h @ Some(Hit::Minus | Hit::Plus)) if h.is_some() => ControlState::Hovered,
        _ => ControlState::Normal,
    };

    let mut specs = Specs {
        panel: Panel::new(r(12.0, 12.0, w - 24.0, 536.0), color(DemoColor::Panel))
            .with_border(color(DemoColor::PanelBorder), px(1.0))
            .with_corner_radius(px(10.0))
            .with_title_height(px(30.0)),
        title: "smearor commons drawing — widget playground",
        button: Button::new(r(40.0, 68.0, 100.0, 34.0), "Apply", state_of(Hit::Apply), accent).with_corner_radius(px(8.0)),
        icon_button: IconButton::new(r(152.0, 68.0, 34.0, 34.0), ButtonShape::Circle, IconInput::Named("nf-fa-play"), state_of(Hit::Play), accent)
            .with_resolver(&resolve_codepoint),
        toggle: Toggle::new(r(198.0, 71.0, 60.0, 28.0), demo.toggle, state_of(Hit::Toggle), accent, color(DemoColor::Track)),
        checkbox: Checkbox::new(r(272.0, 70.0, 30.0, 30.0), demo.checked, state_of(Hit::Check), accent),
        segmented: SegmentedControl::new(
            r(318.0, 68.0, 190.0, 34.0),
            Orientation::Horizontal,
            &ACCENT_LABELS,
            demo.accent_index(),
            ControlState::Normal,
            accent,
        ),
        stepper: Stepper::new(r(524.0, 68.0, 172.0, 34.0), demo.pages, stepper_state, accent),
        slider: Slider::new(
            r(40.0, 168.0, 280.0, 20.0),
            Orientation::Horizontal,
            demo.slider,
            state_of(Hit::Slider),
            accent,
            color(DemoColor::Track),
        ),
        dial: Dial::new(
            c(395.0, 178.0, 26.0),
            Arc::new(RotationRad::new(-2.4), RotationRad::new(4.8)),
            demo.dial,
            state_of(Hit::Dial),
            accent,
            color(DemoColor::Track),
            px(4.0),
        ),
        fader: Slider::new(
            r(700.0, 226.0, 48.0, 84.0),
            Orientation::Vertical,
            demo.fader,
            state_of(Hit::Fader),
            accent,
            color(DemoColor::Track),
        )
        .with_thumb(ThumbShape::Grip)
        .with_inverted(true),
        drawbar: Slider::new(
            r(760.0, 226.0, 36.0, 84.0),
            Orientation::Vertical,
            demo.drawbar,
            state_of(Hit::Drawbar),
            accent,
            color(DemoColor::Track),
        )
        .with_thumb(ThumbShape::Grip)
        .with_notches(9),
        wheel: Wheel::new(r(812.0, 226.0, 36.0, 84.0), demo.wheel, state_of(Hit::Wheel), accent, color(DemoColor::Track)).with_detent(true),
        scrollbar: ScrollBar::new(
            r(460.0, 175.0, 220.0, 12.0),
            Orientation::Horizontal,
            demo.slider,
            Fraction::new(0.25),
            ControlState::Normal,
            accent,
            color(DemoColor::Track),
        ),
        meter: Meter::new(r(40.0, 256.0, 180.0, 18.0), Orientation::Horizontal, 16, px(2.0), demo.fader, accent, color(DemoColor::Track)),
        segment_gauge: SegmentGauge::new(
            ann(300.0, 264.0, 15.0, 27.0),
            Arc::FULL,
            1 + (demo.drawbar.as_f64() * 8.0).round() as usize,
            RotationRad::new(0.06),
            demo.dial,
            accent,
            color(DemoColor::Track),
        ),
        spinner: Spinner::new(
            c(375.0, 264.0, 14.0),
            RotationRad::new(secs.as_secs_f64() * (0.4 + 4.0 * demo.wheel.as_f64())),
            Fraction::new(0.28),
            accent,
            px(3.5),
        )
        .with_track(color(DemoColor::Track)),
        status_dot: StatusDot::new(c(445.0, 264.0, 8.0), if demo.status_on { accent } else { color(DemoColor::Track) }),
        page_dots: PageDots::new(r(480.0, 256.0, 90.0, 16.0), PAGES, demo.page(), accent, color(DemoColor::Track)),
        badge: Badge::new(c(615.0, 264.0, 13.0), badge_label, accent, color(DemoColor::OnAccent)),
        callout: Callout::new(r(700.0, 166.0, 140.0, 36.0), pt(770.0, 156.0), "try the widgets", ControlState::Normal, accent).with_corner_radius(px(8.0)),
        sparkline: Sparkline::new(r(410.0, 352.0, 190.0, 52.0), samples, accent, px(1.8)).with_fill(accent.fade(0.18)),
        gauge: Gauge::new(
            Vec2::<Pixels, f32>::new((90.0 * z.as_f64()) as f32, (390.0 * z.as_f64()) as f32),
            Pixels::new((36.0 * z.as_f64()) as f32),
            Pixels::new((7.0 * z.as_f64()) as f32),
            demo.slider,
            accent,
            color(DemoColor::Track),
        ),
        sectors: FillSectors::new(
            ann(225.0, 390.0, 20.0, 38.0),
            Arc::FULL,
            8,
            RotationRad::new(0.05),
            &[accent, accent.fade(0.55), color(DemoColor::Pink), color(DemoColor::Teal)],
            1.0,
        ),
        sector_outlines: StrokeSectors::new(
            ann(325.0, 390.0, 20.0, 38.0),
            Arc::FULL,
            8,
            RotationRad::new(0.05),
            &[accent, color(DemoColor::Pink), color(DemoColor::Teal)],
            px(1.5),
            1.0,
        ),
        swoosh: StrokeBezier::new(vec![pt(650.0, 445.0), pt(690.0, 335.0), pt(760.0, 445.0), pt(830.0, 340.0)], accent.fade(0.8), px(2.5), 1.0),
        progress: ProgressBar::new(demo.slider, accent, px(4.0)),
    };
    specs.button.font = label_font();
    specs.icon_button.font = nerd_font();
    specs.segmented.font = label_font();
    specs.stepper.font = label_font();
    specs.badge.font = label_font();
    specs.callout.font = label_font();
    specs
}

/// The animated sparkline samples — a pure function of the demo clock
/// so the damage diff rebuilds the previous frame's spec identically.
pub(super) fn sparkline_samples(t_secs: f64) -> Vec<f64> {
    (0..64)
        .map(|i| (t_secs * 1.4 + i as f64 * 0.35).sin() * 0.6 + (t_secs * 0.7 + i as f64 * 0.13).cos() * 0.4 + 1.0)
        .collect()
}
