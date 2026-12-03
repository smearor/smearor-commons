//! `Quad` - the fullscreen triangle-strip every pass renders.

use crate::gl::GlError;
use glow::HasContext;

/// A fullscreen quad: four `vec2` positions as a triangle strip,
/// attribute location 0 (`a_pos` in `super::program::QUAD_VERT`).
pub struct Quad {
    /// Vertex array object.
    vao: glow::VertexArray,
    /// Position buffer.
    vbo: glow::Buffer,
}

/// `x, y` pairs in clip space.
const VERTICES: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];

impl Quad {
    /// Allocates VAO + VBO.
    pub fn new(gl: &glow::Context) -> Result<Self, GlError> {
        unsafe {
            let vao = gl.create_vertex_array().map_err(GlError::Gl)?;
            let vbo = gl.create_buffer().map_err(GlError::Gl)?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_u8(&VERTICES), glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_vertex_array(None);
            Ok(Self { vao, vbo })
        }
    }

    /// Draws the quad (bind program first).
    pub fn draw(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            gl.bind_vertex_array(None);
        }
    }

    /// Deletes VAO + VBO (context death frees them anyway).
    pub fn delete(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
        }
    }
}

/// `&[f32]` as raw bytes for `buffer_data_u8_slice`.
fn as_u8(values: &[f32]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), std::mem::size_of_val(values)) }
}
