use anyhow::Result;
use block2::RcBlock;
use objc2::AnyThread;
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo,
};
use objc2_foundation::{NSError, NSString, NSURL};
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
}
