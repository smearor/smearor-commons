//! The Adwaita window — header bar with backend toggles, zoom slider
//! and the interactive text/icon-name entries over a `DrawingArea`
//! that renders the contact sheet on either backend.

use gtk4::Align;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::DrawingArea;
use gtk4::Entry;
use gtk4::Label;
use gtk4::Orientation as GtkOrientation;
use gtk4::Scale;
use gtk4::ToggleButton;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::ColorScheme;
use libadwaita::HeaderBar;
use libadwaita::StyleManager;
use libadwaita::ToolbarView;
use libadwaita::WindowTitle;
use libadwaita::prelude::*;
use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::ViewSurface;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::FitTransform;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::WidgetSizeExt;
use std::cell::Cell;
use std::cell::RefCell;
use std::fs::File;
use std::rc::Rc;

use crate::sheet::Content;
use crate::sheet::render_sheet_cairo;
use crate::sheet::render_sheet_raster;
use crate::sheet::sheet_size;

/// The shared UI state — toolbar widgets write it, `draw_func` reads
/// it; `dirty` marks the raster sheet for re-render on the next draw.
struct Ui {
    /// Toolbar text rendered by the text cells.
    text: Rc<RefCell<String>>,
    /// Toolbar icon name resolved by the `draw_icon` cell.
    icon_name: Rc<RefCell<String>>,
    /// `true` renders through cairo, `false` through the raster path.
    backend_cairo: Rc<RefCell<bool>>,
    /// The sheet scale the zoom slider writes.
    zoom: Rc<Cell<ScaleFactor>>,
    /// The rasterized sheet, kept for re-blit between draws.
    raster: Rc<RefCell<Option<PixelBuffer<BgraPremultiplied>>>>,
    /// `true` re-renders the sheet on the next raster draw.
    dirty: Rc<Cell<bool>>,
}

impl Ui {
    /// Fresh handles with the default demo content.
    fn new() -> Self {
        Self {
            text: Rc::new(RefCell::new("smearor".to_string())),
            icon_name: Rc::new(RefCell::new("nf-fa-star".to_string())),
            backend_cairo: Rc::new(RefCell::new(true)),
            zoom: Rc::new(Cell::new(ScaleFactor::ONE)),
            raster: Rc::new(RefCell::new(None)),
            dirty: Rc::new(Cell::new(true)),
        }
    }
}

/// The zoom slider's static configuration.
const SCALE_SLIDER: (f64, f64, f64, f64) = (0.5, 2.0, 0.05, 1.0);

/// Builds the header bar: backend toggles, zoom slider, the text and
/// icon-name entries and the screenshot button.
fn build_toolbar(ui: &Rc<Ui>, area: &DrawingArea, status: &Label) -> HeaderBar {
    let header = HeaderBar::new();
    header.set_title_widget(Some(&WindowTitle::new("font & icon playground", "smearor-commons-drawing")));

    let raster_btn = ToggleButton::builder().label("raster").build();
    let cairo_btn = ToggleButton::builder().label("cairo").active(true).build();
    cairo_btn.set_group(Some(&raster_btn));
    raster_btn.connect_toggled({
        let ui = ui.clone();
        let area = area.clone();
        move |b| {
            *ui.backend_cairo.borrow_mut() = !b.is_active();
            ui.dirty.set(true);
            area.queue_draw();
        }
    });
    header.pack_start(&raster_btn);
    header.pack_start(&cairo_btn);

    let zoom_row = GtkBox::builder().orientation(GtkOrientation::Horizontal).spacing(6).build();
    zoom_row.append(&Label::builder().label("scale").css_classes(["dim-label"]).build());
    let (from, to, step, initial) = SCALE_SLIDER;
    let slider = Scale::with_range(GtkOrientation::Horizontal, from, to, step);
    slider.set_value(initial);
    slider.set_size_request(110, -1);
    slider.connect_value_changed({
        let ui = ui.clone();
        let area = area.clone();
        move |s| {
            ui.zoom.set(ScaleFactor::new(s.value()));
            ui.dirty.set(true);
            area.queue_draw();
        }
    });
    zoom_row.append(&slider);
    header.pack_start(&zoom_row);

    let text_entry = Entry::builder()
        .placeholder_text("text…")
        .text("smearor")
        .width_chars(10)
        .tooltip_text("typed into the text cells")
        .build();
    text_entry.connect_changed({
        let ui = ui.clone();
        let area = area.clone();
        move |e| {
            *ui.text.borrow_mut() = e.text().to_string();
            ui.dirty.set(true);
            area.queue_draw();
        }
    });
    header.pack_start(&text_entry);

    let icon_entry = Entry::builder()
        .placeholder_text("nf-…")
        .text("nf-fa-star")
        .width_chars(12)
        .tooltip_text("icon name — a bogus name shows the placeholder fallback")
        .build();
    icon_entry.connect_changed({
        let ui = ui.clone();
        let area = area.clone();
        move |e| {
            *ui.icon_name.borrow_mut() = e.text().to_string();
            ui.dirty.set(true);
            area.queue_draw();
        }
    });
    header.pack_start(&icon_entry);

    let shot_btn = Button::builder().label("screenshot").build();
    shot_btn.connect_clicked({
        let ui = ui.clone();
        let status = status.clone();
        move |_| {
            let text = ui.text.borrow();
            let icon_name = ui.icon_name.borrow();
            let content = Content {
                text: text.as_str(),
                icon_name: icon_name.as_str(),
                z: ui.zoom.get(),
            };
            let name = if *ui.backend_cairo.borrow() {
                "font_icon_cairo.png"
            } else {
                "font_icon_raster.png"
            };
            status.set_label(&match screenshot(&content, name) {
                Ok(()) => format!("saved {name}"),
                Err(e) => format!("could not write {name}: {e}"),
            });
        }
    });
    header.pack_end(&shot_btn);
    header
}

