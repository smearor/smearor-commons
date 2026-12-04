use crate::Bgra;
use crate::BgraPremultiplied;
use crate::BufferError;
use crate::BufferMetadata;
use crate::BufferView;
use crate::BufferViewMut;
use crate::PixelFormat;
use crate::Rgba;
use crate::RgbaPremultiplied;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use std::marker::PhantomData;

/// An owned, packed pixel buffer tagged with its pixel format.
///
/// Owns `width * height * F::BYTES_PER_PIXEL` bytes in row-major
/// order - always packed, never strided. Foreign or padded memory is
/// represented by [`BufferView`]/[`BufferViewMut`] instead.
///
/// The default format is [`Rgba`]; `PixelBuffer` without a parameter
/// is an RGBA buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PixelBuffer<F = Rgba> {
    /// Raw pixel data, `size.x * size.y * bpp` bytes, row-major.
    pixels: Vec<u8>,
    /// Buffer extent in pixels.
    size: Size<u32>,
    /// The pixel format marker.
    format: PhantomData<F>,
    /// Scissor rects pushed via [`PixelBuffer::push_clip`] — copied
    /// into every view [`PixelBuffer::view_mut`] produces so the
    /// raster ops see the effective clip.
    clip_stack: Vec<Rect<Pixels, i32>>,
}

impl<F: PixelFormat> PixelBuffer<F> {
    /// A zeroed buffer of the given extent.
    pub fn new(size: Size<u32>) -> Self {
        Self {
            pixels: vec![0; Self::expected_len(size)],
            clip_stack: Vec::new(),
            size,
            format: PhantomData,
        }
    }

    /// Adopts raw pixel data when its length matches the packed extent.
    pub fn from_raw(size: Size<u32>, pixels: Vec<u8>) -> Result<Self, BufferError> {
        let expected = Self::expected_len(size);
        if pixels.len() != expected {
            return Err(BufferError::LengthMismatch {
                expected,
                actual: pixels.len(),
                width: Pixels::new(size.x),
                height: Pixels::new(size.y),
                bytes_per_pixel: F::BYTES_PER_PIXEL,
            });
        }
        Ok(Self {
            pixels,
            size,
            format: PhantomData,
            clip_stack: Vec::new(),
        })
    }

    /// The packed byte length for `size` in format `F`.
    pub fn expected_len(size: Size<u32>) -> usize {
        size.x as usize * size.y as usize * F::BYTES_PER_PIXEL
    }

    /// The buffer extent in pixels.
    pub const fn size(&self) -> Size<u32> {
        self.size
    }

    /// The buffer width.
    pub fn width(&self) -> Pixels<u32> {
        Pixels::new(self.size.x)
    }

    /// The buffer height.
    pub fn height(&self) -> Pixels<u32> {
        Pixels::new(self.size.y)
    }

    /// The pixel count (`width * height`).
    pub fn area(&self) -> Pixels<u64> {
        Pixels::new(self.size.x as u64 * self.size.y as u64)
    }

    /// The packed pixel bytes.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// The packed pixel bytes, mutably.
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }

    /// Whether every byte is zero - an untouched buffer.
    pub fn is_zero(&self) -> bool {
        self.pixels.iter().all(|&byte| byte == 0)
    }

    /// Pushes `bounds` intersected with the current clip onto the
    /// scissor stack — [`view_mut`](Self::view_mut) carries it into
    /// the raster ops, so subsequent drawing clips to it.
    pub fn push_clip(&mut self, bounds: Rect<Pixels, i32>) {
        let effective = self.clip_bounds().map(|clip| clip.intersection(&bounds).unwrap_or_default()).unwrap_or(bounds);
        self.clip_stack.push(effective);
    }

    /// Pops the top scissor rect; a no-op on an empty stack.
    pub fn pop_clip(&mut self) {
        self.clip_stack.pop();
    }

    /// The effective clip — the top of the scissor stack, `None`
    /// when unclipped.
    pub fn clip_bounds(&self) -> Option<Rect<Pixels, i32>> {
        self.clip_stack.last().copied()
    }

    /// A strided view of this buffer - packed, so `stride` is the row width.
    pub fn view(&self) -> BufferView<'_, F> {
        BufferView {
            data: &self.pixels,
            metadata: BufferMetadata::packed(Pixels::new(self.size.x), Pixels::new(self.size.y), F::BYTES_PER_PIXEL),
            format: PhantomData,
        }
    }

    /// A mutable strided view of this buffer.
    pub fn view_mut(&mut self) -> BufferViewMut<'_, F> {
        BufferViewMut {
            data: &mut self.pixels,
            metadata: BufferMetadata::packed(Pixels::new(self.size.x), Pixels::new(self.size.y), F::BYTES_PER_PIXEL),
            format: PhantomData,
            clip_stack: self.clip_stack.clone(),
        }
    }

    /// A new buffer holding the pixels inside `region`, clipped to this
    /// buffer's extent - the out-of-bounds part of `region` stays
    /// transparent. The output extent is `region.size` clamped at zero,
    /// so a fully outside region yields a transparent buffer of the
    /// requested size.
    pub fn cropped(&self, region: Rect<Pixels, i32>) -> Self {
        let out_size = Size::new(region.size.x.max(0) as u32, region.size.y.max(0) as u32);
        let mut out = PixelBuffer::<F>::new(out_size);
        let bounds = Rect::<Pixels, i32>::from_size(self.size.to_i32().with_unit());
        let Some(visible) = region.intersection(&bounds).filter(|v| v.size.x > 0 && v.size.y > 0) else {
            return out;
        };
        let bpp = F::BYTES_PER_PIXEL;
        let row_len = visible.size.x as usize * bpp;
        let view = self.view();
        for dy in 0..visible.size.y {
            let Some(row) = view.row(Pixels::new((visible.min.y + dy) as u32)) else {
                continue;
            };
            let src = visible.min.x as usize * bpp;
            let dst = ((visible.min.y - region.min.y + dy) as usize * out_size.x as usize + (visible.min.x - region.min.x) as usize) * bpp;
            out.pixels[dst..dst + row_len].copy_from_slice(&row[src..src + row_len]);
        }
        out
    }
}

