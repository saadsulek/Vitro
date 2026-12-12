use crate::{PreviewBitmap, rgba_to_bgra_in_place};
use anyhow::{Context, Result};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ImagePreview {
    pub original_width: u32,
    pub original_height: u32,
    pub color_model: String,
    pub bitmap: PreviewBitmap,
}

/// Decode an image and cap preview dimensions to `max_edge` px (BGRA8 premultiplied).
pub fn load_image_preview(path: &Path, max_edge: u32) -> Result<ImagePreview> {
    let reader = image::ImageReader::open(path)
        .with_context(|| format!("failed to open image {}", path.display()))?
        .with_guessed_format()
        .with_context(|| format!("failed to detect image format for {}", path.display()))?;

    let img = reader
        .decode()
        .with_context(|| format!("failed to decode image {}", path.display()))?;

    let original_width = img.width();
    let original_height = img.height();
    let color_model = format!("{:?}", img.color());

    let display = if original_width > max_edge || original_height > max_edge {
        img.thumbnail(max_edge, max_edge)
    } else {
        img
    };

    let rgba = display.to_rgba8();
    let (width, height) = rgba.dimensions();
    let mut bgra = rgba.into_raw();
    rgba_to_bgra_in_place(&mut bgra);

    Ok(ImagePreview {
        original_width,
        original_height,
        color_model,
        bitmap: PreviewBitmap {
            width,
            height,
            bgra,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use tempfile::NamedTempFile;

    #[test]
    fn decodes_and_downsamples_png_to_bgra() {
        let tmp = NamedTempFile::with_suffix(".png").unwrap();
        let img = RgbaImage::from_pixel(64, 32, Rgba([200, 100, 50, 255]));
        img.save(tmp.path()).unwrap();

        let preview = load_image_preview(tmp.path(), 32).expect("load png");
        assert_eq!(preview.original_width, 64);
        assert_eq!(preview.original_height, 32);
        assert_eq!(preview.bitmap.width, 32);
        assert_eq!(preview.bitmap.height, 16);
        // Verify RGBA -> BGRA swap
        assert_eq!(preview.bitmap.bgra[0], 50);
        assert_eq!(preview.bitmap.bgra[1], 100);
        assert_eq!(preview.bitmap.bgra[2], 200);
    }
}
