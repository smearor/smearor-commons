//! The [`AlphaPixels`] marker trait — formats whose pixels carry a
//! usable alpha channel, so blending ops may target them.

use crate::formats::Bgra;
use crate::formats::BgraPremultiplied;
use crate::formats::PixelFormat;
use crate::formats::Rgba;
use crate::formats::RgbaPremultiplied;

/// Marks pixel formats with a real alpha channel — the bound for
/// alpha-blending ops. Formats without one ([`Gray`](crate::Gray),
/// [`Rgb565`](crate::formats), [`Rgbx`](crate::Rgbx), ...) cannot
/// implement it, which keeps translucent blends from silently
/// degrading into opaque overwrites at the type level.
///
/// Implementing formats guarantee `read_pixel`/`write_pixel` use the
/// straight-alpha contract — premultiplied formats convert at the
/// pixel boundary, so blending code always thinks in straight alpha.
pub trait AlphaPixels: PixelFormat {}

impl AlphaPixels for Rgba {}
impl AlphaPixels for RgbaPremultiplied {}
impl AlphaPixels for Bgra {}
impl AlphaPixels for BgraPremultiplied {}
