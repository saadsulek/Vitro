use objc2_disk_arbitration::DASession;
use objc2_foundation::{NSFileManager, NSVolumeEnumerationOptions};
use std::path::{Path, PathBuf};
use vitro_core::{DiskSpace, query_disk_space};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeKind {
    Internal,
    ICloudDrive,
    TeamDrive,
    External,
}

#[derive(Debug, Clone)]
pub struct MountedVolume {
    pub name: String,
    pub path: PathBuf,
    pub kind: VolumeKind,
    pub space: Option<DiskSpace>,
}

/// Probe whether `DiskArbitration` session creation succeeds on this host.
pub fn disk_arbitration_available() -> bool {
    unsafe { DASession::new(None).is_some() }
}

/// Enumerate live mounted macOS volumes (Macintosh HD, iCloud Drive, CloudStorage/Team Drives,
/// and External Drives) using `NSFileManager` + POSIX `statvfs`.
pub fn enumerate_volumes() -> Vec<MountedVolume> {
    let mut volumes = Vec::new();
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"));

    // 1. Primary startup volume ("Macintosh HD" or custom boot volume name).
    let root = PathBuf::from("/");
    let root_name = detect_root_volume_name().unwrap_or_else(|| "Macintosh HD".to_string());
    volumes.push(MountedVolume {
        name: root_name,
        path: root.clone(),
        kind: VolumeKind::Internal,
        space: query_disk_space(&root),
    });

    // 2. iCloud Drive (standard macOS CloudDocs path).
    let icloud = home
        .join("Library")
        .join("Mobile Documents")
        .join("com~apple~CloudDocs");
    if icloud.exists() {
        volumes.push(MountedVolume {
            name: "iCloud Drive".to_string(),
            path: icloud.clone(),
            kind: VolumeKind::ICloudDrive,
            space: query_disk_space(&icloud),
        });
    }

    // 3. CloudStorage providers (Google Drive, Dropbox, OneDrive / Team Drives).
    let cloud_storage = home.join("Library").join("CloudStorage");
    if let Ok(entries) = std::fs::read_dir(&cloud_storage) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                volumes.push(MountedVolume {
                    name,
                    path: path.clone(),
                    kind: VolumeKind::TeamDrive,
                    space: query_disk_space(&path),
                });
            }
        }
    }

    // 4. Mounted external / secondary volumes via NSFileManager.
    let fm = NSFileManager::defaultManager();
    let opts = NSVolumeEnumerationOptions::SkipHiddenVolumes;
    if let Some(urls) = fm.mountedVolumeURLsIncludingResourceValuesForKeys_options(None, opts) {
        for idx in 0..urls.count() {
            let url = urls.objectAtIndex(idx);
            let Some(path_ns) = url.path() else {
                continue;
            };
            let path = PathBuf::from(path_ns.to_string());
            if path == Path::new("/") {
                continue;
            }
            if volumes.iter().any(|v| v.path == path) {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| path.display().to_string());
            volumes.push(MountedVolume {
                name,
                path: path.clone(),
                kind: VolumeKind::External,
                space: query_disk_space(&path),
            });
        }
    }

    volumes
}

fn detect_root_volume_name() -> Option<String> {
    let entries = std::fs::read_dir("/Volumes").ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(target) = std::fs::read_link(&path)
            && target == Path::new("/")
        {
            return entry.file_name().into_string().ok();
        }
    }
    None
}

/// Concise iCloud availability string for Vitro's bottom status bar.
pub fn icloud_status_summary() -> String {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"));
    let icloud = home
        .join("Library")
        .join("Mobile Documents")
        .join("com~apple~CloudDocs");
    if icloud.exists() {
        "iCloud Drive connected".to_string()
    } else {
        "Local storage".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumerates_at_least_root_volume() {
        let vols = enumerate_volumes();
        assert!(!vols.is_empty());
        assert_eq!(vols[0].path, PathBuf::from("/"));
        assert!(vols[0].space.is_some());
        assert!(disk_arbitration_available());
    }
}
