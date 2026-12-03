//! `Matrix` - the digital-rain glyph fall.
//!
//! A [`GlyphAtlas`] (8x8 luminance cells, rasterized via
//! `ab_glyph` or a procedural fallback when no font loads) feeds
//! `matrix.frag`, which scrolls per-column trails and re-rolls
//! glyph indices per fall tick. Fully shader-driven - the CPU side
//! only tracks elapsed time.

use crate::ParamSpec;
use crate::ParamValue;
use crate::gl::ContactEvent;
use crate::gl::Effect;
use crate::gl::GlError;
use crate::gl::Palette;
use crate::gl::Program;
use crate::gl::Quad;
use crate::gl::effects::matrix::GlyphSet;
use crate::gl::effects::matrix::MatrixParams;
use crate::gl::effects::matrix::glyph_atlas::ATLAS_CELLS;
use crate::gl::effects::matrix::glyph_atlas::CELL_PX;
use crate::gl::effects::matrix::glyph_atlas::GlyphAtlas;
use crate::gl::effects::matrix::params::PARAMS;
use crate::gl::params::param_count;
use crate::gl::params::param_mismatch;
use glow::Context;
use glow::HasContext;
use glow::Texture;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_timing::FrameRate;
use std::time::Duration;

/// The digital-rain effect.
pub struct Matrix {
    /// Current parameters (`set_params` reparses).
    params: MatrixParams,
    /// Render program (`matrix.frag`).
    program: Option<Program>,
    /// Fullscreen quad.
    quad: Option<Quad>,
    /// Uploaded glyph atlas texture.
    atlas: Option<Texture>,
    /// Elapsed time for the fall animation.
    time: f32,
}

impl Default for Matrix {
    /// Defaults; GL state is allocated in `init_gl`.
    fn default() -> Self {
        Self {
            params: MatrixParams::default(),
            program: None,
            quad: None,
            atlas: None,
            time: 0.0,
        }
    }
}

impl Matrix {
    /// Rasterizes and uploads the atlas for the current
    /// `glyph_set`/`font`.
    fn upload_atlas(&mut self, gl: &Context) -> Result<(), GlError> {
        let atlas = GlyphAtlas::build(self.params.glyph_set, &self.params.font);
        unsafe {
            if let Some(old) = self.atlas.take() {
                gl.delete_texture(old);
            }
            let texture = gl.create_texture().map_err(GlError::Gl)?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            let side = CELL_PX * ATLAS_CELLS;
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::R8 as i32,
                side as i32,
                side as i32,
                0,
                glow::RED,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&atlas.pixels)),
            );
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
            gl.bind_texture(glow::TEXTURE_2D, None);
            self.atlas = Some(texture);
        }
        Ok(())
    }
}

impl Effect for Matrix {
    fn init_gl(&mut self, gl: &Context) -> Result<(), GlError> {
        self.program = Some(Program::new(gl, include_str!("matrix.frag"))?);
        self.quad = Some(Quad::new(gl)?);
        self.upload_atlas(gl)?;
        Ok(())
    }

    fn tick(&mut self, dt: Duration, _interactions: &[ContactEvent]) {
        self.time += dt.as_secs_f32();
    }

    fn render(&mut self, gl: &Context, viewport: Size<Pixels>) {
        let (Some(program), Some(quad), Some(atlas)) = (&mut self.program, &self.quad, self.atlas) else {
            return;
        };
        program.bind(gl);
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(atlas));
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, viewport.x.0 as i32, viewport.y.0 as i32);
            gl.disable(glow::DEPTH_TEST);
        }
        program.uniform_i32(gl, "u_atlas", 0);
        program.uniform_vec2(gl, "u_atlas_cells", ATLAS_CELLS as f32, ATLAS_CELLS as f32);
        // Square cells: column count follows the aspect ratio so
        // glyphs never stretch.
        let rows = self.params.rows;
        let cols = (rows as f32 * viewport.x.0 as f32 / viewport.y.0 as f32).max(1.0) * self.params.density as f32;
        program.uniform_vec2(gl, "u_cell_count", cols, rows as f32);
        program.uniform_f32(gl, "u_time", self.time);
        program.uniform_f32(gl, "u_speed", self.params.speed as f32);
        let base = self.params.palette.base();
        let peak = self.params.palette.peak();
        program.uniform_vec3(gl, "u_base", base[0], base[1], base[2]);
        program.uniform_vec3(gl, "u_peak", peak[0], peak[1], peak[2]);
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
            ParamValue::Choice(self.params.glyph_set.index()),
            ParamValue::Float(self.params.density),
            ParamValue::Float(self.params.speed),
            ParamValue::Choice(self.params.palette.index()),
            ParamValue::Float(self.params.max_fps.0),
            ParamValue::Text(self.params.font.clone()),
            ParamValue::Float(self.params.rows),
        ]
    }

    fn set_values(&mut self, values: &[ParamValue]) -> Result<(), GlError> {
        if values.len() != PARAMS.len() {
            return Err(param_count("matrix", PARAMS, values.len()));
        }
        let float = |index: usize| values[index].as_f64().ok_or_else(|| param_mismatch(PARAMS, index));
        let choice = |index: usize| values[index].as_usize().ok_or_else(|| param_mismatch(PARAMS, index));
        let text = |index: usize| values[index].as_str().map(str::to_owned).ok_or_else(|| param_mismatch(PARAMS, index));
        self.params.glyph_set = GlyphSet::at(choice(0)?).ok_or_else(|| param_mismatch(PARAMS, 0))?;
        self.params.density = float(1)?;
        self.params.speed = float(2)?;
        self.params.palette = Palette::at(choice(3)?).ok_or_else(|| param_mismatch(PARAMS, 3))?;
        self.params.max_fps = FrameRate::new(float(4)?);
        self.params.font = text(5)?;
        self.params.rows = float(6)?;
        Ok(())
    }
}
