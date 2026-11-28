//! The `SceneInput` — the inputs a rendered frame was built from.

use std::time::Duration;

use smearor_commons_geometry::ScaleFactor;

use crate::model::Demo;

/// The inputs one rendered frame was built from — the raster path
/// stores them so the next frame's specs can be diffed for
/// dirty-region clipping.
#[derive(Clone, Copy)]
pub struct SceneInput {
    /// Dashboard state at render time.
    pub demo: Demo,
    /// Animation clock at render time — the spinner angle, the
    /// status-dot halo pulse and the sparkline samples derive from it.
    pub secs: Duration,
    /// Device scale at render time.
    pub z: ScaleFactor,
}
