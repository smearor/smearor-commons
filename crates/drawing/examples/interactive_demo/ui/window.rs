//! The Adwaita application window — a `ToolbarView` hosting the header
//! bar over the hint/status rows and the drawing area, plus the eased
//! animation tick and the per-backend `draw_func`.

use gtk4::Align;
use gtk4::Box;
use gtk4::DrawingArea;
use gtk4::Label;
use gtk4::Orientation as GtkOrientation;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::ColorScheme;
use libadwaita::StyleManager;
use libadwaita::ToolbarView;
use libadwaita::prelude::*;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::ScaleFactor;

use crate::input::view_fit;
use crate::model::CANVAS;
use crate::model::Hit;
use crate::scene::scene;
use crate::ui::pointer::connect_pointer;
use crate::ui::raster::RasterDraw;
use crate::ui::state::Ui;
use crate::ui::toolbar::build_toolbar;

/// Builds the Adwaita window: header bar controls over the drawing
/// area, eased-state tick, and a `draw_func` that renders vector-direct
/// on cairo or through the frame-limited raster path.
pub fn build_ui(app: &Application) {
    StyleManager::default().set_color_scheme(ColorScheme::ForceDark);

    let ui = Ui::new();
    let window = ApplicationWindow::builder()
        .application(app)
        .title("smearor-commons-drawing — interactive playground")
        .default_width(940)
        .default_height(700)
        .build();
    window.connect_close_request({
        let app = app.clone();
        move |_| {
            app.quit();
            glib::Propagation::Proceed
        }
    });

    let area = DrawingArea::new();
    area.set_vexpand(true);
    area.set_hexpand(true);

    let status = Label::builder().label("").css_classes(["dim-label"]).halign(Align::Center).build();
    let root = Box::builder()
        .orientation(GtkOrientation::Vertical)
        .spacing(6)
        .margin_top(6)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .build();
    root.append(
        &Label::builder()
            .label("click the toggle, checkbox, stepper and segments — drag slider, dial, fader, drawbar and wheel")
            .css_classes(["dim-label"])
            .halign(Align::Center)
            .build(),
    );
    root.append(&status);
    root.append(&area);

    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&build_toolbar(&ui, &area, &status));
    toolbar_view.set_content(Some(&root));
    window.set_content(Some(&toolbar_view));

    connect_pointer(&area, &ui);

    // Eased widget positions approach their targets every tick.
    area.add_tick_callback({
        let demo = ui.demo.clone();
        move |area, _clock| {
            let mut d = demo.borrow_mut();
            d.toggle = Fraction::new(d.toggle.as_f64() + (f64::from(u8::from(d.toggle_on)) - d.toggle.as_f64()) * 0.18);
            d.checked = Fraction::new(d.checked.as_f64() + (f64::from(u8::from(d.check_on)) - d.checked.as_f64()) * 0.18);
            if d.pressed != Some(Hit::Wheel) {
                d.wheel = Fraction::new(d.wheel.as_f64() + (0.5 - d.wheel.as_f64()) * 0.22);
            }
            drop(d);
            area.queue_draw();
            glib::ControlFlow::Continue
        }
    });

    area.set_draw_func({
        let demo = ui.demo.clone();
        let backend_cairo = ui.backend_cairo.clone();
        let zoom = ui.zoom.clone();
        let limiter = ui.limiter.clone();
        let raster_frame = ui.raster_frame.clone();
        let start = ui.start;
        move |area, ctx, _width, _height| {
            let secs = start.elapsed();
            let demo = demo.borrow();
            let z = zoom.get();
            let fit = view_fit(area, z);

            if *backend_cairo.borrow() {
                if ctx.save().is_ok() {
                    ctx.translate(fit.offset.x, fit.offset.y);
                    ctx.scale(z.as_f64(), z.as_f64());
                    let mut target = CairoTarget::new(ctx, CANVAS);
                    let _ = scene(&mut target, &demo, secs, ScaleFactor::ONE, None);
                    let _ = ctx.restore();
                }
                return;
            }

            RasterDraw {
                cache: &mut raster_frame.borrow_mut(),
                limiter: &limiter,
                demo: &demo,
                secs,
                zoom: z,
                offset: fit.offset,
            }
            .draw(ctx);
        }
    });

    window.present();
}
