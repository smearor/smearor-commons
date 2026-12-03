//! `Water` - a height-field ripple simulation.
//!
//! Two ping-ponged FBOs run the classic two-tap wave equation
//! (state texture channels: `r` = current height, `g` = previous
//! height) in `water_step.frag`; `water_shade.frag` derives a
//! normal from the field gradient and shades base/peak palette
//! colors with diffuse + specular light. Ambient drops rain from
//! the RNG at `ripple_density` per second; every
//! [`ContactEvent`] position injects a drop as well.

use crate::ParamSpec;
use crate::ParamValue;
use crate::gl::ContactEvent;
use crate::gl::Effect;
use crate::gl::GlError;
use crate::gl::Palette;
use crate::gl::PingPong;
use crate::gl::Program;
use crate::gl::Quad;
use crate::gl::Rng;
use crate::gl::effects::water::WaterParams;
use crate::gl::effects::water::params::PARAMS;
use crate::gl::params::param_count;
use crate::gl::params::param_mismatch;
use glow::HasContext;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_timing::FrameRate;
use std::time::Duration;

/// Steps at most 16 pending drops per GL pass (`u_drops` is sized
/// 16 in the shader).
const MAX_DROPS_PER_STEP: usize = 16;

/// Bounds the steps one render pass drains (`tick` may accumulate
/// more `speed` steps than a single frame can spend).
const MAX_STEPS_PER_FRAME: u32 = 8;

/// The water ripple effect.
pub struct Water {
    /// Current parameters (`set_params` reparses).
    params: WaterParams,
    /// Simulation step program (`water_step.frag`).
    step: Option<Program>,
    /// Shading program (`water_shade.frag`).
    shade: Option<Program>,
    /// Fullscreen quad.
    quad: Option<Quad>,
    /// Height-field ping-pong pair.
    field: Option<PingPong>,
    /// Drops pending injection into the next step passes.
    pending_drops: Vec<[f32; 3]>,
    /// Fractional-step accumulator (`speed` steps per second).
    step_accum: f32,
    /// Fractional-drop accumulator (`ripple_density` per second).
    drop_accum: f32,
    /// Elapsed render time for the shading pass.
    time: f32,
    /// Ambient drop positions.
    rng: Rng,
}

impl Default for Water {
    /// Defaults; GL state is allocated in `init_gl`.
    fn default() -> Self {
        Self {
            params: WaterParams::default(),
            step: None,
            shade: None,
            quad: None,
            field: None,
            pending_drops: Vec::new(),
            step_accum: 0.0,
            drop_accum: 0.0,
            time: 0.0,
            rng: Rng::new(0x5EED ^ 0xA7E5),
        }
    }
}

impl Water {
    /// Queues a drop at normalized `uv` (0..1) with `strength`.
    fn add_drop(&mut self, uv: [f32; 2], strength: f32) {
        self.pending_drops.push([uv[0].clamp(0.0, 1.0), uv[1].clamp(0.0, 1.0), strength]);
    }
}

impl Effect for Water {
    fn init_gl(&mut self, gl: &glow::Context) -> Result<(), GlError> {
        self.step = Some(Program::new(gl, include_str!("water_step.frag"))?);
        self.shade = Some(Program::new(gl, include_str!("water_shade.frag"))?);
        self.quad = Some(Quad::new(gl)?);
        self.field = Some(PingPong::new(gl, Size::new(Pixels(self.params.grid as i32), Pixels(self.params.grid as i32)))?);
        Ok(())
    }

    fn tick(&mut self, dt: Duration, interactions: &[ContactEvent]) {
        let seconds = dt.as_secs_f32();
        self.time += seconds;
        self.step_accum = (self.step_accum + seconds * self.params.speed as f32).min(MAX_STEPS_PER_FRAME as f32 * 4.0);
        self.drop_accum += seconds * self.params.ripple_density as f32;
        while self.drop_accum >= 1.0 {
            self.drop_accum -= 1.0;
            let x = self.rng.next_f32();
            let y = self.rng.next_f32();
            let strength = self.rng.range(0.4, 1.0);
            self.add_drop([x, y], strength);
        }
        for event in interactions {
            self.add_drop([event.position.x.as_f64() as f32, event.position.y.as_f64() as f32], 0.8);
        }
    }

