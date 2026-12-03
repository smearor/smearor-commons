//! `PingPong` - the read/write FBO pair simulation effects use.

use crate::gl::GlError;
use glow::Context;
use glow::Framebuffer;
use glow::HasContext;
use glow::Texture;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;

/// One framebuffer + RGBA8 texture of fixed size.
struct Target {
    /// The framebuffer object.
    fbo: Framebuffer,
    /// Its color attachment.
    texture: Texture,
}

/// Two interchangeable render targets: the simulation reads
/// `current`, writes `next`, then [`Self::swap`] flips them.
pub struct PingPong {
    /// The two render targets.
    pair: [Target; 2],
    /// Which index holds the newest state (0 or 1).
    front: usize,
    /// Texture size in pixels.
    size: Size<Pixels<i32>>,
}

impl PingPong {
    /// Allocates both targets at `size` pixels (linear-filtered
    /// RGBA8, clamped edges).
    pub fn new(gl: &Context, size: Size<Pixels<i32>>) -> Result<Self, GlError> {
        Ok(Self {
            pair: [target(gl, size.x.0, size.y.0)?, target(gl, size.x.0, size.y.0)?],
            front: 0,
            size,
        })
    }

    /// The texture to *read* state from.
    pub fn current(&self) -> glow::Texture {
        self.pair[self.front].texture
    }

    /// The framebuffer to *write* the next state into; the draw
    /// binds it, then [`Self::swap`] makes it current.
    pub fn next(&self) -> glow::Framebuffer {
        self.pair[1 - self.front].fbo
    }

    /// Texture size in pixels.
    pub fn size(&self) -> Size<Pixels<i32>> {
        self.size
    }

    /// Flips read/write roles after a simulation pass.
    pub fn swap(&mut self) {
        self.front = 1 - self.front;
    }

    /// Deletes FBOs + textures (context death frees them anyway).
    pub fn delete(&self, gl: &glow::Context) {
        for target in &self.pair {
            unsafe {
                gl.delete_framebuffer(target.fbo);
                gl.delete_texture(target.texture);
            }
        }
    }
}

/// Allocates one FBO + RGBA8 texture target.
fn target(gl: &glow::Context, width: i32, height: i32) -> Result<Target, GlError> {
    unsafe {
        let texture = gl.create_texture().map_err(GlError::Gl)?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA as i32,
            width,
            height,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        let fbo = gl.create_framebuffer().map_err(GlError::Gl)?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(texture), 0);
        let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        if status != glow::FRAMEBUFFER_COMPLETE {
            return Err(GlError::Gl(format!("incomplete framebuffer: {status:#x}")));
        }
        Ok(Target { fbo, texture })
    }
}
