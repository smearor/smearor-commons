//! The [`DrawControlOps`] implementations for the buffer targets.
//!
//! Empty impls — the trait's default compositions over the
//! primitive ops do all the work.

use crate::ops::DrawControlOps;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelBuffer;

impl<F: AlphaPixels> DrawControlOps for BufferViewMut<'_, F> {}

impl<F: AlphaPixels> DrawControlOps for PixelBuffer<F> {}
