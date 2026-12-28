//! Layer-shell vocabulary for the Smearor ecosystem.
//!
//! [`SmearorLayer`] is the shared name for the four layer-shell
//! layers: it parses from CLI arguments ([`FromStr`]), deserializes
//! from configuration files (`serde`) and converts into the backend
//! [`gtk4_layer_shell::Layer`] when the `gtk4-layer-shell` feature
//! is enabled. [`LayerConfig`] is the config quartet apps repeat
//! across arguments, files and state. [`DisplayMode`] names the
//! surface kind itself - windowed, fullscreen or layer - shared by
//! every app's display settings and the `io.smearor.Presentation1`
//! contract. [`AnchorEdge`], [`Anchors`], [`Margins`] and
//! [`KeyboardInteractivity`] name the remaining layer-shell surface
//! geometry - where the surface docks, how far it sits off the
//! edges and whether it takes keyboard focus.
//!
//! With `gtk4-layer-shell` enabled, [`EdgeOf`] maps the snapped
//! four-orientation vocabularies - [`smearor_commons_geometry`]'s
//! `QuarterTurn`/`Rotation` and, behind the `layout` feature,
//! [`smearor_commons_layout`]'s `TableSide` - onto the layer-shell
//! `Edge` a surface anchors to.
//!
//! `serde` is unconditional; backend and domain integrations live
//! behind their feature gates.

mod anchor_edge;
mod anchors;
mod display_mode;
#[cfg(feature = "gtk4-layer-shell")]
mod edge_of;
mod exclusive_zone;
#[cfg(feature = "gtk4-layer-shell")]
mod gtk4_layer_shell;
mod keyboard_interactivity;
mod layer_config;
mod margins;
mod parse_anchor_edge_error;
mod parse_display_mode_error;
mod parse_exclusive_zone_error;
mod parse_keyboard_interactivity_error;
mod parse_layer_error;
mod parse_margins_error;
mod smearor_layer;

pub use anchor_edge::AnchorEdge;
pub use anchors::Anchors;
pub use display_mode::DisplayMode;
#[cfg(feature = "gtk4-layer-shell")]
pub use edge_of::EdgeOf;
pub use exclusive_zone::ExclusiveZone;
#[cfg(feature = "gtk4-layer-shell")]
pub use gtk4_layer_shell::apply_layer_shell;
pub use keyboard_interactivity::KeyboardInteractivity;
pub use layer_config::LayerConfig;
pub use margins::Margins;
pub use parse_anchor_edge_error::ParseAnchorEdgeError;
pub use parse_display_mode_error::ParseDisplayModeError;
pub use parse_exclusive_zone_error::ParseExclusiveZoneError;
pub use parse_keyboard_interactivity_error::ParseKeyboardInteractivityError;
pub use parse_layer_error::ParseLayerError;
pub use parse_margins_error::ParseMarginsError;
pub use smearor_layer::SmearorLayer;
