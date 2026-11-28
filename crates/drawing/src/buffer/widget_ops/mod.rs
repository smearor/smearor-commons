//! The [`DrawControlOps`] implementations for the buffer targets.
//!
//! Empty impls — the trait's default compositions over the
//! primitive ops do all the work.

use crate::ops::DrawControlOps;
use smearor_commons_buffer::BufferViewMut;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;

impl DrawControlOps for BufferViewMut<'_, Rgba> {}

impl DrawControlOps for PixelBuffer<Rgba> {}