/// Renders the current sheet to a PNG file — raster via a tile
/// buffer, cairo via a temporary surface.
fn screenshot(content: &Content<'_>, name: &str) -> Result<(), std::boxed::Box<dyn std::error::Error>> {
    let z = content.z.as_f64();
    let logical = sheet_size();
    let size = Size::new((f64::from(logical.x) * z).ceil() as u32, (f64::from(logical.y) * z).ceil() as u32);
    if name.contains("cairo") {
        let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, size.x as i32, size.y as i32)?;
        let context = cairo::Context::new(&surface)?;
        context.scale(z, z);
        {
            let mut target = CairoTarget::new(&context, size);
            render_sheet_cairo(&mut target, content).map_err(|e| std::boxed::Box::<dyn std::error::Error>::from(format!("{e}")))?;
        }
        surface.write_to_png(&mut File::create(name)?)?;
    } else {
        let mut buffer = PixelBuffer::<BgraPremultiplied>::new(size);
        render_sheet_raster(&mut buffer, content).map_err(|e| std::boxed::Box::<dyn std::error::Error>::from(format!("{e}")))?;
        buffer.dump_png(name)?;
    }
    Ok(())
}

/// Builds the Adwaita window: header bar over a hint row and the
/// drawing area whose `draw_func` renders the sheet — vector-direct
/// through cairo, or rasterized tiles blitted via `ViewSurface`.
pub fn build_ui(app: &Application) {
    StyleManager::default().set_color_scheme(ColorScheme::ForceDark);

    let ui = Rc::new(Ui::new());
    let window = ApplicationWindow::builder()
        .application(app)
        .title("smearor-commons-drawing — font & icon playground")
        .default_width(1140)
        .default_height(360)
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
    let root = GtkBox::builder()
        .orientation(GtkOrientation::Vertical)
        .spacing(6)
        .margin_top(6)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .build();
    root.append(
        &Label::builder()
            .label("type into the entries — text and icon name update the cells live; a bogus icon name shows the placeholder")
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

    let logical = sheet_size();
    area.set_draw_func({
        let ui = ui.clone();
        move |area, ctx, _width, _height| {
            let z = ui.zoom.get();
            let device = Size::new((f64::from(logical.x) * z.as_f64()).ceil() as u32, (f64::from(logical.y) * z.as_f64()).ceil() as u32);
            let fit = FitTransform::centered(logical.map(f64::from), area.allocated_size().map(f64::from), z);
            let text = ui.text.borrow();
            let icon_name = ui.icon_name.borrow();
            let content = Content {
                text: text.as_str(),
                icon_name: icon_name.as_str(),
                z,
            };

            if *ui.backend_cairo.borrow() {
                if ctx.save().is_ok() {
                    ctx.translate(fit.offset.x, fit.offset.y);
                    ctx.scale(z.as_f64(), z.as_f64());
                    let mut target = CairoTarget::new(ctx, logical);
                    let _ = render_sheet_cairo(&mut target, &content);
                    let _ = ctx.restore();
                }
                return;
            }

            // Raster: re-render the cached sheet only when the content
            // or zoom changed, then blit zero-copy via `ViewSurface`.
            {
                let mut cache = ui.raster.borrow_mut();
                let stale = cache.as_ref().map(|b| b.size() != device).unwrap_or(true);
                if ui.dirty.get() || stale {
                    let mut buffer = PixelBuffer::<BgraPremultiplied>::new(device);
                    let _ = render_sheet_raster(&mut buffer, &content);
                    *cache = Some(buffer);
                    ui.dirty.set(false);
                }
            }
            if let Some(buffer) = ui.raster.borrow_mut().as_mut()
                && let Ok(view_surface) = ViewSurface::new(buffer.view_mut())
                && ctx.set_source_surface(view_surface.surface(), fit.offset.x, fit.offset.y).is_ok()
            {
                let _ = ctx.paint();
            }
        }
    });

    window.present();
}