impl PixelBuffer<Rgba> {
    /// The same pixels in [`Bgra`] order - swaps the `r`/`b` channel
    /// pairs in place and retags the buffer.
    pub fn into_bgra(mut self) -> PixelBuffer<Bgra> {
        swap_first_third_channel(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }

    /// Straight-alpha `RGBA` to premultiplied `BGRA` in one pass - the
    /// memory order `cairo::Format::ARgb32` and
    /// `gdk::MemoryFormat::B8g8r8a8_PREMULTIPLIED` expect on
    /// little-endian. Equivalent to [`PixelBuffer::into_bgra`]
    /// followed by [`PixelBuffer<Bgra>::into_premultiplied`].
    pub fn into_bgra_premultiplied(mut self) -> PixelBuffer<BgraPremultiplied> {
        swap_first_third_channel(&mut self.pixels);
        premultiply_alpha(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }
}

impl PixelBuffer<Bgra> {
    /// The same pixels in [`Rgba`] order - swaps the `b`/`r` channel
    /// pairs in place and retags the buffer.
    pub fn into_rgba(mut self) -> PixelBuffer<Rgba> {
        swap_first_third_channel(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }

    /// The same pixels with premultiplied alpha - the color channels are
    /// multiplied by alpha in place and the buffer is retagged
    /// [`BgraPremultiplied`]. Needed for `cairo::Format::ARgb32` and
    /// `gdk::MemoryFormat::B8g8r8a8_PREMULTIPLIED` interop.
    pub fn into_premultiplied(mut self) -> PixelBuffer<BgraPremultiplied> {
        premultiply_alpha(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }
}

impl PixelBuffer<Rgba> {
    /// The same pixels with premultiplied alpha - the color channels are
    /// multiplied by alpha in place and the buffer is retagged
    /// [`RgbaPremultiplied`]. Needed for
    /// `gdk::MemoryFormat::R8g8b8a8_PREMULTIPLIED` interop.
    pub fn into_premultiplied(mut self) -> PixelBuffer<RgbaPremultiplied> {
        premultiply_alpha(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }
}

impl PixelBuffer<BgraPremultiplied> {
    /// The same pixels with straight alpha - the color channels are
    /// divided by alpha in place (fully transparent pixels are zeroed)
    /// and the buffer is retagged [`Bgra`]. The inverse of
    /// [`PixelBuffer<Bgra>::into_premultiplied`].
    pub fn into_unpremultiplied(mut self) -> PixelBuffer<Bgra> {
        unpremultiply_alpha(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }

    /// The same pixels in [`RgbaPremultiplied`] order - swaps the
    /// `b`/`r` channel pairs in place and retags the buffer; the alpha
    /// semantics stay premultiplied.
    pub fn into_rgba(mut self) -> PixelBuffer<RgbaPremultiplied> {
        swap_first_third_channel(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }
}

impl PixelBuffer<RgbaPremultiplied> {
    /// The same pixels with straight alpha - the color channels are
    /// divided by alpha in place (fully transparent pixels are zeroed)
    /// and the buffer is retagged [`Rgba`]. The inverse of
    /// [`PixelBuffer<Rgba>::into_premultiplied`].
    pub fn into_unpremultiplied(mut self) -> PixelBuffer<Rgba> {
        unpremultiply_alpha(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }

    /// The same pixels in [`BgraPremultiplied`] order - swaps the
    /// `r`/`b` channel pairs in place and retags the buffer; the alpha
    /// semantics stay premultiplied.
    pub fn into_bgra(mut self) -> PixelBuffer<BgraPremultiplied> {
        swap_first_third_channel(&mut self.pixels);
        PixelBuffer {
            pixels: self.pixels,
            clip_stack: self.clip_stack,
            size: self.size,
            format: PhantomData,
        }
    }
}

impl<F: PixelFormat> AsRef<[u8]> for PixelBuffer<F> {
    fn as_ref(&self) -> &[u8] {
        &self.pixels
    }
}

impl<F: PixelFormat> AsMut<[u8]> for PixelBuffer<F> {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }
}

/// Swaps byte `0` and `2` of every 4-byte pixel (`r <-> b`, `a` kept).
fn swap_first_third_channel(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
}

/// Multiplies the color channels (`0..3`) of every 4-byte pixel by its
/// alpha (byte `3`), rounded to the nearest integer.
fn premultiply_alpha(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = pixel[3] as u16;
        for channel in &mut pixel[..3] {
            *channel = ((*channel as u16 * alpha + 127) / 255) as u8;
        }
    }
}

/// Restores straight color channels (`0..3`) from premultiplied pixels,
/// rounded to the nearest integer and clamped to `255`; the color
/// channels of fully transparent pixels are zeroed.
fn unpremultiply_alpha(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = pixel[3] as u16;
        for channel in &mut pixel[..3] {
            *channel = (*channel as u16 * 255 + alpha / 2).checked_div(alpha).map_or(0, |c| c.min(255) as u8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PixelBuffer;
    use crate::Bgra;
    use crate::Rgba;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Rect;
    use smearor_commons_geometry::Size;

    /// `area` counts pixels, not bytes.
    #[test]
    fn area_counts_pixels() {
        let buffer = PixelBuffer::<Rgba>::new(Size::new(4, 3));
        assert_eq!(buffer.area().as_raw(), 12);
    }

    /// `AsRef`/`AsMut` expose the packed bytes.
    #[test]
    fn as_ref_as_mut_expose_bytes() {
        let mut buffer = PixelBuffer::<Rgba>::new(Size::new(1, 1));
        let bytes: &mut [u8] = buffer.as_mut();
        bytes[0] = 42;
        let bytes: &[u8] = buffer.as_ref();
        assert_eq!(bytes, &[42, 0, 0, 0]);
    }

    /// `new` allocates the packed length zeroed.
    #[test]
    fn new_allocates_packed_and_zeroed() {
        let buffer = PixelBuffer::<Rgba>::new(Size::new(4, 3));
        assert_eq!(buffer.pixels().len(), 48);
        assert!(buffer.is_zero());
        assert_eq!(buffer.size(), Size::new(4, 3));
    }

    /// `from_raw` rejects length mismatches.
    #[test]
    fn from_raw_validates_length() {
        assert!(PixelBuffer::<Rgba>::from_raw(Size::new(2, 2), vec![0; 16]).is_ok());
        assert!(PixelBuffer::<Rgba>::from_raw(Size::new(2, 2), vec![0; 15]).is_err());
    }

    /// `cropped` copies the region's pixels; the out-of-bounds part
    /// stays transparent and a fully outside region yields a zeroed
    /// buffer of the requested size.
    #[test]
    fn cropped_copies_and_clips() {
        let pixels: Vec<u8> = (0..64).collect();
        let buffer = PixelBuffer::<Rgba>::from_raw(Size::new(4, 4), pixels).unwrap();

        let out = buffer.cropped(Rect::<Pixels, i32>::from_xywh(1, 1, 2, 2));
        assert_eq!(out.size(), Size::new(2, 2));
        assert_eq!(&out.pixels()[..4], &[20, 21, 22, 23]);
        assert_eq!(&out.pixels()[12..16], &[40, 41, 42, 43]);

        let out = buffer.cropped(Rect::<Pixels, i32>::from_xywh(3, 3, 2, 2));
        assert_eq!(out.size(), Size::new(2, 2));
        assert_eq!(&out.pixels()[..4], &[60, 61, 62, 63]);
        assert!(out.pixels()[4..].iter().all(|&byte| byte == 0));

        let out = buffer.cropped(Rect::<Pixels, i32>::from_xywh(10, 10, 2, 2));
        assert_eq!(out.size(), Size::new(2, 2));
        assert!(out.is_zero());
    }

    /// `into_bgra`/`into_rgba` swap the outer channels and roundtrip.
    #[test]
    fn channel_swap_roundtrips() {
        let pixels = vec![1, 2, 3, 4, 10, 20, 30, 40];
        let rgba = PixelBuffer::<Rgba>::from_raw(Size::new(2, 1), pixels).unwrap();
        let bgra = rgba.into_bgra();
        assert_eq!(bgra.pixels(), &[3, 2, 1, 4, 30, 20, 10, 40]);
        assert_eq!(bgra.into_rgba().pixels(), &[1, 2, 3, 4, 10, 20, 30, 40]);
    }

    /// `into_premultiplied` scales the color channels by alpha.
    #[test]
    fn premultiply_scales_color_channels() {
        let rgba = PixelBuffer::<Rgba>::from_raw(Size::new(2, 1), vec![200, 100, 50, 128, 255, 255, 255, 0]).unwrap();
        let premultiplied = rgba.into_premultiplied();
        // round(c * 128 / 255): 100, 50, 25 - alpha=0 zeroes everything.
        assert_eq!(premultiplied.pixels(), &[100, 50, 25, 128, 0, 0, 0, 0]);
    }

    /// `into_bgra_premultiplied` swaps channel order and scales by
    /// alpha in one pass - identical to `into_bgra` then
    /// `into_premultiplied`.
    #[test]
    fn into_bgra_premultiplied_swaps_and_premultiplies() {
        let rgba = PixelBuffer::<Rgba>::from_raw(Size::new(1, 1), vec![200, 100, 50, 128]).unwrap();
        let chained = rgba.clone().into_bgra().into_premultiplied();
        assert_eq!(rgba.into_bgra_premultiplied(), chained);
    }

    /// `into_unpremultiplied` restores the straight channels.
    #[test]
    fn unpremultiply_restores_color_channels() {
        let pixels = vec![200, 100, 50, 128];
        let premultiplied = PixelBuffer::<Rgba>::from_raw(Size::new(1, 1), pixels.clone()).unwrap().into_premultiplied();
        let straight = premultiplied.into_unpremultiplied();
        for (restored, original) in straight.pixels()[..3].iter().zip(&pixels[..3]) {
            assert!((*restored as i32 - *original as i32).abs() <= 1, "channel should roundtrip within ±1");
        }
        assert_eq!(straight.pixels()[3], 128);
    }

    /// `into_unpremultiplied` zeroes fully transparent pixels.
    #[test]
    fn unpremultiply_zeroes_transparent_pixels() {
        let premultiplied = PixelBuffer::<Rgba>::from_raw(Size::new(1, 1), vec![255, 255, 255, 0])
            .unwrap()
            .into_premultiplied();
        let straight = premultiplied.into_unpremultiplied();
        assert_eq!(straight.pixels(), &[0, 0, 0, 0]);
    }

    /// The premultiplied swizzle keeps alpha semantics and swaps order.
    #[test]
    fn premultiplied_channel_swap() {
        let premultiplied = PixelBuffer::<Rgba>::from_raw(Size::new(1, 1), vec![200, 100, 50, 128])
            .unwrap()
            .into_premultiplied();
        let bgra = premultiplied.into_bgra();
        assert_eq!(bgra.pixels(), &[25, 50, 100, 128]);
        assert_eq!(bgra.into_rgba().pixels(), &[100, 50, 25, 128]);
    }

    /// The full conversion matrix composes from the four primitives.
    #[test]
    fn straight_to_premultiplied_bgra_roundtrips() {
        let pixels = vec![10, 20, 30, 255];
        let rgba = PixelBuffer::<Rgba>::from_raw(Size::new(1, 1), pixels.clone()).unwrap();
        let bgra_premultiplied = rgba.into_bgra().into_premultiplied();
        assert_eq!(bgra_premultiplied.pixels(), &[30, 20, 10, 255]);
        assert_eq!(bgra_premultiplied.into_unpremultiplied().into_rgba().pixels(), &pixels[..]);
    }

    /// `Bgra` is a distinct format at the type level.
    #[test]
    fn bgra_buffer_works() {
        let buffer = PixelBuffer::<Bgra>::new(Size::new(2, 2));
        assert_eq!(buffer.pixels().len(), 16);
    }

    /// Every format marker allocates its own packed size.
    #[test]
    fn formats_allocate_their_packed_size() {
        assert_eq!(PixelBuffer::<crate::Rgb>::new(Size::new(2, 2)).pixels().len(), 12);
        assert_eq!(PixelBuffer::<crate::Bgr>::new(Size::new(2, 2)).pixels().len(), 12);
        assert_eq!(PixelBuffer::<crate::Rgbx>::new(Size::new(2, 2)).pixels().len(), 16);
        assert_eq!(PixelBuffer::<crate::Bgrx>::new(Size::new(2, 2)).pixels().len(), 16);
        assert_eq!(PixelBuffer::<crate::Gray>::new(Size::new(2, 2)).pixels().len(), 4);
        use crate::PixelFormat;
        const {
            assert!(!crate::Rgb::HAS_ALPHA && crate::Rgba::HAS_ALPHA);
        }
    }
}
