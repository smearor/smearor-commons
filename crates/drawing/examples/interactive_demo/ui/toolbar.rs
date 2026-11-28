//! The Adwaita header bar — backend toggles, scale/fps sliders and the
//! screenshot button, wired to the shared `Ui` handles.

use gtk4::Button;
use gtk4::DrawingArea;
use gtk4::Label;
use gtk4::Orientation as GtkOrientation;
use gtk4::Scale;
use gtk4::ToggleButton;
use gtk4::prelude::*;
use libadwaita::HeaderBar;
use libadwaita::WindowTitle;
use smearor_commons_geometry::ScaleFactor;

use crate::model::FrameRate;
use crate::screenshot::screenshot;
use crate::ui::state::Ui;

/// The static configuration of a header-bar slider — the GTK `Scale`
/// stays untyped; callers map values into domain types in `on_value`.
struct SliderSpec {
    /// The caption shown left of the slider.
    label: &'static str,
    /// Lower bound of the `Scale` range.
    from: f64,
    /// Upper bound of the `Scale` range.
    to: f64,
    /// Step increment between positions.
    step: f64,
    /// Initial position.
    initial: f64,
}

/// The scene-zoom slider — values map to `ScaleFactor`.
const SCALE_SLIDER: SliderSpec = SliderSpec {
    label: "scale",
    from: 0.5,
    to: 2.0,
    step: 0.05,
    initial: 1.0,
};

/// The raster frame-cap slider — values map to `FrameRate`.
const FPS_SLIDER: SliderSpec = SliderSpec {
    label: "fps",
    from: 5.0,
    to: 120.0,
    step: 5.0,
    initial: 60.0,
};

/// A labeled header-bar slider reporting each change through `on_value`.
fn header_slider(spec: &SliderSpec, on_value: impl Fn(f64) + 'static) -> gtk4::Box {
    let row = gtk4::Box::builder().orientation(GtkOrientation::Horizontal).spacing(6).build();
    row.append(&Label::builder().label(spec.label).css_classes(["dim-label"]).build());
    let slider = Scale::with_range(GtkOrientation::Horizontal, spec.from, spec.to, spec.step);
    slider.set_value(spec.initial);
    slider.set_size_request(110, -1);
    slider.connect_value_changed(move |s| on_value(s.value()));
    row.append(&slider);
    row
}

/// Builds the header bar holding the backend toggles, the scale and
/// fps sliders and the screenshot button — all wired to `ui`; the fps
/// slider feeds `ui.limiter`, screenshots report through `status`.
pub fn build_toolbar(ui: &Ui, area: &DrawingArea, status: &Label) -> HeaderBar {
    let header = HeaderBar::new();
    header.set_title_widget(Some(&WindowTitle::new("interactive playground", "smearor-commons-drawing")));

    let raster_btn = ToggleButton::builder().label("raster").build();
    let cairo_btn = ToggleButton::builder().label("cairo").active(true).build();
    cairo_btn.set_group(Some(&raster_btn));
    raster_btn.connect_toggled({
        let backend_cairo = ui.backend_cairo.clone();
        let area = area.clone();
        move |b| {
            *backend_cairo.borrow_mut() = !b.is_active();
            area.queue_draw();
        }
    });
    header.pack_start(&raster_btn);
    header.pack_start(&cairo_btn);

    header.pack_start(&header_slider(&SCALE_SLIDER, {
        let zoom = ui.zoom.clone();
        let area = area.clone();
        move |v| {
            zoom.set(ScaleFactor::new(v));
            area.queue_draw();
        }
    }));
    header.pack_start(&header_slider(&FPS_SLIDER, {
        let limiter = ui.limiter.clone();
        move |v| limiter.set_rate(FrameRate::new(v))
    }));

    let shot_btn = Button::builder().label("screenshot").build();
    shot_btn.connect_clicked({
        let demo = ui.demo.clone();
        let backend_cairo = ui.backend_cairo.clone();
        let zoom = ui.zoom.clone();
        let start = ui.start;
        let status = status.clone();
        move |_| {
            let cairo_backend = *backend_cairo.borrow();
            let name = if cairo_backend {
                "interactive_demo_cairo.png"
            } else {
                "interactive_demo_raster.png"
            };
            match screenshot(&demo.borrow(), start.elapsed(), cairo_backend, zoom.get()).and_then(|png| std::fs::write(name, png).ok()) {
                Some(()) => status.set_label(&format!("saved {name}")),
                None => status.set_label(&format!("could not write {name}")),
            }
        }
    });
    header.pack_end(&shot_btn);
    header
}
