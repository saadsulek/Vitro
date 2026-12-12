use anyhow::{Context, Result};
use objc2::MainThreadMarker;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSArray, NSString, NSURL};
use objc2_quick_look_ui::QLPreviewPanel;
use std::path::Path;
use std::process::Command;

/// Open a file or directory using macOS's registered default application via `NSWorkspace`.
pub fn open_in_default_app(path: &Path) -> bool {
    let ns_path = NSString::from_str(&path.to_string_lossy());
    let url = NSURL::fileURLWithPath(&ns_path);
    NSWorkspace::sharedWorkspace().openURL(&url)
}

/// Reveal and select `path` in macOS Finder via `NSWorkspace::activateFileViewerSelectingURLs`.
pub fn reveal_in_finder(path: &Path) {
    let ns_path = NSString::from_str(&path.to_string_lossy());
    let url = NSURL::fileURLWithPath(&ns_path);
    let urls = NSArray::from_retained_slice(&[url]);
    NSWorkspace::sharedWorkspace().activateFileViewerSelectingURLs(&urls);
}

/// Returns whether a shared native `QLPreviewPanel` instance currently exists in this process.
pub fn quick_look_panel_exists() -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    unsafe { QLPreviewPanel::sharedPreviewPanelExists(mtm) }
}

/// Universal Quick Look preview fallback (Keynote, Pages, RAW photos, PSD, USDZ, or Spacebar zoom).
/// Uses native `QLPreviewPanel` when already active, or spawns macOS's native QuickLook sheet (`qlmanage -p`).
pub fn open_quick_look(path: &Path) -> Result<()> {
    Command::new("/usr/bin/qlmanage")
        .arg("-p")
        .arg(path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .with_context(|| format!("failed to launch macOS Quick Look for {}", path.display()))?;
    Ok(())
}
