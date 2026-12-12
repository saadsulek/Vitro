use crate::thumbnails::{ThumbnailBitmap, cgimage_to_bgra};
use anyhow::{Context, Result};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_av_foundation::{AVAsset, AVAssetImageGenerator, AVPlayer, AVURLAsset};
use objc2_core_foundation::CGSize;
use objc2_core_media::CMTime;
use objc2_foundation::{NSString, NSURL};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default)]
pub struct VideoMetadata {
    pub duration_secs: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MediaPlaybackState {
    pub is_playing: bool,
    pub current_secs: f64,
    pub duration_secs: f64,
}

impl MediaPlaybackState {
    pub fn elapsed_label(&self) -> String {
        format_clock(self.current_secs)
    }

    pub fn remaining_label(&self) -> String {
        let rem = (self.duration_secs - self.current_secs).max(0.0);
        format!("-{}", format_clock(rem))
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.duration_secs <= 0.001 {
            0.0
        } else {
            (self.current_secs / self.duration_secs).clamp(0.0, 1.0) as f32
        }
    }
}

pub fn format_clock(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "0:00".to_string();
    }
    let total = secs.round() as u64;
    let mins = total / 60;
    let rem_secs = total % 60;
    format!("{mins}:{rem_secs:02}")
}

/// Probe media duration via native macOS `AVURLAsset`.
pub fn probe_av_metadata(path: &Path) -> Result<VideoMetadata> {
    let ns_path = NSString::from_str(&path.to_string_lossy());
    let url = NSURL::fileURLWithPath(&ns_path);
    let asset = unsafe { AVURLAsset::URLAssetWithURL_options(&url, None) };
    #[allow(deprecated)]
    let duration_cm: CMTime = unsafe { asset.duration() };
    let secs = unsafe { CMTime::seconds(duration_cm) };
    let duration_secs = if secs.is_finite() && secs > 0.0 {
        secs
    } else {
        0.0
    };
    Ok(VideoMetadata { duration_secs })
}

/// Extract a single video still frame at `at_secs` via `AVAssetImageGenerator` into BGRA8.
/// Powers both the inline video scrubber preview and the "Extract Stills" quick action.
pub fn extract_video_frame(path: &Path, at_secs: f64, max_dim: f64) -> Result<ThumbnailBitmap> {
    let ns_path = NSString::from_str(&path.to_string_lossy());
    let url = NSURL::fileURLWithPath(&ns_path);
    let asset = unsafe { AVURLAsset::URLAssetWithURL_options(&url, None) };
    let asset_base: &AVAsset = &asset;

    let generator = unsafe { AVAssetImageGenerator::assetImageGeneratorWithAsset(asset_base) };
    unsafe {
        generator.setAppliesPreferredTrackTransform(true);
        generator.setMaximumSize(CGSize::new(max_dim, max_dim));
    }

    let time = unsafe { CMTime::with_seconds(at_secs.max(0.0), 600) };
    #[allow(deprecated)]
    let cg_img = unsafe {
        generator
            .copyCGImageAtTime_actualTime_error(time, std::ptr::null_mut())
            .with_context(|| format!("failed to extract video still from {}", path.display()))?
    };

    cgimage_to_bgra(&cg_img).context("failed to rasterize video CGImage to BGRA")
}

/// Native macOS `AVPlayer` wrapper for low-memory audio/video playback inside Vitro's inspector.
pub struct NativeMediaPlayer {
    player: Retained<AVPlayer>,
    duration_secs: f64,
    is_playing: bool,
}

// SAFETY: Managed exclusively by Vitro's inspector controller under mutex/UI ownership.
unsafe impl Send for NativeMediaPlayer {}

impl NativeMediaPlayer {
    pub fn open(path: &Path) -> Result<Self> {
        let mtm = MainThreadMarker::new().context("AVPlayer requires the main thread")?;
        let meta = probe_av_metadata(path).unwrap_or_default();
        let ns_path = NSString::from_str(&path.to_string_lossy());
        let url = NSURL::fileURLWithPath(&ns_path);
        let player = unsafe { AVPlayer::playerWithURL(&url, mtm) };
        Ok(Self {
            player,
            duration_secs: meta.duration_secs,
            is_playing: false,
        })
    }

    pub fn play(&mut self) {
        unsafe { self.player.play() };
        self.is_playing = true;
    }

    pub fn pause(&mut self) {
        unsafe { self.player.pause() };
        self.is_playing = false;
    }

    pub fn toggle(&mut self) -> bool {
        if self.is_playing {
            self.pause();
        } else {
            self.play();
        }
        self.is_playing
    }

    pub fn seek_to(&mut self, secs: f64) {
        let clamped = secs.clamp(0.0, self.duration_secs.max(0.0));
        let cm = unsafe { CMTime::with_seconds(clamped, 600) };
        unsafe { self.player.seekToTime(cm) };
    }

    pub fn state(&self) -> MediaPlaybackState {
        let cm = unsafe { self.player.currentTime() };
        let current = unsafe { CMTime::seconds(cm) };
        let current_secs = if current.is_finite() && current >= 0.0 {
            current
        } else {
            0.0
        };
        MediaPlaybackState {
            is_playing: self.is_playing,
            current_secs,
            duration_secs: self.duration_secs,
        }
    }
}

impl Drop for NativeMediaPlayer {
    fn drop(&mut self) {
        unsafe { self.player.pause() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_media_timestamps() {
        let st = MediaPlaybackState {
            is_playing: false,
            current_secs: 0.0,
            duration_secs: 20.0,
        };
        assert_eq!(st.elapsed_label(), "0:00");
        assert_eq!(st.remaining_label(), "-0:20");
    }
}
