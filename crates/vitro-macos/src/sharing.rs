use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString, NSSharingServicePicker, NSView};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSRectEdge, NSSize, NSString, NSURL};
use std::ffi::c_void;
use std::path::{Path, PathBuf};

/// Show the native macOS `NSSharingServicePicker` anchored at `(x, y)` inside the GPUI `NSView`.
///
/// # Safety
/// Must be called on the main thread with a valid `NSView*`.
pub unsafe fn show_share_sheet(ns_view_ptr: *mut c_void, path: &Path, x: f64, y: f64) -> bool {
    if ns_view_ptr.is_null() {
        return false;
    }
    let view: &NSView = unsafe { &*(ns_view_ptr as *const NSView) };
    let ns_path = NSString::from_str(&path.to_string_lossy());
    let url = NSURL::fileURLWithPath(&ns_path);
    let items: Retained<NSArray<AnyObject>> = unsafe {
        let raw_items = NSArray::from_retained_slice(&[url]);
        Retained::cast_unchecked(raw_items)
    };

    let picker = unsafe {
        NSSharingServicePicker::initWithItems(NSSharingServicePicker::alloc(), &items)
    };
    let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(1.0, 1.0));
    picker.showRelativeToRect_ofView_preferredEdge(rect, view, NSRectEdge::NSMinYEdge);
    true
}

/// Copy plain UTF-8 text (e.g. file path) to the macOS general `NSPasteboard`.
pub fn copy_text_to_pasteboard(text: &str) -> bool {
    let pb = NSPasteboard::generalPasteboard();
    pb.clearContents();
    let ns_text = NSString::from_str(text);
    unsafe { pb.setString_forType(&ns_text, NSPasteboardTypeString) }
}

/// Write file URLs to `NSPasteboard` so `Cmd+C` in Vitro pastes seamlessly into Apple Finder.
pub fn copy_files_to_pasteboard(paths: &[PathBuf]) -> bool {
    if paths.is_empty() {
        return false;
    }
    let pb = NSPasteboard::generalPasteboard();
    pb.clearContents();
    let urls: Vec<Retained<NSURL>> = paths
        .iter()
        .map(|p| {
            let s = NSString::from_str(&p.to_string_lossy());
            NSURL::fileURLWithPath(&s)
        })
        .collect();
    let writers: Vec<Retained<ProtocolObject<dyn objc2_app_kit::NSPasteboardWriting>>> = urls
        .into_iter()
        .map(ProtocolObject::from_retained)
        .collect();
    let array = NSArray::from_retained_slice(&writers);
    pb.writeObjects(&array)
}

/// Read file URLs currently on the macOS `NSPasteboard` (e.g. copied from Finder or Vitro).
pub fn read_files_from_pasteboard() -> Vec<PathBuf> {
    let pb = NSPasteboard::generalPasteboard();
    let Some(items) = pb.pasteboardItems() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let file_url_type = NSString::from_str("public.file-url");
    for idx in 0..items.count() {
        let item = items.objectAtIndex(idx);
        if let Some(url_str) = item.stringForType(&file_url_type)
            && let Some(url) = NSURL::URLWithString(&url_str)
            && let Some(path) = url.path()
        {
            out.push(PathBuf::from(path.to_string()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasteboard_text_copy_succeeds() {
        assert!(copy_text_to_pasteboard("/Users/saadsulek/Documents"));
    }
}
