//! `Blobs` - drifting metaball attractors.
//!
//! A small CPU simulation wanders `count` attractors around the
//! normalized plane (deterministic via the seeded [`Rng`]); the
//! fragment shader evaluates the metaball field
//! `sum(r / d^2)` and thresholds it into the palette's base/peak
//! ramp. No simulation FBOs - one pass, uniforms only.

use crate::ParamSpec;
use crate::ParamValue;
use crate::gl::ContactEvent;
use crate::gl::Effect;
use crate::gl::GlError;
use crate::gl::Palette;
use crate::gl::Program;
use crate::gl::Quad;
use crate::gl::Rng;
use crate::gl::effects::blobs::BlobsParams;
use crate::gl::effects::blobs::params::PARAMS;
use crate::gl::params::param_count;
use crate::gl::params::param_mismatch;
use glow::HasContext;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_timing::FrameRate;
use std::time::Duration;

/// The shader's `u_blobs` uniform array size.
const MAX_BLOBS: usize = 32;

/// The metaball effect.
pub struct Blobs {
    /// Current parameters (`set_params` reparses).
    params: BlobsParams,
    /// Render program (`blobs.frag`).
    program: Option<Program>,
    /// Fullscreen quad.
    quad: Option<Quad>,
    /// Attractor state: `x, y` in 0..1, `r` field strength.
    blobs: Vec<[f32; 3]>,
    /// Per-attractor drift velocity.
    velocities: Vec<[f32; 2]>,
}

impl Default for Blobs {
    /// Defaults; GL state is allocated in `init_gl`, attractors on
    /// first `tick`/`init_gl` via `reseed`.
    fn default() -> Self {
        Self {
            params: BlobsParams::default(),
            program: None,
            quad: None,
            blobs: Vec::new(),
            velocities: Vec::new(),
        }
    }
}

impl Blobs {
    /// (Re)seeds the attractor field from `params` - called when
    /// the blob count or seed changes.
    fn reseed(&mut self) {
        let count = self.params.count.min(MAX_BLOBS as u32) as usize;
        let mut rng = Rng::new(self.params.seed.max(1));
        self.blobs.clear();
        self.velocities.clear();
        for _ in 0..count {
            self.blobs.push([rng.next_f32(), rng.next_f32(), self.params.size as f32]);
            let angle = rng.range(0.0, std::f32::consts::TAU);
            self.velocities.push([angle.cos(), angle.sin()]);
        }
    }
}

impl Effect for Blobs {
    fn init_gl(&mut self, gl: &glow::Context) -> Result<(), GlError> {
        self.program = Some(Program::new(gl, include_str!("blobs.frag"))?);
        self.quad = Some(Quad::new(gl)?);
        self.reseed();
        Ok(())
    }

    fn tick(&mut self, dt: Duration, _interactions: &[ContactEvent]) {
        if self.blobs.len() != self.params.count.min(MAX_BLOBS as u32) as usize {
            self.reseed();
        }
        let distance = self.params.speed as f32 * dt.as_secs_f32();
        for (blob, velocity) in self.blobs.iter_mut().zip(&self.velocities) {
            blob[0] += velocity[0] * distance;
            blob[1] += velocity[1] * distance;
            blob[0] = blob[0].rem_euclid(1.0);
            blob[1] = blob[1].rem_euclid(1.0);
        }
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
        program.uniform_i32(gl, "u_count", self.blobs.len() as i32);
        if !self.blobs.is_empty() {
            program.uniform_vec3_slice(gl, "u_blobs", &self.blobs);
        }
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
            ParamValue::Int(self.params.count as i64),
            ParamValue::Float(self.params.size),
            ParamValue::Float(self.params.speed),
            ParamValue::Choice(self.params.palette.index()),
            ParamValue::Float(self.params.max_fps.0),
            ParamValue::Int(self.params.seed as i64),
        ]
    }

    fn set_values(&mut self, values: &[ParamValue]) -> Result<(), GlError> {
        if values.len() != PARAMS.len() {
            return Err(param_count("blobs", PARAMS, values.len()));
        }
        let int = |index: usize| values[index].as_i64().ok_or_else(|| param_mismatch(PARAMS, index));
        let float = |index: usize| values[index].as_f64().ok_or_else(|| param_mismatch(PARAMS, index));
        let choice = |index: usize| values[index].as_usize().ok_or_else(|| param_mismatch(PARAMS, index));
        let previous_seed = self.params.seed;
        let previous_count = self.params.count;
        self.params.count = int(0)? as u32;
        self.params.size = float(1)?;
        self.params.speed = float(2)?;
        self.params.palette = Palette::at(choice(3)?).ok_or_else(|| param_mismatch(PARAMS, 3))?;
        self.params.max_fps = FrameRate::new(float(4)?);
        self.params.seed = int(5)? as u64;
        if self.params.seed != previous_seed || self.params.count != previous_count {
            self.reseed();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn same_seed_same_attractors() {
        let mut a = Blobs::default();
        let mut b = Blobs::default();
        a.reseed();
        b.reseed();
        assert_eq!(a.blobs, b.blobs);
        a.tick(Duration::from_millis(16), &[]);
        b.tick(Duration::from_millis(16), &[]);
        assert_eq!(a.blobs, b.blobs);
    }

    #[test]
    fn count_change_reseeds() {
        let mut blobs = Blobs::default();
        blobs.reseed();
        blobs.set_params(&json!({ "count": 20, "seed": 1 })).expect("valid");
        assert_eq!(blobs.blobs.len(), 20);
    }

    #[test]
    fn attractors_wrap_around() {
        let mut blobs = Blobs {
            blobs: vec![[0.99, 0.99, 0.01]],
            velocities: vec![[1.0, 1.0]],
            params: BlobsParams {
                count: 1,
                ..Default::default()
            },
            ..Default::default()
        };
        blobs.tick(Duration::from_secs(10), &[]);
        // speed=0.15 * 10s = 1.5 units drift from 0.99 -> wraps to ~0.49.
        assert!(blobs.blobs[0][0] < 1.0 && blobs.blobs[0][1] < 1.0);
        assert!((blobs.blobs[0][0] - 0.49).abs() < 0.01);
    }
}
