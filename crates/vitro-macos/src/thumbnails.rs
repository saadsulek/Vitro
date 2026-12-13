use anyhow::Result;
use block2::RcBlock;
use objc2::AnyThread;
use objc2_app_kit::{NSImage, NSWorkspace};
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo,
};
use objc2_foundation::{NSError, NSPoint, NSRect, NSSize, NSString, NSURL};
use objc2_quick_look_thumbnailing::{
    QLThumbnailGenerationRequest, QLThumbnailGenerationRequestRepresentationTypes,
    QLThumbnailGenerator, QLThumbnailRepresentation,
};
use std::ffi::c_void;
use std::path::Path;
use std::ptr::NonNull;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Decoded thumbnail bitmap in BGRA8 premultiplied pixel order (native to GPUI `RenderImage`).
#[derive(Debug, Clone)]
pub struct ThumbnailBitmap {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

impl ThumbnailBitmap {
    pub fn byte_len(&self) -> usize {
        self.bgra.len()
    }
}

/// Convert a macOS `CGImage` into a premultiplied BGRA8 buffer aspect-fitted inside `target_size × target_size`.
pub(crate) fn cgimage_to_bgra_sized(image: &CGImage, target_size: u32) -> Option<ThumbnailBitmap> {
    let dim = target_size.clamp(16, 256) as usize;
    let src_w = CGImage::width(Some(image)).max(1) as f64;
    let src_h = CGImage::height(Some(image)).max(1) as f64;
    let scale = (dim as f64 / src_w).min(dim as f64 / src_h);
    let draw_w = (src_w * scale).max(1.0);
    let draw_h = (src_h * scale).max(1.0);
    let draw_x = ((dim as f64) - draw_w) * 0.5;
    let draw_y = ((dim as f64) - draw_h) * 0.5;

    let bytes_per_row = dim.checked_mul(4)?;
    let mut bgra = vec![0u8; bytes_per_row.checked_mul(dim)?];
    let color_space = CGColorSpace::new_device_rgb()?;

    let bitmap_info =
        CGImageByteOrderInfo::Order32Little.0 | CGImageAlphaInfo::PremultipliedFirst.0;

    let ctx = unsafe {
        CGBitmapContextCreate(
            bgra.as_mut_ptr() as *mut c_void,
            dim,
            dim,
            8,
            bytes_per_row,
            Some(&color_space),
            bitmap_info,
        )
    }?;

    let rect = CGRect::new(
        CGPoint::new(draw_x as CGFloat, draw_y as CGFloat),
        CGSize::new(draw_w as CGFloat, draw_h as CGFloat),
    );
    CGContext::draw_image(Some(&ctx), rect, Some(image));

    Some(ThumbnailBitmap {
        width: dim as u32,
        height: dim as u32,
        bgra,
    })
}

/// Decode a custom user image file (`.png`, `.jpg`, `.heic`, `.webp`, `.gif`, `.tiff`, `.icns`, `.pdf`)
/// via native AppKit `NSImage` into an aspect-fit `pixel_size × pixel_size` BGRA8 bitmap.
pub fn load_custom_icon_bitmap(path: &Path, pixel_size: u32) -> Option<ThumbnailBitmap> {
    let dim = pixel_size.clamp(16, 256);
    let ns_path = NSString::from_str(&path.to_string_lossy());
    let ns_image = NSImage::initWithContentsOfFile(NSImage::alloc(), &ns_path)?;
    let pt_size = NSSize::new(dim as f64, dim as f64);
    let mut proposed = NSRect::new(NSPoint::new(0.0, 0.0), pt_size);
    let cg_img =
        unsafe { ns_image.CGImageForProposedRect_context_hints(&mut proposed, None, None) }?;
    cgimage_to_bgra_sized(&cg_img, dim)
}

/// Fetch the native macOS Finder icon for `path` via `NSWorkspace::iconForFile` and rasterize it
/// to a compact premultiplied BGRA8 bitmap (`pixel_size × pixel_size`).
pub fn native_file_icon_for_path(path: &Path, pixel_size: u32) -> Option<ThumbnailBitmap> {
    let dim = pixel_size.clamp(16, 256);
    let ns_path = NSString::from_str(&path.to_string_lossy());
    let ws = NSWorkspace::sharedWorkspace();
    let ns_image = ws.iconForFile(&ns_path);
    let pt_size = NSSize::new(dim as f64, dim as f64);
    ns_image.setSize(pt_size);
    let mut proposed = NSRect::new(NSPoint::new(0.0, 0.0), pt_size);
    let cg_img = unsafe { ns_image.CGImageForProposedRect_context_hints(&mut proposed, None, None) }?;
    cgimage_to_bgra_sized(&cg_img, dim)
}

/// Convert a macOS `CGImage` into a premultiplied BGRA8 byte buffer without intermediate PNG encode.
pub(crate) fn cgimage_to_bgra(image: &CGImage) -> Option<ThumbnailBitmap> {
    let width = CGImage::width(Some(image));
    let height = CGImage::height(Some(image));
    if width == 0 || height == 0 || width > 2048 || height > 2048 {
        return None;
    }

    let bytes_per_row = width.checked_mul(4)?;
    let mut bgra = vec![0u8; bytes_per_row.checked_mul(height)?];
    let color_space = CGColorSpace::new_device_rgb()?;

    // kCGBitmapByteOrder32Little | kCGImageAlphaPremultipliedFirst => B, G, R, A in memory on LE arm64/x86_64.
    let bitmap_info =
        CGImageByteOrderInfo::Order32Little.0 | CGImageAlphaInfo::PremultipliedFirst.0;

    let ctx = unsafe {
        CGBitmapContextCreate(
            bgra.as_mut_ptr() as *mut c_void,
            width,
            height,
            8,
            bytes_per_row,
            Some(&color_space),
            bitmap_info,
        )
    }?;

    let rect = CGRect::new(
        CGPoint::new(0.0, 0.0),
        CGSize::new(width as CGFloat, height as CGFloat),
    );
    CGContext::draw_image(Some(&ctx), rect, Some(image));

    Some(ThumbnailBitmap {
        width: width as u32,
        height: height as u32,
        bgra,
    })
}

/// Generate a native macOS QuickLook thumbnail via `QLThumbnailGenerator`, waiting up to `timeout`.
/// Cancels the underlying `QLThumbnailGenerationRequest` automatically if the timeout expires.
pub fn generate_thumbnail_sync(
    path: &Path,
    point_size: f64,
    scale: f64,
    timeout: Duration,
) -> Result<ThumbnailBitmap> {
    let path_str = path.to_string_lossy();
    let ns_path = NSString::from_str(&path_str);
    let url = NSURL::fileURLWithPath(&ns_path);

    let size = CGSize::new(point_size, point_size);
    let req = unsafe {
        QLThumbnailGenerationRequest::initWithFileAtURL_size_scale_representationTypes(
            QLThumbnailGenerationRequest::alloc(),
            &url,
            size,
            scale,
            QLThumbnailGenerationRequestRepresentationTypes::All,
        )
    };

    type ThumbSlot = Arc<(Mutex<Option<Result<ThumbnailBitmap, String>>>, Condvar)>;
    let state: ThumbSlot = Arc::new((Mutex::new(None), Condvar::new()));
    let state_cb = Arc::clone(&state);

    let handler = RcBlock::new(
        move |rep_ptr: *mut QLThumbnailRepresentation, err_ptr: *mut NSError| {
            let outcome = if !rep_ptr.is_null() {
                let rep = unsafe { &*rep_ptr };
                let cg_img = unsafe { rep.CGImage() };
                cgimage_to_bgra(&cg_img).ok_or_else(|| "empty CGImage".to_string())
            } else if !err_ptr.is_null() {
                let err = unsafe { &*err_ptr };
                Err(err.localizedDescription().to_string())
            } else {
                Err("QuickLook returned nil thumbnail".to_string())
            };

            let (lock, cvar) = &*state_cb;
            if let Ok(mut guard) = lock.lock() {
                *guard = Some(outcome);
                cvar.notify_one();
            }
        },
    );

    let generator = unsafe { QLThumbnailGenerator::sharedGenerator() };
    unsafe {
        generator.generateBestRepresentationForRequest_completionHandler(&req, &handler);
    }

    let (lock, cvar) = &*state;
    let mut guard = lock.lock().map_err(|_| anyhow::anyhow!("mutex poisoned"))?;
    let wait_res = cvar
        .wait_timeout_while(guard, timeout, |slot| slot.is_none())
        .map_err(|_| anyhow::anyhow!("condvar wait failed"))?;
    guard = wait_res.0;

    match guard.take() {
        Some(Ok(bmp)) => Ok(bmp),
        Some(Err(msg)) => anyhow::bail!("QLThumbnailGenerator error: {msg}"),
        None => {
            unsafe {
                generator.cancelRequest(&req);
            }
            anyhow::bail!("QLThumbnailGenerator timed out for {}", path.display())
        }
    }
}

/// Silence unused import if NonNull isn't needed externally.
#[allow(dead_code)]
fn _keep_nonnull(_: Option<NonNull<c_void>>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn generates_real_macos_quicklook_thumbnail() {
        let dir = TempDir::new().expect("temp dir");
        let file = dir.path().join("hello.txt");
        fs::write(&file, "Vitro QuickLook thumbnail verification").expect("write txt");

        // Request an icon/thumbnail from macOS QLThumbnailGenerator.
        let res = generate_thumbnail_sync(&file, 128.0, 2.0, Duration::from_secs(5));
        let bmp = res.expect("QLThumbnailGenerator should produce a bitmap");
        assert!(bmp.width > 0 && bmp.height > 0);
        assert_eq!(bmp.bgra.len(), (bmp.width as usize) * (bmp.height as usize) * 4);
    }

    #[test]
    fn loads_native_macos_finder_file_icon() {
        let dir = TempDir::new().expect("temp dir");
        let py_file = dir.path().join("script.py");
        fs::write(&py_file, "print('hello')\n").expect("write py");

        let icon = native_file_icon_for_path(&py_file, 64).expect("Finder icon for .py");
        assert_eq!(icon.width, 64);
        assert_eq!(icon.height, 64);
        assert!(icon.bgra.iter().any(|&b| b > 0), "icon bitmap must be non-empty");
    }
}
