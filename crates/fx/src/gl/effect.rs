//! `Effect` - the trait every GL-driven background implements.

use crate::ParamSpec;
use crate::ParamValue;
use crate::gl::ContactEvent;
use crate::gl::GlError;
use glow::Context;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_timing::FrameRate;
use std::time::Duration;

/// A procedural background effect rendered into a GL framebuffer
/// the host provides (a `gtk4::GLArea`, a smithay texture, an
/// offscreen FBO).
///
/// Lifecycle: the host calls [`init_gl`](Effect::init_gl) once with
/// the active context (again after every suspend - contexts are
/// released on teardown), drives [`tick`](Effect::tick) from its
/// frame clock, then [`render`](Effect::render) on every frame.
///
/// Unlike [`crate::WindowEffect`] (stateless, per-pixel, CPU) an
/// `Effect` is a stateful simulation: it owns programs and
/// framebuffers, integrates `dt` and reacts to [`ContactEvent`]s.
/// The parameter surface mirrors `WindowEffect`'s: [`params`][Effect::params]
/// declares keys/labels/widget kinds (with bounds and defaults),
/// [`values`][Effect::values]/[`set_values`][Effect::set_values] are
/// the live read/write currency, and
/// [`set_params`][Effect::set_params] is the strict JSON bridge for
/// config files.
pub trait Effect {
    /// One-time initialization with the active GL context: compile
    /// shaders, allocate framebuffers, build atlases.
    fn init_gl(&mut self, gl: &Context) -> Result<(), GlError>;

    /// Simulation step. `dt` is the real elapsed time (the host
    /// clamps runaway frames); `contacts` are the
    /// [`ContactEvent`]s drained since the last tick - effects
    /// without interaction support ignore them.
    fn tick(&mut self, dt: Duration, contacts: &[ContactEvent]);

    /// Renders the current state into the bound framebuffer.
    /// `&mut` because simulation-in-render effects advance their
    /// ping-pong targets here.
    fn render(&mut self, gl: &Context, viewport: Size<Pixels>);

    /// Parameter metadata - the `&'static` spec table everything
    /// downstream (UI rows, defaults, `set_params`) reads from.
    fn params(&self) -> &'static [ParamSpec];

    /// The live parameter values in `params()` order.
    fn values(&self) -> Vec<ParamValue>;

    /// Applies `values` (in `params()` order) onto the effect's
    /// fields; length/kind mismatches yield [`GlError::Param`].
    fn set_values(&mut self, values: &[ParamValue]) -> Result<(), GlError>;

    /// Applies a JSON `params` object: keys must name `params()`
    /// specs (strict, like `deny_unknown_fields`), values convert
    /// per [`crate::ParamKind`], `null`/missing resets to the spec
    /// defaults.
    fn set_params(&mut self, params: &serde_json::Value) -> Result<(), GlError> {
        let mut values = self.values();
        crate::gl::params::patch_values(self.params(), &mut values, params)?;
        self.set_values(&values)
    }

    /// The render-loop frame cap (`max_fps` param, typically 30);
    /// the host's frame clock honors it.
    fn max_fps(&self) -> FrameRate;
}
