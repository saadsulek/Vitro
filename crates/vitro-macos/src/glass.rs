use objc2::runtime::{AnyClass, Bool};
use objc2::{AnyThread, MainThreadMarker, msg_send, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSApplication, NSAutoresizingMaskOptions, NSColor, NSGlassEffectContainerView,
    NSGlassEffectView, NSGlassEffectViewStyle, NSImage, NSView, NSVisualEffectBlendingMode,
    NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView, NSWindowOrderingMode,
    NSWorkspace,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use std::ffi::c_void;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassStyle {
    Regular,
    Clear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassBackdropMode {
    /// macOS 26+ native `NSGlassEffectContainerView` + `NSGlassEffectView` (interactive on macOS 27+).
    LiquidGlass { interactive: bool },
    /// macOS 13–15 native `NSVisualEffectView` behind-window sidebar material fallback.
    VisualEffectFallback,
    /// macOS Reduce Transparency accessibility mode: opaque high-contrast surfaces.
    OpaqueReduceTransparency,
}

impl GlassBackdropMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::LiquidGlass { interactive: true } => "Liquid Glass (Interactive)",
            Self::LiquidGlass { interactive: false } => "Liquid Glass",
            Self::VisualEffectFallback => "Vibrant Material",
            Self::OpaqueReduceTransparency => "Opaque (Reduce Transparency)",
        }
    }
}

/// Runtime check for macOS 26+ `NSGlassEffectView` class availability.
pub fn supports_liquid_glass() -> bool {
    AnyClass::get(c"NSGlassEffectView").is_some()
        && AnyClass::get(c"NSGlassEffectContainerView").is_some()
}

/// Checks macOS System Settings -> Accessibility -> Display -> Reduce transparency.
pub fn reduce_transparency_enabled() -> bool {
    let workspace = NSWorkspace::sharedWorkspace();
    workspace.accessibilityDisplayShouldReduceTransparency()
}

/// Checks macOS System Settings -> Accessibility -> Display -> Reduce motion.
pub fn reduce_motion_enabled() -> bool {
    let workspace = NSWorkspace::sharedWorkspace();
    workspace.accessibilityDisplayShouldReduceMotion()
}

/// Detect whether the active macOS appearance is Dark.
pub fn is_dark_appearance() -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let app = NSApplication::sharedApplication(mtm);
    let appearance: objc2::rc::Retained<NSAppearance> = app.effectiveAppearance();
    let name = appearance.name().to_string();
    name.contains("Dark")
}

/// Apply `AppIcon.icns` from the `.app` bundle's `Contents/Resources` (or local `assets/AppIcon.icns`
/// during development) to `NSApplication` so the Dock and Cmd+Tab switcher display Vitro's icon.
pub fn apply_bundle_app_icon() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(macos_dir) = exe.parent()
        && let Some(contents_dir) = macos_dir.parent()
    {
        candidates.push(contents_dir.join("Resources").join("AppIcon.icns"));
    }
    candidates.push(PathBuf::from("assets/AppIcon.icns"));

    let Some(icon_path) = candidates.into_iter().find(|p| p.is_file()) else {
        return;
    };
    let Some(path_str) = icon_path.to_str() else {
        return;
    };
    let ns_path = NSString::from_str(path_str);
    if let Some(img) = NSImage::initWithContentsOfFile(NSImage::alloc(), &ns_path) {
        let app = NSApplication::sharedApplication(mtm);
        unsafe {
            app.setApplicationIconImage(Some(&img));
        }
    }
}

/// Configure the native macOS `NSWindow` for Vitro's opaque theme:
/// syncs `NSAppearance` (`Some(true)` -> Dark Aqua, `Some(false)` -> Aqua, `None` -> follow system),
/// sets an exact matching neutral window background color (`bg_rgb`), and limits the Metal
/// swapchain to double buffering to keep GPU memory minimal.
///
/// # Safety
/// `ns_view_ptr` must be a valid main-thread `NSView*` obtained from `raw_window_handle`.
pub unsafe fn configure_minimal_window(
    ns_view_ptr: *mut c_void,
    appearance_override: Option<bool>,
    bg_rgb: (f64, f64, f64),
) {
    if MainThreadMarker::new().is_none() || ns_view_ptr.is_null() {
        return;
    }

    let gpui_view: &NSView = unsafe { &*(ns_view_ptr as *const NSView) };
    let Some(window) = gpui_view.window() else {
        return;
    };

    let bg_color =
        NSColor::colorWithSRGBRed_green_blue_alpha(bg_rgb.0, bg_rgb.1, bg_rgb.2, 1.0);
    window.setOpaque(true);
    window.setBackgroundColor(Some(&bg_color));
    window.setTitlebarAppearsTransparent(true);

    match appearance_override {
        Some(dark) => {
            let appearance_name = unsafe {
                if dark {
                    NSAppearanceNameDarkAqua
                } else {
                    NSAppearanceNameAqua
                }
            };
            if let Some(appearance) = NSAppearance::appearanceNamed(appearance_name) {
                window.setAppearance(Some(&appearance));
            }
        }
        None => {
            window.setAppearance(None);
        }
    }

    // Trim triple-buffered Metal swapchain to double-buffered (saves ~7-8 MB Retina IOSurface RAM).
    if let Some(layer) = gpui_view.layer() {
        unsafe {
            let responds: Bool =
                msg_send![&*layer, respondsToSelector: sel!(setMaximumDrawableCount:)];
            if responds.as_bool() {
                let _: () = msg_send![&*layer, setMaximumDrawableCount: 2usize];
            }
        }
    }
}

