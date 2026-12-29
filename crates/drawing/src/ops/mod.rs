//! The drawing capability traits and the [`DrawOps`] umbrella trait.
//!
//! The rendering vocabulary is split into per-capability traits so that
//! backends can implement them incrementally and consumers can bound on
//! exactly the capabilities they need:
//!
//! - [`DrawBackend`]: the per-target error type shared by all capability traits
//! - [`DrawPrimitiveOps`]: surface fills and shape primitives
//! - [`DrawIconOps`]: icon and glyph rendering
//! - [`DrawTextOps`]: label and centered text rendering
//! - [`DrawIndicatorOps`]: read-only indicators (progress, gauge, ...)
//! - [`DrawDiagramOps`]: multi-node flow diagrams (sankey ribbons)
//! - [`DrawControlOps`]: state-driven widget controls
//! - `SnapshotOps` (feature `png`): read-side PNG capture — not part
//!   of [`DrawOps`]
//!
//! [`DrawOps`] bundles all of them as a supertrait with a blanket impl —
//! use it as a bound when a consumer needs the full vocabulary. Method
//! calls still require the declaring trait in scope; importing
//! [`crate::prelude`] brings in all capability traits at once.
//!
//! Every capability trait is also implemented for `&mut T` where `T`
//! implements it, so mutable references compose transparently — e.g.
//! `&mut PixelBuffer` can serve as a [`DrawTarget`].

mod backend;
mod blit;
mod clip;
mod diagram;
mod icon;
mod indicator;
mod primitive;
mod progress;
mod segments;
#[cfg(feature = "png")]
mod snapshot;
mod target;
mod text;
pub(crate) mod widget;

pub use backend::DrawBackend;
pub use blit::BlitOps;
pub use clip::ClipOps;
pub use diagram::DrawDiagramOps;
pub use diagram::Sankey;
pub use diagram::SankeyColumn;
pub use diagram::SankeyEdge;
pub use diagram::SankeyFlow;
pub use diagram::SankeyNode;
pub use diagram::SankeyNodeIndex;
pub use diagram::SankeyRibbon;
pub use icon::Codepoint;
pub use icon::DrawIconOps;
pub use icon::Glyph;
pub use icon::GlyphCanvas;
pub use icon::GlyphIcon;
pub use icon::GlyphLayer;
pub use icon::Icon;
pub use icon::IconGrid;
pub use icon::SwatchColor;
pub use icon::SwatchStyle;
pub use indicator::Badge;
pub use indicator::DrawIndicatorOps;
pub use indicator::Gauge;
pub use indicator::Meter;
pub use indicator::PROGRESS_BAR_BOTTOM_MARGIN;
pub use indicator::PageDots;
pub use indicator::ProgressBar;
pub use indicator::STATUS_TILE_ICON_ANCHOR;
pub use indicator::STATUS_TILE_ICON_MAX;
pub use indicator::STATUS_TILE_INFO_ANCHOR;
pub use indicator::STATUS_TILE_MAIN_ANCHOR;
pub use indicator::SegmentGauge;
pub use indicator::Sparkline;
pub use indicator::Spinner;
pub use indicator::StatusDot;
pub use indicator::StatusTile;
pub use indicator::TILE_GRID_ICON_FILL;
pub use indicator::TILE_GRID_STACK_ICON_ANCHOR;
pub use indicator::TILE_GRID_STACK_ICON_FILL;
pub use indicator::TILE_GRID_STACK_TEXT_ANCHOR;
pub use indicator::TILE_GRID_STACK_TEXT_SCALE;
pub use indicator::TILE_GRID_TEXT_ANCHOR;
pub use indicator::TILE_GRID_TEXT_SCALE;
pub use indicator::TILE_MAX_LINES;
pub use indicator::TileCell;
pub use indicator::TileGrid;
pub use indicator::TileIcon;
pub use indicator::TileLayout;
pub use indicator::TileLines;
pub use indicator::TileText;
pub use primitive::BEZIER_SUBDIVISIONS;
pub use primitive::Cap;
pub use primitive::DrawPrimitiveOps;
pub use primitive::FillBezier;
pub use primitive::FillCircle;
pub use primitive::FillPolygon;
pub use primitive::FillRect;
pub use primitive::FillSector;
pub use primitive::FillSectors;
pub use primitive::StrokeArc;
pub use primitive::StrokeBezier;
pub use primitive::StrokeCircle;
pub use primitive::StrokePolygon;
pub use primitive::StrokePolyline;
pub use primitive::StrokeRect;
pub use primitive::StrokeSector;
pub use primitive::StrokeSectors;
#[allow(deprecated)]
#[deprecated(since = "0.2.0", note = "use `DrawIndicatorOps` instead")]
pub use progress::DrawProgressOps;
#[cfg(feature = "png")]
pub use snapshot::SnapshotOps;
pub use target::DrawTarget;
pub use text::DrawTextOps;
pub use text::FontScale;
pub use text::ScaleScalar;
pub use widget::Button;
pub use widget::ButtonShape;
pub use widget::Callout;
pub use widget::Checkbox;
pub use widget::Compass;
pub use widget::ControlColors;
pub use widget::ControlState;
pub use widget::Dial;
pub use widget::DrawControlOps;
pub use widget::IconButton;
pub use widget::IconInput;
pub use widget::IconResolver;
pub use widget::Orientation;
pub use widget::Panel;
pub use widget::ScrollBar;
pub use widget::SectorButton;
pub use widget::SegmentedControl;
pub use widget::Slider;
pub use widget::StemSide;
pub use widget::Stepper;
pub use widget::ThumbShape;
pub use widget::Toggle;
pub use widget::Wheel;

/// Umbrella trait bundling all drawing capability traits.
///
/// Blanket-implemented for every type that implements all capability
/// traits; useful as a bound (`T: DrawOps`) when a consumer needs the
/// full vocabulary. It declares no methods itself — import the
/// individual capability traits (or [`crate::prelude`]) to call them.
///
/// `SnapshotOps`/`ClipOps`/`BlitOps` are deliberately not members —
/// they are optional read/utility capabilities, not draw vocabulary.
pub trait DrawOps: DrawIconOps + DrawPrimitiveOps + DrawIndicatorOps + DrawDiagramOps + DrawControlOps + DrawTextOps {}

impl<T> DrawOps for T where T: DrawIconOps + DrawPrimitiveOps + DrawIndicatorOps + DrawDiagramOps + DrawControlOps + DrawTextOps {}