    fn render(&mut self, gl: &glow::Context, viewport: Size<Pixels>) {
        let (Some(step), Some(shade), Some(quad), Some(field)) = (&mut self.step, &mut self.shade, &self.quad, &mut self.field) else {
            return;
        };
        let size = field.size();
        let texel = (1.0 / size.x.0 as f32, 1.0 / size.y.0 as f32);
        unsafe { gl.disable(glow::DEPTH_TEST) };
        for _ in 0..self.step_accum.trunc().min(MAX_STEPS_PER_FRAME as f32) as u32 {
            let drops: Vec<[f32; 3]> = self.pending_drops.drain(..MAX_DROPS_PER_STEP.min(self.pending_drops.len())).collect();
            step.bind(gl);
            unsafe {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(field.current()));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(field.next()));
                gl.viewport(0, 0, size.x.0, size.y.0);
            }
            step.uniform_i32(gl, "u_state", 0);
            step.uniform_vec2(gl, "u_texel", texel.0, texel.1);
            step.uniform_f32(gl, "u_damping", self.params.damping.clamped().as_f64() as f32);
            step.uniform_i32(gl, "u_drop_count", drops.len() as i32);
            if !drops.is_empty() {
                step.uniform_vec3_slice(gl, "u_drops", &drops);
            }
            quad.draw(gl);
            field.swap();
            self.step_accum -= 1.0;
        }
        self.pending_drops.clear();
        shade.bind(gl);
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(field.current()));
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, viewport.x.0 as i32, viewport.y.0 as i32);
        }
        shade.uniform_i32(gl, "u_state", 0);
        shade.uniform_vec2(gl, "u_texel", texel.0, texel.1);
        let base = self.params.palette.base();
        let peak = self.params.palette.peak();
        shade.uniform_vec3(gl, "u_base", base[0], base[1], base[2]);
        shade.uniform_vec3(gl, "u_peak", peak[0], peak[1], peak[2]);
        shade.uniform_f32(gl, "u_time", self.time);
        quad.draw(gl);
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.use_program(None);
        }
    }

    fn max_fps(&self) -> FrameRate {
        self.params.max_fps
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn values(&self) -> Vec<ParamValue> {
        vec![
            ParamValue::Float(self.params.ripple_density),
            ParamValue::Float(self.params.speed),
            ParamValue::Int(self.params.grid as i64),
            ParamValue::Float(self.params.damping.as_f64()),
            ParamValue::Choice(self.params.palette.index()),
            ParamValue::Float(self.params.max_fps.0),
        ]
    }

    fn set_values(&mut self, values: &[ParamValue]) -> Result<(), GlError> {
        if values.len() != PARAMS.len() {
            return Err(param_count("water", PARAMS, values.len()));
        }
        let float = |index: usize| values[index].as_f64().ok_or_else(|| param_mismatch(PARAMS, index));
        let int = |index: usize| values[index].as_i64().ok_or_else(|| param_mismatch(PARAMS, index));
        let choice = |index: usize| values[index].as_usize().ok_or_else(|| param_mismatch(PARAMS, index));
        self.params.ripple_density = float(0)?;
        self.params.speed = float(1)?;
        self.params.grid = int(2)? as u32;
        self.params.damping = smearor_commons_geometry::Fraction::new(float(3)?);
        self.params.palette = Palette::at(choice(4)?).ok_or_else(|| param_mismatch(PARAMS, 4))?;
        self.params.max_fps = FrameRate::new(float(5)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gl::ContactKind;
    use serde_json::json;

    #[test]
    fn tick_seeds_ambient_drops_deterministically() {
        let mut a = Water::default();
        let mut b = Water::default();
        a.tick(Duration::from_millis(500), &[]);
        b.tick(Duration::from_millis(500), &[]);
        assert_eq!(a.pending_drops, b.pending_drops);
        assert!(!a.pending_drops.is_empty());
    }

    #[test]
    fn interaction_positions_queue_drops() {
        let mut water = Water::default();
        water.tick(
            Duration::ZERO,
            &[ContactEvent {
                kind: ContactKind::Move,
                position: smearor_commons_geometry::Vec2::new(smearor_commons_geometry::Fraction::new(0.5), smearor_commons_geometry::Fraction::new(0.5)),
            }],
        );
        assert!(
            water
                .pending_drops
                .iter()
                .any(|drop| (drop[0] - 0.5).abs() < 0.01 && (drop[1] - 0.5).abs() < 0.01)
        );
    }

    #[test]
    fn set_params_rejects_unknown_keys() {
        let mut water = Water::default();
        assert!(water.set_params(&json!({ "nope": 1 })).is_err());
        water.set_params(&json!({ "ripple_density": 0.0 })).expect("valid");
        assert_eq!(water.params.ripple_density, 0.0);
    }
}