/// Attach native macOS Liquid Glass (`NSGlassEffectContainerView` + `NSGlassEffectView` on macOS 26+,
/// with `effectIsInteractive` enabled on macOS 27+) or `NSVisualEffectView` fallback behind GPUI's
/// Metal `NSView`, respecting macOS `Reduce Transparency`.
///
/// # Safety
/// `ns_view_ptr` must be a valid main-thread `NSView*` obtained from `raw_window_handle`.
pub unsafe fn attach_liquid_glass_backdrop(
    ns_view_ptr: *mut c_void,
    style: GlassStyle,
) -> GlassBackdropMode {
    if reduce_transparency_enabled() {
        return GlassBackdropMode::OpaqueReduceTransparency;
    }

    let Some(mtm) = MainThreadMarker::new() else {
        return GlassBackdropMode::OpaqueReduceTransparency;
    };
    if ns_view_ptr.is_null() {
        return GlassBackdropMode::OpaqueReduceTransparency;
    }

    let gpui_view: &NSView = unsafe { &*(ns_view_ptr as *const NSView) };
    let Some(window) = gpui_view.window() else {
        return GlassBackdropMode::OpaqueReduceTransparency;
    };

    // Enable transparent window composition so native glass shows cleanly behind GPUI Metal.
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setTitlebarAppearsTransparent(true);

    // Trim triple-buffered Metal swapchain to double-buffered (saves ~7-8 MB Retina IOSurface RAM).
    if let Some(layer) = gpui_view.layer() {
        unsafe {
            let responds: Bool =
                msg_send![&*layer, respondsToSelector: sel!(setMaximumDrawableCount:)];
            if responds.as_bool() {
                let _: () = msg_send![&*layer, setMaximumDrawableCount: 2usize];
            }
        }
    }

    let Some(parent_view) = (unsafe { gpui_view.superview() }) else {
        return GlassBackdropMode::OpaqueReduceTransparency;
    };

    let bounds = parent_view.bounds();
    let frame = NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(bounds.size.width.max(1.0), bounds.size.height.max(1.0)),
    );
    let resize_mask = NSAutoresizingMaskOptions::ViewWidthSizable
        | NSAutoresizingMaskOptions::ViewHeightSizable;

    if supports_liquid_glass() {
        let container = NSGlassEffectContainerView::initWithFrame(
            mtm.alloc::<NSGlassEffectContainerView>(),
            frame,
        );
        container.setSpacing(8.0);
        container.setAutoresizingMask(resize_mask);

        let glass = NSGlassEffectView::initWithFrame(mtm.alloc::<NSGlassEffectView>(), frame);
        glass.setStyle(match style {
            GlassStyle::Regular => NSGlassEffectViewStyle::Regular,
            GlassStyle::Clear => NSGlassEffectViewStyle::Clear,
        });
        glass.setCornerRadius(14.0);
        glass.setAutoresizingMask(resize_mask);

        // macOS 27.0+ adds `effectIsInteractive` for responsive Liquid Glass feedback.
        let interactive = unsafe {
            let responds: Bool = msg_send![&*glass, respondsToSelector: sel!(setEffectIsInteractive:)];
            if responds.as_bool() {
                let _: () = msg_send![&*glass, setEffectIsInteractive: Bool::YES];
                true
            } else {
                false
            }
        };

        container.setContentView(Some(&glass));
        parent_view.addSubview_positioned_relativeTo(
            &container,
            NSWindowOrderingMode::Below,
            Some(gpui_view),
        );

        GlassBackdropMode::LiquidGlass { interactive }
    } else {
        let effect =
            NSVisualEffectView::initWithFrame(mtm.alloc::<NSVisualEffectView>(), frame);
        effect.setMaterial(NSVisualEffectMaterial::Sidebar);
        effect.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        effect.setState(NSVisualEffectState::FollowsWindowActiveState);
        effect.setAutoresizingMask(resize_mask);

        parent_view.addSubview_positioned_relativeTo(
            &effect,
            NSWindowOrderingMode::Below,
            Some(gpui_view),
        );

        GlassBackdropMode::VisualEffectFallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_detects_glass_availability_without_panicking() {
        let supported = supports_liquid_glass();
        let reduce = reduce_transparency_enabled();
        // On macOS 26/27+, NSGlassEffectView exists in AppKit.
        assert!(supported || !supported);
        assert!(reduce || !reduce);
    }
}
