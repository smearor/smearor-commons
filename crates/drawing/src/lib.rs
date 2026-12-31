//! Shared rendering vocabulary on pixel buffers.
//!
//! The vocabulary is split into per-capability traits —
//! [`DrawPrimitiveOps`], [`DrawIconOps`], [`DrawTextOps`],
//! [`DrawIndicatorOps`] and [`DrawControlOps`] — so backends can
//! implement them incrementally
//! and consumers can bound on exactly the capabilities they need.
//! [`DrawOps`] bundles all of them as a supertrait for full-vocabulary
//! bounds. All traits are implemented for `BufferViewMut`<`Rgba`> — the
//! strided render target — and for `PixelBuffer`<`Rgba`>, which
//! delegates to its packed view. [`RenderContext`] is the builder facade
//! over a buffer target.
//!
//! Fonts are injected as `&FontVec` parameters; font loading and caching
//! stay with the consumer. Icon-name resolution likewise stays a
//! caller-provided `resolve_codepoint` closure. Where a meaningful
//! fallback exists the parameter is `Option<&FontVec>`: icons fall back
//! to [`DrawIconOps::draw_icon_placeholder`], text to the built-in
//! bitmap renderer.
//!
//! Import [`prelude`] to bring all capability traits into scope at once.
//!
//! # Internal layering
//!
//! - [`ops`]: the public, backend-neutral vocabulary (capability traits).
//! - [`tech`]: render-technology adapters — crate-internal wrappers over
//!   external rendering tech (e.g. `ab_glyph` glyph metrics) that any
//!   backend may use; not a backend itself.
//! - [`buffer`]: the software-raster backend — one directory module per
//!   capability (`buffer_view_mut` works, `pixel_buffer` delegates) plus
//!   its private machinery in `buffer/raster`.
//! - [`RenderContext`]: the public facade, generic over [`DrawTarget`].

mod buffer;
#[cfg(feature = "cairo")]
pub mod cairo;
#[cfg(feature = "gtk4")]
pub mod gsk;
#[cfg(feature = "gtk4")]
pub mod gtk;
mod ops;
mod render_context;
mod tech;

#[cfg(feature = "cairo")]
pub use cairo::CairoTarget;
#[cfg(feature = "cairo")]
pub use cairo::ClipSizeOps;
#[cfg(feature = "cairo")]
pub use cairo::DrawingError;
#[cfg(feature = "cairo")]
pub use cairo::FontKey;
#[cfg(feature = "cairo")]
pub use cairo::GlyphStyle;
#[cfg(feature = "cairo")]
pub use cairo::PathOps;
#[cfg(feature = "cairo")]
pub use cairo::Text;
#[cfg(feature = "cairo")]
pub use cairo::TextRing;
#[cfg(feature = "cairo")]
pub use cairo::TileFillOps;
#[cfg(feature = "cairo")]
pub use cairo::ToyFont;
#[cfg(feature = "cairo")]
pub use cairo::ViewSurface;
#[cfg(feature = "cairo")]
pub use cairo::centered_text_path;
#[cfg(feature = "cairo")]
pub use cairo::copy_region_to_surface;
#[cfg(feature = "cairo")]
pub use cairo::image_surface_from_buffer;
#[cfg(feature = "cairo")]
pub use cairo::pixel_buffer_from_surface;
#[cfg(feature = "gtk4")]
pub use gtk::CachedScene;
pub use ops::BEZIER_SUBDIVISIONS;
pub use ops::Badge;
pub use ops::BlitOps;
pub use ops::Button;
pub use ops::ButtonShape;
pub use ops::Callout;
pub use ops::Cap;
pub use ops::Checkbox;
pub use ops::ClipOps;
pub use ops::Codepoint;
pub use ops::Compass;
pub use ops::ControlColors;
pub use ops::ControlState;
pub use ops::Dial;
pub use ops::DrawBackend;
pub use ops::DrawControlOps;
pub use ops::DrawDiagramOps;
pub use ops::DrawIconOps;
pub use ops::DrawIndicatorOps;
pub use ops::DrawOps;
pub use ops::DrawPrimitiveOps;
#[allow(deprecated)]
pub use ops::DrawProgressOps;
pub use ops::DrawTarget;
pub use ops::DrawTextOps;
pub use ops::FillBezier;
pub use ops::FillCircle;
pub use ops::FillPolygon;
pub use ops::FillRect;
pub use ops::FillSector;
pub use ops::FillSectors;
pub use ops::FontScale;
pub use ops::Gauge;
pub use ops::Glyph;
pub use ops::GlyphCanvas;
pub use ops::GlyphIcon;
pub use ops::GlyphLayer;
pub use ops::Icon;
pub use ops::IconButton;
pub use ops::IconGrid;
pub use ops::IconInput;
pub use ops::IconResolver;
pub use ops::Meter;
pub use ops::Orientation;
pub use ops::PROGRESS_BAR_BOTTOM_MARGIN;
pub use ops::PageDots;
pub use ops::Panel;
pub use ops::ProgressBar;
pub use ops::STATUS_TILE_ICON_ANCHOR;
pub use ops::STATUS_TILE_ICON_MAX;
pub use ops::STATUS_TILE_INFO_ANCHOR;
pub use ops::STATUS_TILE_MAIN_ANCHOR;
pub use ops::Sankey;
pub use ops::SankeyColumn;
pub use ops::SankeyEdge;
pub use ops::SankeyFlow;
pub use ops::SankeyNode;
pub use ops::SankeyNodeIndex;
pub use ops::SankeyRibbon;
pub use ops::ScaleScalar;
pub use ops::ScrollBar;
pub use ops::SectorButton;
pub use ops::SegmentGauge;
pub use ops::SegmentedControl;
pub use ops::Slider;
#[cfg(feature = "png")]
pub use ops::SnapshotOps;
pub use ops::Sparkline;
pub use ops::Spinner;
pub use ops::StatusDot;
pub use ops::StatusTile;
pub use ops::StemSide;
pub use ops::Stepper;
pub use ops::StrokeArc;
pub use ops::StrokeBezier;
pub use ops::StrokeCircle;
pub use ops::StrokePolygon;
pub use ops::StrokePolyline;
pub use ops::StrokeRect;
pub use ops::StrokeSector;
pub use ops::StrokeSectors;
pub use ops::SwatchColor;
pub use ops::SwatchStyle;
pub use ops::TILE_GRID_ICON_FILL;
pub use ops::TILE_GRID_STACK_ICON_ANCHOR;
pub use ops::TILE_GRID_STACK_ICON_FILL;
pub use ops::TILE_GRID_STACK_TEXT_ANCHOR;
pub use ops::TILE_GRID_STACK_TEXT_SCALE;
pub use ops::TILE_GRID_TEXT_ANCHOR;
pub use ops::TILE_GRID_TEXT_SCALE;
pub use ops::TILE_MAX_LINES;
pub use ops::ThumbShape;
pub use ops::TileCell;
pub use ops::TileGrid;
pub use ops::TileIcon;
pub use ops::TileLayout;
pub use ops::TileLines;
pub use ops::TileText;
pub use ops::Toggle;
pub use ops::Wheel;
pub use render_context::RenderContext;

