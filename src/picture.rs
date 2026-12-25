use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use gpui_kit::{App, Asset, RenderImage};
use image::{DynamicImage, Frame, ImageDecoder, ImageError, ImageReader, Limits, RgbaImage};
use smallvec::smallvec;

pub(crate) struct Picture {
    pub(crate) image: Arc<RenderImage>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Picture {
    /// Rotate 90° clockwise, returning a new picture.
    pub(crate) fn rotate_cw(&self) -> Picture {
        from_rgba(image::imageops::rotate90(&self.rgba()))
    }

    /// Write the current pixels back to `path`, re-encoding for its extension.
    pub(crate) fn save(&self, path: &Path) -> Result<(), ImageError> {
        DynamicImage::ImageRgba8(self.rgba()).save(path)
    }

    /// Rebuild the RGBA buffer the decoder produced; GPUI holds it as BGRA.
    fn rgba(&self) -> RgbaImage {
        let mut buffer = self
            .image
            .as_bytes(0)
            .expect("decoded pictures always have one frame")
            .to_vec();
        for pixel in buffer.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        RgbaImage::from_raw(self.width, self.height, buffer)
            .expect("the frame buffer matches the decoded dimensions")
    }
}

pub(crate) fn decode(path: &Path) -> Result<Picture, ImageError> {
    Ok(from_rgba(read_image(path)?.into_rgba8()))
}

/// Cache only the small preview, with the same orientation and limits as the viewer.
pub(crate) struct Thumbnail;

impl Asset for Thumbnail {
    type Source = PathBuf;
    type Output = Option<Arc<RenderImage>>;

    fn load(path: PathBuf, _: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        async move {
            let decoded = read_image(&path).ok()?;
            Some(from_rgba(decoded.thumbnail(144, 108).into_rgba8()).image)
        }
    }
}

fn read_image(path: &Path) -> Result<DynamicImage, ImageError> {
    let mut reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits.clone());
    let mut decoder = reader.into_decoder()?;
    let (width, height) = decoder.dimensions();
    limits.reserve(
        decoder
            .total_bytes()
            .max(u64::from(width) * u64::from(height) * 4),
    )?;
    decoder.set_limits(limits)?;
    let orientation = decoder.orientation()?;
    let mut decoded = DynamicImage::from_decoder(decoder)?;
    decoded.apply_orientation(orientation);
    Ok(decoded)
}

fn from_rgba(mut buffer: RgbaImage) -> Picture {
    let (width, height) = buffer.dimensions();
    to_bgra(&mut buffer);
    let frames: smallvec::SmallVec<[Frame; 1]> = smallvec![Frame::new(buffer)];
    Picture {
        image: Arc::new(RenderImage::new(frames)),
        width,
        height,
    }
}

fn to_bgra(buffer: &mut RgbaImage) {
    // GPUI uses BGRA bytes for its color texture atlas.
    for pixel in buffer.pixels_mut() {
        pixel.0.swap(0, 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn swaps_red_and_blue_without_touching_alpha() {
        let mut image = RgbaImage::from_raw(1, 1, vec![0x12, 0x34, 0x56, 0x78]).unwrap();
        to_bgra(&mut image);
        assert_eq!(image.into_raw(), [0x56, 0x34, 0x12, 0x78]);
    }

    #[::core::prelude::v1::test]
    fn rotation_swaps_dimensions_and_moves_the_top_row_to_the_right_edge() {
        // Two pixels wide, one tall: [red, blue] becomes a column with red on top.
        let source = RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 255]).unwrap();
        let picture = from_rgba(source);
        assert_eq!((picture.width, picture.height), (2, 1));

        let rotated = picture.rotate_cw();
        assert_eq!((rotated.width, rotated.height), (1, 2));
        assert_eq!(
            rotated.rgba().into_raw(),
            vec![255, 0, 0, 255, 0, 0, 255, 255]
        );
    }
}
