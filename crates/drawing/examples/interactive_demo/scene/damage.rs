//! Dirty-region detection — diffs the previous frame's rebuilt specs
//! against the current ones and unions the changed draw regions.

use smearor_commons_drawing::Badge;
use smearor_commons_drawing::Button;
use smearor_commons_drawing::Callout;
use smearor_commons_drawing::Gauge;
use smearor_commons_drawing::IconButton;
use smearor_commons_drawing::Panel;
use smearor_commons_drawing::SegmentedControl;
use smearor_commons_drawing::Stepper;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

use std::time::Duration;

use crate::scene::input::SceneInput;
use crate::scene::specs::Specs;
use crate::scene::specs::sparkline_samples;
use crate::scene::specs::specs;

/// Borrowed resource pointers compare by identity — the demo hands out
/// the same `'static` font handles every frame.
fn same_ref<T>(a: Option<&T>, b: Option<&T>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// Field-wise `Button` equality — the spec cannot derive `PartialEq`
/// for its borrowed font, which compares by identity instead.
fn button_eq(a: &Button<'_>, b: &Button<'_>) -> bool {
    a.bounds == b.bounds
        && a.label == b.label
        && a.icon == b.icon
        && a.state == b.state
        && a.accent == b.accent
        && a.corner_radius == b.corner_radius
        && same_ref(a.font, b.font)
}

/// Field-wise `IconButton` equality — `resolve` is ignored: the demo
/// passes the same resolver closure each frame.
fn icon_button_eq(a: &IconButton<'_>, b: &IconButton<'_>) -> bool {
    a.bounds == b.bounds
        && a.shape == b.shape
        && a.icon == b.icon
        && a.state == b.state
        && a.accent == b.accent
        && a.corner_radius == b.corner_radius
        && same_ref(a.font, b.font)
}

/// Field-wise `SegmentedControl` equality — see [`button_eq`].
fn segmented_eq(a: &SegmentedControl<'_>, b: &SegmentedControl<'_>) -> bool {
    a.bounds == b.bounds
        && a.orientation == b.orientation
        && a.labels == b.labels
        && a.selected == b.selected
        && a.state == b.state
        && a.accent == b.accent
        && a.gap == b.gap
        && same_ref(a.font, b.font)
}

/// Field-wise `Stepper` equality — see [`button_eq`].
fn stepper_eq(a: &Stepper<'_>, b: &Stepper<'_>) -> bool {
    a.bounds == b.bounds && a.value == b.value && a.state == b.state && a.accent == b.accent && same_ref(a.font, b.font)
}

/// Field-wise `Callout` equality — see [`button_eq`].
fn callout_eq(a: &Callout<'_>, b: &Callout<'_>) -> bool {
    a.bounds == b.bounds
        && a.tip == b.tip
        && a.label == b.label
        && a.state == b.state
        && a.accent == b.accent
        && a.corner_radius == b.corner_radius
        && same_ref(a.font, b.font)
}

/// Field-wise `Badge` equality — see [`button_eq`].
fn badge_eq(a: &Badge<'_>, b: &Badge<'_>) -> bool {
    a.circle == b.circle && a.label == b.label && a.color == b.color && a.ink == b.ink && same_ref(a.font, b.font)
}

/// `a ∪ b` — the smallest rect covering both.
fn rect_union(a: Rect<Pixels>, b: Rect<Pixels>) -> Rect<Pixels> {
    let min = Vec2::<Pixels>::new(a.min.x.min(b.min.x), a.min.y.min(b.min.y));
    let max = Vec2::<Pixels>::new(a.max().x.max(b.max().x), a.max().y.max(b.max().y));
    Rect::new(min, Vec2::<Pixels>::new(max.x - min.x, max.y - min.y))
}

/// Region grown by `half` — stroke extents plus a pixel of
/// antialiasing bleed.
fn bleed(rect: Rect<Pixels>, half: f64) -> Rect<Pixels> {
    rect.outset(Pixels::new(half + 1.0))
}

/// The `Callout`'s draw region — box plus tip.
fn callout_region(c: &Callout<'_>) -> Rect<Pixels> {
    bleed(
        rect_union(c.bounds, Rect::new(Vec2::<Pixels>::new(c.tip.x - 2.0, c.tip.y - 2.0), Vec2::<Pixels>::new(4.0, 4.0))),
        1.0,
    )
}

/// The `Gauge`'s square extent — it carries center/radius instead of
/// a bounding circle.
fn gauge_box(g: &Gauge) -> Rect<Pixels> {
    let r = g.radius.as_f64();
    Rect::new(
        Vec2::<Pixels>::new(f64::from(g.center.x) - r, f64::from(g.center.y) - r),
        Vec2::<Pixels>::new(2.0 * r, 2.0 * r),
    )
}

/// Bounding box over a point list, bled by `half` stroke width — a
/// bezier stays inside its control points' convex hull.
fn points_box(points: &[Vec2<Pixels>], half: f64) -> Rect<Pixels> {
    let mut min = Vec2::<Pixels>::new(f64::INFINITY, f64::INFINITY);
    let mut max = Vec2::<Pixels>::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in points {
        min = Vec2::<Pixels>::new(min.x.min(p.x), min.y.min(p.y));
        max = Vec2::<Pixels>::new(max.x.max(p.x), max.y.max(p.y));
    }
    bleed(Rect::new(min, Vec2::<Pixels>::new(max.x - min.x, max.y - min.y)), half)
}

/// The progress bar's bottom strip — `ProgressBar` carries no bounds.
fn progress_strip(height: f64, device: Size<u32>) -> Rect<Pixels> {
    Rect::new(
        Vec2::<Pixels>::y_axis(f64::from(device.y) - height - 4.0),
        Vec2::<Pixels>::new(f64::from(device.x), height + 8.0),
    )
}

/// The title band — `Specs::title` is a bare `&str` without bounds.
fn title_strip(panel: &Panel, device: Size<u32>) -> Rect<Pixels> {
    Rect::new(Vec2::<Pixels>::ZERO, Vec2::<Pixels>::new(f64::from(device.x), panel.title_height.as_f64() * 1.5))
}

/// Union of every region whose spec differs between the frame `prev`'s
/// inputs produced and `next` — `None` when nothing changed, so the
/// caller can skip both render and upload.
pub(super) fn damage(prev: &SceneInput, next_secs: Duration, next: &Specs<'_>, device: Size<u32>) -> Option<Rect<Pixels>> {
    let prev_samples = sparkline_samples(prev.secs.as_secs_f64());
    let prev_label = prev.demo.pages.to_string();
    let prev_s = specs(&prev.demo, prev.secs, &prev_label, &prev_samples, prev.z);
    // The status-dot halo alpha pulses with the clock outside the spec.
    let animated = prev.secs != next_secs;
    let mut dirty: Option<Rect<Pixels>> = None;
    let mut mark = |region: Rect<Pixels>| dirty = Some(dirty.take().map_or(region, |d| rect_union(d, region)));

    if prev_s.panel != next.panel {
        mark(prev_s.panel.bounds);
        mark(next.panel.bounds);
    }
    if prev_s.title != next.title {
        mark(title_strip(&prev_s.panel, device));
        mark(title_strip(&next.panel, device));
    }
    if !button_eq(&prev_s.button, &next.button) {
        mark(prev_s.button.bounds);
        mark(next.button.bounds);
    }
    if !icon_button_eq(&prev_s.icon_button, &next.icon_button) {
        mark(prev_s.icon_button.bounds);
        mark(next.icon_button.bounds);
    }
    if prev_s.toggle != next.toggle {
        mark(prev_s.toggle.bounds);
        mark(next.toggle.bounds);
    }
    if prev_s.checkbox != next.checkbox {
        mark(prev_s.checkbox.bounds);
        mark(next.checkbox.bounds);
    }
    if !segmented_eq(&prev_s.segmented, &next.segmented) {
        mark(prev_s.segmented.bounds);
        mark(next.segmented.bounds);
    }
    if !stepper_eq(&prev_s.stepper, &next.stepper) {
        mark(prev_s.stepper.bounds);
        mark(next.stepper.bounds);
    }
    if prev_s.slider != next.slider {
        mark(prev_s.slider.bounds);
        mark(next.slider.bounds);
    }
    if prev_s.fader != next.fader {
        mark(prev_s.fader.bounds);
        mark(next.fader.bounds);
    }
    if prev_s.drawbar != next.drawbar {
        mark(prev_s.drawbar.bounds);
        mark(next.drawbar.bounds);
    }
    if prev_s.wheel != next.wheel {
        mark(prev_s.wheel.bounds);
        mark(next.wheel.bounds);
    }
    if prev_s.dial != next.dial {
        mark(bleed(prev_s.dial.circle.bounding_box(), prev_s.dial.line_width.as_f64()));
        mark(bleed(next.dial.circle.bounding_box(), next.dial.line_width.as_f64()));
    }
    if prev_s.scrollbar != next.scrollbar {
        mark(prev_s.scrollbar.bounds);
        mark(next.scrollbar.bounds);
    }
    if !callout_eq(&prev_s.callout, &next.callout) {
        mark(callout_region(&prev_s.callout));
        mark(callout_region(&next.callout));
    }
    if prev_s.meter != next.meter {
        mark(prev_s.meter.bounds);
        mark(next.meter.bounds);
    }
    if prev_s.segment_gauge != next.segment_gauge {
        mark(bleed(prev_s.segment_gauge.annulus.outer_circle().bounding_box(), 1.0));
        mark(bleed(next.segment_gauge.annulus.outer_circle().bounding_box(), 1.0));
    }
    if prev_s.spinner != next.spinner {
        mark(bleed(prev_s.spinner.circle.bounding_box(), prev_s.spinner.line_width.as_f64()));
        mark(bleed(next.spinner.circle.bounding_box(), next.spinner.line_width.as_f64()));
    }
    if animated || prev_s.status_dot != next.status_dot {
        mark(bleed(prev_s.status_dot.halo_circle().bounding_box(), 1.0));
        mark(bleed(next.status_dot.halo_circle().bounding_box(), 1.0));
    }
    if prev_s.page_dots != next.page_dots {
        mark(prev_s.page_dots.bounds);
        mark(next.page_dots.bounds);
    }
    if !badge_eq(&prev_s.badge, &next.badge) {
        mark(bleed(prev_s.badge.circle.bounding_box(), 2.0));
        mark(bleed(next.badge.circle.bounding_box(), 2.0));
    }
    if prev_s.sparkline != next.sparkline {
        mark(bleed(prev_s.sparkline.bounds, prev_s.sparkline.line_width.as_f64()));
        mark(bleed(next.sparkline.bounds, next.sparkline.line_width.as_f64()));
    }
    if prev_s.gauge != next.gauge {
        mark(bleed(gauge_box(&prev_s.gauge), prev_s.gauge.line_width.as_f64()));
        mark(bleed(gauge_box(&next.gauge), next.gauge.line_width.as_f64()));
    }
    if prev_s.sectors != next.sectors {
        mark(bleed(prev_s.sectors.annulus.outer_circle().bounding_box(), 1.0));
        mark(bleed(next.sectors.annulus.outer_circle().bounding_box(), 1.0));
    }
    if prev_s.sector_outlines != next.sector_outlines {
        mark(bleed(
            prev_s.sector_outlines.annulus.outer_circle().bounding_box(),
            prev_s.sector_outlines.line_width.as_f64(),
        ));
        mark(bleed(next.sector_outlines.annulus.outer_circle().bounding_box(), next.sector_outlines.line_width.as_f64()));
    }
    if prev_s.swoosh != next.swoosh {
        mark(points_box(&prev_s.swoosh.points, prev_s.swoosh.line_width.as_f64()));
        mark(points_box(&next.swoosh.points, next.swoosh.line_width.as_f64()));
    }
    if prev_s.progress != next.progress {
        mark(progress_strip(prev_s.progress.height.as_f64(), device));
        mark(progress_strip(next.progress.height.as_f64(), device));
    }
    dirty
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CANVAS;
    use crate::model::Demo;
    use crate::sample_demo;
    use smearor_commons_geometry::Fraction;
    use smearor_commons_geometry::ScaleFactor;

    /// Every spec a widget value can change must have a diff check —
    /// otherwise the raster path leaves stale pixels. Each drag-widget
    /// field is mutated in turn; its bounds must land inside the
    /// damage union (couplings like the meter only enlarge it).
    #[test]
    fn changing_each_drag_widget_marks_its_region() {
        let z = ScaleFactor::ONE;
        let secs = Duration::from_secs_f64(1.0);
        let prev = SceneInput { demo: sample_demo(), secs, z };

        for (mutate, region) in [
            (|d: &mut Demo| d.fader = Fraction::new(0.2), |s: &Specs<'_>| s.fader.bounds),
            (|d: &mut Demo| d.drawbar = Fraction::new(0.1), |s: &Specs<'_>| s.drawbar.bounds),
            (|d: &mut Demo| d.wheel = Fraction::new(0.9), |s: &Specs<'_>| s.wheel.bounds),
        ] as [(fn(&mut Demo), fn(&Specs<'_>) -> Rect<Pixels>); 3]
        {
            let mut next_demo = sample_demo();
            mutate(&mut next_demo);
            let label = next_demo.pages.to_string();
            let samples = sparkline_samples(secs.as_secs_f64());
            let next = specs(&next_demo, secs, &label, &samples, z);
            let dirty = damage(&prev, secs, &next, CANVAS).expect("a value change must damage a region");
            let target = region(&next);
            assert!(
                dirty.min.x <= target.min.x && dirty.min.y <= target.min.y && dirty.max().x >= target.max().x && dirty.max().y >= target.max().y,
                "{target:?} not covered by damage {dirty:?}"
            );
        }
    }
}