/// Re-exports all drawing capability traits — `use
/// smearor_commons_drawing::prelude::*;` brings the full vocabulary into
/// scope for method calls.
pub mod prelude {
    pub use crate::ops::BlitOps;
    pub use crate::ops::ClipOps;
    pub use crate::ops::Codepoint;
    pub use crate::ops::ControlState;
    pub use crate::ops::DrawBackend;
    pub use crate::ops::DrawControlOps;
    pub use crate::ops::DrawDiagramOps;
    pub use crate::ops::DrawIconOps;
    pub use crate::ops::DrawIndicatorOps;
    pub use crate::ops::DrawOps;
    pub use crate::ops::DrawPrimitiveOps;
    #[allow(deprecated)]
    pub use crate::ops::DrawProgressOps;
    pub use crate::ops::DrawTarget;
    pub use crate::ops::DrawTextOps;
    pub use crate::ops::FillBezier;
    pub use crate::ops::FillCircle;
    pub use crate::ops::FillPolygon;
    pub use crate::ops::FillRect;
    pub use crate::ops::FillSector;
    pub use crate::ops::FontScale;
    pub use crate::ops::Gauge;
    pub use crate::ops::Icon;
    pub use crate::ops::IconGrid;
    pub use crate::ops::Meter;
    pub use crate::ops::Orientation;
    pub use crate::ops::PROGRESS_BAR_BOTTOM_MARGIN;
    pub use crate::ops::PageDots;
    pub use crate::ops::Panel;
    pub use crate::ops::ProgressBar;
    pub use crate::ops::STATUS_TILE_ICON_ANCHOR;
    pub use crate::ops::STATUS_TILE_ICON_MAX;
    pub use crate::ops::STATUS_TILE_INFO_ANCHOR;
    pub use crate::ops::STATUS_TILE_MAIN_ANCHOR;
    pub use crate::ops::Sankey;
    pub use crate::ops::SankeyColumn;
    pub use crate::ops::SankeyEdge;
    pub use crate::ops::SankeyFlow;
    pub use crate::ops::SankeyNode;
    pub use crate::ops::SankeyNodeIndex;
    pub use crate::ops::SankeyRibbon;
    pub use crate::ops::ScaleScalar;
    pub use crate::ops::SectorButton;
    pub use crate::ops::SegmentGauge;
    pub use crate::ops::SegmentedControl;
    pub use crate::ops::Slider;
    #[cfg(feature = "png")]
    pub use crate::ops::SnapshotOps;
    pub use crate::ops::Sparkline;
    pub use crate::ops::Spinner;
    pub use crate::ops::StatusDot;
    pub use crate::ops::StatusTile;
    pub use crate::ops::Stepper;
    pub use crate::ops::StrokePolyline;
    pub use crate::ops::StrokeRect;
    pub use crate::ops::TILE_GRID_ICON_FILL;
    pub use crate::ops::TILE_GRID_STACK_ICON_ANCHOR;
    pub use crate::ops::TILE_GRID_STACK_ICON_FILL;
    pub use crate::ops::TILE_GRID_STACK_TEXT_ANCHOR;
    pub use crate::ops::TILE_GRID_STACK_TEXT_SCALE;
    pub use crate::ops::TILE_GRID_TEXT_ANCHOR;
    pub use crate::ops::TILE_GRID_TEXT_SCALE;
    pub use crate::ops::TILE_MAX_LINES;
    pub use crate::ops::ThumbShape;
    pub use crate::ops::TileCell;
    pub use crate::ops::TileGrid;
    pub use crate::ops::TileIcon;
    pub use crate::ops::TileLayout;
    pub use crate::ops::TileLines;
    pub use crate::ops::TileText;
    pub use crate::ops::Toggle;
    pub use crate::ops::Wheel;
}
