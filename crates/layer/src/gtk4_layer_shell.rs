use crate::AnchorEdge;
use crate::KeyboardInteractivity;
use crate::LayerConfig;
use crate::SmearorLayer;
use gtk4_layer_shell::Edge;
use gtk4_layer_shell::KeyboardMode;
use gtk4_layer_shell::Layer;
use gtk4_layer_shell::LayerShell;

impl From<SmearorLayer> for Layer {
    fn from(layer: SmearorLayer) -> Self {
        match layer {
            SmearorLayer::Background => Layer::Background,
            SmearorLayer::Bottom => Layer::Bottom,
            SmearorLayer::Top => Layer::Top,
            SmearorLayer::Overlay => Layer::Overlay,
        }
    }
}

impl From<Layer> for SmearorLayer {
    fn from(layer: Layer) -> Self {
        match layer {
            Layer::Background => Self::Background,
            Layer::Bottom => Self::Bottom,
            Layer::Top => Self::Top,
            Layer::Overlay => Self::Overlay,
            _ => Self::Top,
        }
    }
}

impl From<AnchorEdge> for Edge {
    fn from(edge: AnchorEdge) -> Self {
        match edge {
            AnchorEdge::Top => Edge::Top,
            AnchorEdge::Bottom => Edge::Bottom,
            AnchorEdge::Left => Edge::Left,
            AnchorEdge::Right => Edge::Right,
        }
    }
}

impl From<Edge> for AnchorEdge {
    fn from(edge: Edge) -> Self {
        match edge {
            Edge::Top => Self::Top,
            Edge::Bottom => Self::Bottom,
            Edge::Left => Self::Left,
            Edge::Right => Self::Right,
            _ => Self::Top,
        }
    }
}

impl From<KeyboardInteractivity> for KeyboardMode {
    fn from(mode: KeyboardInteractivity) -> Self {
        match mode {
            KeyboardInteractivity::None => KeyboardMode::None,
            KeyboardInteractivity::Exclusive => KeyboardMode::Exclusive,
            KeyboardInteractivity::OnDemand => KeyboardMode::OnDemand,
        }
    }
}

impl From<KeyboardMode> for KeyboardInteractivity {
    fn from(mode: KeyboardMode) -> Self {
        match mode {
            KeyboardMode::None => Self::None,
            KeyboardMode::Exclusive => Self::Exclusive,
            KeyboardMode::OnDemand => Self::OnDemand,
            _ => Self::None,
        }
    }
}

/// Applies `config` to `window` as a full-surface layer-shell
/// surface: anchored to the edges in `config.anchors` (all four when
/// unset, so it spans the whole output and the compositor stacks it
/// by layer), per-edge margins from `config.margins`, namespaced for
/// compositor window rules, keyboard mode from
/// `config.keyboard_interactivity`, exclusive zone from
/// `config.exclusive_zone` - `None` enables the auto-exclusive-zone,
/// [`Pixels::new(0)`] keeps the surface purely overlay. When
/// `config.layer` is `None` or the display lacks layer-shell support
/// the window stays a regular toplevel. Returns whether the
/// layer-shell path was taken, so the caller can warn and size its
/// fallback window.
pub fn apply_layer_shell<W: LayerShell>(window: &W, config: &LayerConfig) -> bool {
    let Some(layer) = config.layer else { return false };
    if !gtk4_layer_shell::is_supported() {
        return false;
    }
    window.init_layer_shell();
    window.set_layer(layer.into());
    if let Some(namespace) = &config.namespace {
        window.set_namespace(Some(namespace));
    }
    for edge in AnchorEdge::ALL {
        window.set_anchor(edge.into(), config.anchors.as_ref().is_none_or(|anchors| anchors.contains(edge)));
    }
    if let Some(margins) = &config.margins {
        for (edge, pixels) in margins.as_map() {
            window.set_margin((*edge).into(), pixels.0);
        }
    }
    if let Some(mode) = config.keyboard_interactivity {
        window.set_keyboard_mode(mode.into());
    }
    match config.effective_exclusive_zone() {
        Some(zone) => window.set_exclusive_zone(zone.0),
        None => window.auto_exclusive_zone_enable(),
    }
    true
}
