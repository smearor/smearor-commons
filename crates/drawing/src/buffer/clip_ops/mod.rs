//! [`ClipOps`](crate::ops::ClipOps) implementations for the raster
//! backends — an integer scissor stack living on
//! [`BufferViewMut`]/[`PixelBuffer`] (the stack travels inside the
//! view, `view_mut()` copies it along).

mod buffer_view_mut;
mod pixel_buffer;
