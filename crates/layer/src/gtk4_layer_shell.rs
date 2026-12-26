use crate::LayerConfig;
use crate::SmearorLayer;
use gtk4_layer_shell::Edge;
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

/// Applies `config` to `window` as a full-surface layer-shell
/// surface: anchored to all four edges so it spans the whole output
/// (the compositor stacks it by layer), namespaced for compositor
/// window rules, exclusive zone from `config.exclusive_zone` -
/// `None` enables the auto-exclusive-zone, [`Pixels::new(0)`] keeps
/// the surface purely overlay. When `config.layer` is `None` or the
/// display lacks layer-shell support the window stays a regular
/// toplevel. Returns whether the layer-shell path was taken, so the
/// caller can warn and size its fallback window.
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
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
    }
    match config.effective_exclusive_zone() {
        Some(zone) => window.set_exclusive_zone(zone.0),
        None => window.auto_exclusive_zone_enable(),
    }
    true
}
