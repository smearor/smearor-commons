//! `Program` - GLSL compile/link and uniform plumbing.

use crate::gl::GlError;
use glow::HasContext;
use std::collections::HashMap;

/// The shared fullscreen-quad vertex shader source
/// (`include_str!`d at build time).
pub const QUAD_VERT: &str = include_str!("shaders/quad.vert");

/// A compiled, linked GL program over `QUAD_VERT` and an
/// effect fragment shader.
///
/// Sources carry no `#version` line - [`Program::new`] prepends
/// `300 es` for embedded contexts and `330` for desktop GL, so the
/// same shader body runs on both.
pub struct Program {
    /// The GL program handle.
    handle: glow::Program,
    /// Resolved uniform locations (lazily filled).
    uniforms: HashMap<String, glow::UniformLocation>,
}

impl Program {
    /// Compiles `QUAD_VERT` + `fragment` and links them.
    pub fn new(gl: &glow::Context, fragment: &str) -> Result<Self, GlError> {
        let es = gl.version().is_embedded;
        let header = if es { "#version 300 es\nprecision highp float;\n" } else { "#version 330\n" };
        let vertex = compile(gl, glow::VERTEX_SHADER, &format!("{header}{QUAD_VERT}"))?;
        let fragment = compile(gl, glow::FRAGMENT_SHADER, &format!("{header}{fragment}"))?;
        let handle = unsafe { gl.create_program().map_err(GlError::Gl)? };
        unsafe {
            gl.attach_shader(handle, vertex);
            gl.attach_shader(handle, fragment);
            gl.bind_attrib_location(handle, 0, "a_pos");
            gl.link_program(handle);
            gl.detach_shader(handle, vertex);
            gl.detach_shader(handle, fragment);
            gl.delete_shader(vertex);
            gl.delete_shader(fragment);
        }
        if unsafe { !gl.get_program_link_status(handle) } {
            let log = unsafe { gl.get_program_info_log(handle) };
            unsafe { gl.delete_program(handle) };
            return Err(GlError::Gl(format!("link failed: {log}")));
        }
        Ok(Self {
            handle,
            uniforms: HashMap::new(),
        })
    }

    /// Makes this program current.
    pub fn bind(&self, gl: &glow::Context) {
        unsafe { gl.use_program(Some(self.handle)) };
    }

    /// `glUniform1i` on a named uniform (locations cached).
    pub fn uniform_i32(&mut self, gl: &glow::Context, name: &str, value: i32) {
        unsafe { gl.uniform_1_i32(self.location(gl, name), value) };
    }

    /// `glUniform1f` on a named uniform.
    pub fn uniform_f32(&mut self, gl: &glow::Context, name: &str, value: f32) {
        unsafe { gl.uniform_1_f32(self.location(gl, name), value) };
    }

    /// `glUniform2f` on a named uniform.
    pub fn uniform_vec2(&mut self, gl: &glow::Context, name: &str, x: f32, y: f32) {
        unsafe { gl.uniform_2_f32(self.location(gl, name), x, y) };
    }

    /// `glUniform3f` on a named uniform.
    pub fn uniform_vec3(&mut self, gl: &glow::Context, name: &str, x: f32, y: f32, z: f32) {
        unsafe { gl.uniform_3_f32(self.location(gl, name), x, y, z) };
    }

    /// `glUniform4f` on a named uniform.
    pub fn uniform_vec4(&mut self, gl: &glow::Context, name: &str, x: f32, y: f32, z: f32, w: f32) {
        unsafe { gl.uniform_4_f32(self.location(gl, name), x, y, z, w) };
    }

    /// `glUniform3fv` on a named uniform array.
    pub fn uniform_vec3_slice(&mut self, gl: &glow::Context, name: &str, values: &[[f32; 3]]) {
        unsafe { gl.uniform_3_f32_slice(self.location(gl, name), bytemuck_values(values)) };
    }

    /// Resolves (and caches) a uniform location.
    fn location(&mut self, gl: &glow::Context, name: &str) -> Option<&glow::UniformLocation> {
        if !self.uniforms.contains_key(name)
            && let Some(location) = unsafe { gl.get_uniform_location(self.handle, name) }
        {
            self.uniforms.insert(name.to_owned(), location);
        }
        self.uniforms.get(name)
    }

    /// Deletes the GL program (call with a live context; teardown
    /// drops the whole context anyway).
    pub fn delete(&self, gl: &glow::Context) {
        unsafe { gl.delete_program(self.handle) };
    }
}

/// Compiles one shader stage; the log is returned as `Gl` on
/// failure.
fn compile(gl: &glow::Context, stage: u32, source: &str) -> Result<glow::Shader, GlError> {
    let shader = unsafe { gl.create_shader(stage).map_err(GlError::Gl)? };
    unsafe {
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
    }
    if unsafe { !gl.get_shader_compile_status(shader) } {
        let log = unsafe { gl.get_shader_info_log(shader) };
        unsafe { gl.delete_shader(shader) };
        return Err(GlError::Gl(format!("shader compile failed: {log}")));
    }
    Ok(shader)
}

/// Reinterprets `&[[f32; 3]]` as `&[f32]` - `[f32; 3]` is
/// `repr(Rust)` but layout-compatible with three packed floats.
fn bytemuck_values(values: &[[f32; 3]]) -> &[f32] {
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast::<f32>(), values.len() * 3) }
}
