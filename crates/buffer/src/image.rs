//! `PixelBuffer` ⇄ `image`-crate bridge behind the `image` feature:
//! decode an image file into a packed straight-alpha `RGBA` buffer
//! and cover-resize with the crate's filter implementations.

use crate::BufferError;
use crate::PixelBuffer;
use crate::PixelFormat;
use crate::Rgba;
use smearor_commons_geometry::Size;
use std::path::Path;

impl PixelBuffer<Rgba> {
    /// Decodes `path` into a packed straight-alpha `RGBA` buffer -
    /// the format is guessed from the file contents.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, BufferError> {
        let decoded = ::image::ImageReader::open(path)
            .map_err(::image::ImageError::IoError)?
            .with_guessed_format()
            .map_err(::image::ImageError::IoError)?
            .decode()?
            .to_rgba8();
        Self::from_raw(Size::new(decoded.width(), decoded.height()), decoded.into_raw())
    }

    /// Decodes `path` cover-scaled to `size` - [`PixelBuffer::load`]
    /// followed by [`PixelBuffer::resized_to_fill`], with a
    /// header-only [`PixelBuffer::probe_extent`] up front so
    /// unreadable or degenerate files bail before the decode work
    /// starts. The canonical "give me this image at this size" path
    /// for thumbnails, previews and textures.
    pub fn load_cover(path: impl AsRef<Path>, size: Size<u32>, filter: ::image::imageops::FilterType) -> Result<Self, BufferError> {
        if Self::probe_extent(path.as_ref()).is_none_or(|natural| natural.x == 0 || natural.y == 0) {
            return Err(BufferError::Decode(::image::ImageError::IoError(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "image header unreadable",
            ))));
        }
        Ok(Self::load(path)?.resized_to_fill(size, filter))
    }

    /// Cover-resized copy at `size`: scales until the buffer blankets
    /// the target in both dimensions, then crops the overlap away.
    pub fn resized_to_fill(&self, size: Size<u32>, filter: ::image::imageops::FilterType) -> Self {
        let source = ::image::RgbaImage::from_raw(self.size().x, self.size().y, self.pixels().to_vec()).expect("packed buffer matches its extent");
        let resized = ::image::DynamicImage::from(source).resize_to_fill(size.x, size.y, filter).to_rgba8();
        Self::from_raw(size, resized.into_raw()).expect("resized buffer is packed by construction")
    }
}

impl<F: PixelFormat> PixelBuffer<F> {
    /// The pixel extent `path` decodes to - a header-only probe that
    /// never touches pixel data. `None` when the header can't be
    /// read or parsed: the cheap pre-check before committing to a
    /// decode.
    pub fn probe_extent(path: impl AsRef<Path>) -> Option<Size<u32>> {
        imagesize::size(path).ok().map(|size| Size::new(size.width as u32, size.height as u32))
    }
}

impl PixelBuffer<Rgba> {
    /// Encodes the buffer as PNG bytes - the canonical "frame to
    /// file" path for screenshots, previews and test artefacts.
    pub fn to_png_bytes(&self) -> Result<Vec<u8>, BufferError> {
        let size = self.size();
        let image = ::image::RgbaImage::from_raw(size.x, size.y, self.pixels().to_vec()).expect("packed buffer matches its extent");
        let mut bytes = std::io::Cursor::new(Vec::new());
        ::image::DynamicImage::ImageRgba8(image)
            .write_to(&mut bytes, ::image::ImageFormat::Png)
            .map_err(BufferError::Encode)?;
        Ok(bytes.into_inner())
    }

    /// Writes the buffer to `path` as PNG - `to_png_bytes` followed
    /// by the file write.
    pub fn save_png(&self, path: impl AsRef<Path>) -> Result<(), BufferError> {
        Ok(std::fs::write(path, self.to_png_bytes()?)?)
    }
}
