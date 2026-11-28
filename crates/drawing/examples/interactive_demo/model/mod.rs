//! The dashboard model — shared constants plus the `Demo` state and
//! the `DemoColor` palette.

mod palette;
mod state;

pub use palette::ACCENT_LABELS;
pub use palette::ACCENT_SLOTS;
pub use palette::DemoColor;
pub use palette::color;
pub use smearor_commons_timing::FrameRate;
pub use state::Demo;
pub use state::Hit;

use smearor_commons_geometry::Size;

/// Logical canvas — the dashboard is laid out for this size and
/// centered inside the drawing area.
pub const CANVAS: Size<u32> = Size::new(880, 560);
/// Page count of the page-dots indicator.
pub const PAGES: usize = 5;
