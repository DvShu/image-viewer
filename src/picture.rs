use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use gpui_kit::{App, Asset, RenderImage};
use image::{DynamicImage, Frame, ImageDecoder, ImageError, ImageReader, Limits, RgbaImage};
use smallvec::smallvec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FileStamp {
    pub(crate) bytes: u64,
    modified: SystemTime,
}

impl FileStamp {
    pub(crate) fn read(path: &Path) -> Option<Self> {
        let metadata = path.metadata().ok()?;
        Some(Self {
            bytes: metadata.len(),
            modified: metadata.modified().ok()?,
        })
    }
}

pub(crate) struct Picture {
    pub(crate) image: Arc<RenderImage>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Picture {
    /// GPUI displays raster images without a rotation transform. Build a temporary
    /// preview directly from the borrowed BGRA pixels, keeping the source intact.
    pub(crate) fn rotated_preview(&self, turns: u8) -> Option<Picture> {
        let bytes = self
            .image
            .as_bytes(0)
            .expect("a decoded picture has a frame");
        let pixels =
            image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(self.width, self.height, bytes)
                .expect("the frame buffer matches the decoded dimensions");
        let rotated = match turns % 4 {
            1 => image::imageops::rotate90(&pixels),
            2 => image::imageops::rotate180(&pixels),
            3 => image::imageops::rotate270(&pixels),
            _ => return None,
        };
        Some(from_bgra(rotated))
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
    to_bgra(&mut buffer);
    from_bgra(buffer)
}

fn from_bgra(buffer: RgbaImage) -> Picture {
    let (width, height) = buffer.dimensions();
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

    #[test]
    fn rotation_only_rearranges_preview_pixels() {
        // Three distinct BGRA pixels, including partial transparency.
        let a = [42, 10, 32, 0];
        let b = [85, 21, 56, 128];
        let c = [90, 88, 65, 255];
        let original = [a, b, c].concat();
        let picture = from_bgra(RgbaImage::from_raw(3, 1, original.clone()).unwrap());

        for (turns, size, expected) in [
            (1, (1, 3), [a, b, c]),
            (2, (3, 1), [c, b, a]),
            (3, (1, 3), [c, b, a]),
        ] {
            let preview = picture.rotated_preview(turns).unwrap();
            assert_eq!((preview.width, preview.height), size);
            assert_eq!(preview.image.as_bytes(0).unwrap(), expected.concat());
            assert_eq!((picture.width, picture.height), (3, 1));
            assert_eq!(picture.image.as_bytes(0).unwrap(), original);
        }
        assert!(picture.rotated_preview(0).is_none());
        assert!(picture.rotated_preview(4).is_none());
    }

    #[test]
    fn preview_rotation_leaves_the_file_unchanged_and_uses_fresh_edits() {
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("画图 test {}-{nonce}.bmp", std::process::id()));
        let mut pixels = RgbaImage::new(3, 2);
        pixels.save(&path).unwrap();
        let before = FileStamp::read(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let source = decode(&path).unwrap();
        let preview = source.rotated_preview(1).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(FileStamp::read(&path), Some(before));

        // Simulate a same-size edit made by Paint.
        pixels.put_pixel(0, 1, image::Rgba([5, 10, 15, 255]));
        pixels.save(&path).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(before.modified + std::time::Duration::from_secs(5))
            .unwrap();
        let edited = FileStamp::read(&path).unwrap();
        assert_eq!(edited.bytes, before.bytes);
        assert_ne!(edited, before);
        let refreshed = decode(&path).unwrap().rotated_preview(1).unwrap();
        assert_ne!(refreshed.image.as_bytes(0), preview.image.as_bytes(0));
        assert_eq!((refreshed.width, refreshed.height), (2, 3));
        assert_eq!(FileStamp::read(&path), Some(edited));
        std::fs::remove_file(path).unwrap();
    }
}
