use std::{path::Path, sync::Arc};

use gpui_kit::RenderImage;
use image::{DynamicImage, Frame, ImageDecoder, ImageError, ImageReader, Limits, RgbaImage};
use smallvec::smallvec;

pub(crate) struct Picture {
    pub(crate) image: Arc<RenderImage>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

pub(crate) fn decode(path: &Path) -> Result<Picture, ImageError> {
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
    let mut buffer = decoded.into_rgba8();
    let (width, height) = buffer.dimensions();
    to_bgra(&mut buffer);
    let frames: smallvec::SmallVec<[Frame; 1]> = smallvec![Frame::new(buffer)];
    Ok(Picture {
        image: Arc::new(RenderImage::new(frames)),
        width,
        height,
    })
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

    #[test]
    fn swaps_red_and_blue_without_touching_alpha() {
        let mut image = RgbaImage::from_raw(1, 1, vec![0x12, 0x34, 0x56, 0x78]).unwrap();
        to_bgra(&mut image);
        assert_eq!(image.into_raw(), [0x56, 0x34, 0x12, 0x78]);
    }
}
