//! The shared `Rc` handles the toolbar, pointer controllers and the
//! draw closure exchange — a bundle so each wiring site takes `&Ui`
//! instead of a list of cells.

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_timing::FrameLimiter;

use crate::model::Demo;
use crate::model::DemoColor;
use crate::model::FrameRate;
use crate::ui::raster::RasterFrame;

/// The shared UI state — the dashboard plus the render-time resources
/// (backend switch, zoom, rate cap, frame cache, clock).
pub struct Ui {
    /// The dashboard state the scene renders and input mutates.
    pub demo: Rc<RefCell<Demo>>,
    /// `true` renders through cairo, `false` through the raster path.
    pub backend_cairo: Rc<RefCell<bool>>,
    /// The scene scale the toolbar slider writes and draw/input read.
    pub zoom: Rc<Cell<ScaleFactor>>,
    /// The raster render-rate cap the fps slider feeds.
    pub limiter: Rc<FrameLimiter>,
    /// The last rasterized frame, kept for re-blit between budgets.
    pub raster_frame: Rc<RefCell<Option<RasterFrame>>>,
    /// The demo clock — animation progress and screenshot timestamps.
    pub start: Instant,
}

impl Ui {
    /// Fresh handles with the dashboard's default demo state.
    pub fn new() -> Self {
        Self {
            demo: Rc::new(RefCell::new(Demo {
                slider: Fraction::new(0.62),
                dial: Fraction::new(0.45),
                fader: Fraction::new(0.65),
                drawbar: Fraction::new(0.375),
                wheel: Fraction::HALF,
                toggle: Fraction::ZERO,
                toggle_on: false,
                checked: Fraction::ZERO,
                check_on: true,
                accent: DemoColor::Blue,
                pages: 2,
                status_on: true,
                hover: None,
                pressed: None,
            })),
            backend_cairo: Rc::new(RefCell::new(true)),
            zoom: Rc::new(Cell::new(ScaleFactor::ONE)),
            limiter: Rc::new(FrameLimiter::new(FrameRate::DEFAULT)),
            raster_frame: Rc::new(RefCell::new(None)),
            start: Instant::now(),
        }
    }
}
