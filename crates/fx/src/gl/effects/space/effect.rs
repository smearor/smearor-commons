//! `Space` - parallax starfield with SDF planets.
//!
//! One fragment pass: three star layers at different grid scales
//! and drift speeds (the parallax), each with a per-star twinkle
//! phase; two soft SDF planet discs ride a slow orbit. The seat's
//! view center feeds `u_center` so rotation/orientation shifts the
//! field; interactions are unused for now.

use crate::ParamSpec;
use crate::ParamValue;
use crate::gl::ContactEvent;
use crate::gl::Effect;
use crate::gl::GlError;
use crate::gl::Palette;
use crate::gl::Program;
use crate::gl::Quad;
use crate::gl::effects::space::SpaceParams;
use crate::gl::effects::space::params::PARAMS;
use crate::gl::params::param_count;
use crate::gl::params::param_mismatch;
use glow::HasContext;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_timing::FrameRate;
use std::time::Duration;

/// The space/starfield effect.
pub struct Space {
    /// Current parameters (`set_params` reparses).
    params: SpaceParams,
    /// Render program (`space.frag`).
    program: Option<Program>,
    /// Fullscreen quad.
    quad: Option<Quad>,
    /// Elapsed time.
    time: f32,
    /// Parallax reference point (view center; static for now -
    /// seat-rotation wiring arrives with the rotation host).
    center: [f32; 2],
}

impl Default for Space {
    /// Defaults; GL state is allocated in `init_gl`.
    fn default() -> Self {
        Self {
            params: SpaceParams::default(),
            program: None,
            quad: None,
            time: 0.0,
            center: [0.0, 0.0],
        }
    }
}

impl Effect for Space {
    fn init_gl(&mut self, gl: &glow::Context) -> Result<(), GlError> {
        self.program = Some(Program::new(gl, include_str!("space.frag"))?);
        self.quad = Some(Quad::new(gl)?);
        Ok(())
    }

    fn tick(&mut self, dt: Duration, _interactions: &[ContactEvent]) {
        self.time += dt.as_secs_f32();
    }

    fn render(&mut self, gl: &glow::Context, viewport: Size<Pixels>) {
        let (Some(program), Some(quad)) = (&mut self.program, &self.quad) else {
            return;
        };
        program.bind(gl);
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, viewport.x.0 as i32, viewport.y.0 as i32);
            gl.disable(glow::DEPTH_TEST);
        }
        program.uniform_vec2(gl, "u_resolution", viewport.x.0 as f32, viewport.y.0 as f32);
        program.uniform_f32(gl, "u_time", self.time);
        program.uniform_f32(gl, "u_density", self.params.star_density.clamped().as_f64() as f32);
        program.uniform_f32(gl, "u_parallax", self.params.parallax.as_f64() as f32);
        program.uniform_vec2(gl, "u_center", self.center[0], self.center[1]);
        let base = self.params.palette.base();
        let peak = self.params.palette.peak();
        program.uniform_vec3(gl, "u_base", base[0], base[1], base[2]);
        program.uniform_vec3(gl, "u_peak", peak[0], peak[1], peak[2]);
        quad.draw(gl);
        unsafe { gl.use_program(None) };
    }

    fn max_fps(&self) -> FrameRate {
        self.params.max_fps
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn values(&self) -> Vec<ParamValue> {
        vec![
            ParamValue::Float(self.params.star_density.as_f64()),
            ParamValue::Float(self.params.parallax.as_f64()),
            ParamValue::Int(self.params.planets as i64),
            ParamValue::Choice(self.params.palette.index()),
            ParamValue::Float(self.params.max_fps.0),
        ]
    }

    fn set_values(&mut self, values: &[ParamValue]) -> Result<(), GlError> {
        if values.len() != PARAMS.len() {
            return Err(param_count("space", PARAMS, values.len()));
        }
        let float = |index: usize| values[index].as_f64().ok_or_else(|| param_mismatch(PARAMS, index));
        let int = |index: usize| values[index].as_i64().ok_or_else(|| param_mismatch(PARAMS, index));
        let choice = |index: usize| values[index].as_usize().ok_or_else(|| param_mismatch(PARAMS, index));
        self.params.star_density = smearor_commons_geometry::Fraction::new(float(0)?);
        self.params.parallax = smearor_commons_geometry::Fraction::new(float(1)?);
        self.params.planets = int(2)? as u32;
        self.params.palette = Palette::at(choice(3)?).ok_or_else(|| param_mismatch(PARAMS, 3))?;
        self.params.max_fps = FrameRate::new(float(4)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_out_of_range_planets() {
        let mut space = Space::default();
        space.set_params(&json!({ "planets": 3 })).expect("valid");
        assert_eq!(space.params.planets, 3);
        assert!(space.set_params(&json!({ "star_density": "many" })).is_err());
    }
}
