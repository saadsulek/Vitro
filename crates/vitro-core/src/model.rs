use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// macOS Finder tag color indices matching `com.apple.metadata:_kMDItemUserTags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TagColor {
    #[default]
    None = 0,
    Gray = 1,
    Green = 2,
    Purple = 3,
    Blue = 4,
    Yellow = 5,
    Red = 6,
    Orange = 7,
}

impl TagColor {
    pub fn from_finder_code(code: u8) -> Self {
        match code {
            1 => Self::Gray,
            2 => Self::Green,
            3 => Self::Purple,
            4 => Self::Blue,
            5 => Self::Yellow,
            6 => Self::Red,
            7 => Self::Orange,
            _ => Self::None,
        }
    }

    pub fn to_finder_code(self) -> u8 {
        self as u8
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Gray => "Gray",
            Self::Green => "Green",
            Self::Purple => "Purple",
            Self::Blue => "Blue",
            Self::Yellow => "Amber",
            Self::Red => "Red",
            Self::Orange => "Orange",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FinderTag {
    pub name: String,
    pub color: TagColor,
}

impl FinderTag {
    pub fn new(name: impl Into<String>, color: TagColor) -> Self {
        Self {
            name: name.into(),
            color,
        }
    }
}

/// Inspector quick status pills synchronized with macOS Finder tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusTag {
    Urgent,
    InReview,
    Approved,
}

impl StatusTag {
    pub const ALL: [StatusTag; 3] = [Self::Urgent, Self::InReview, Self::Approved];

    pub fn name(self) -> &'static str {
        match self {
            Self::Urgent => "Urgent",
            Self::InReview => "In Review",
            Self::Approved => "Approved",
        }
    }

    pub fn color(self) -> TagColor {
        match self {
            Self::Urgent => TagColor::Red,
            Self::InReview => TagColor::Yellow,
            Self::Approved => TagColor::Green,
        }
    }

    pub fn to_finder_tag(self) -> FinderTag {
        FinderTag::new(self.name(), self.color())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileKind {
    Folder,
    Image,
    Pdf,
    Document,
    Markdown,
    Code,
    Model3D,
    Video,
    Audio,
    Archive,
    Presentation,
    Other,
}

impl FileKind {
    pub fn from_path(path: &Path, is_dir: bool) -> Self {
        if is_dir {
            return Self::Folder;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "tif" | "heic" | "heif"
            | "svg" | "ico" | "raw" | "dng" | "cr2" | "nef" | "arw" | "psd" | "fig" | "sketch" => {
                Self::Image
            }
            "pdf" => Self::Pdf,
            "docx" | "doc" | "rtf" | "pages" | "odt" | "txt" | "csv" | "tsv" | "xlsx" | "xls"
            | "numbers" | "log" => Self::Document,
            "md" | "markdown" | "mdx" => Self::Markdown,
            "key" | "pptx" | "ppt" | "odp" => Self::Presentation,
            "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "swift" | "c" | "h" | "cpp" | "hpp"
            | "m" | "mm" | "go" | "java" | "kt" | "rb" | "sh" | "zsh" | "bash" | "fish"
            | "command" | "toml" | "yaml" | "yml" | "json" | "xml" | "plist" | "html" | "htm"
            | "css" | "scss" | "less" | "sql" | "wgsl" | "metal" | "glsl" | "ini" | "env"
            | "xcconfig" | "entitlements" | "storekit" => Self::Code,
            "obj" | "gltf" | "glb" | "stl" | "usdz" | "usd" | "fbx" | "ply" | "blend" => {
                Self::Model3D
            }
            "mp4" | "mov" | "m4v" | "mkv" | "webm" | "avi" | "prores" => Self::Video,
            "mp3" | "wav" | "flac" | "m4a" | "aac" | "ogg" | "aiff" | "aif" | "opus" => Self::Audio,
            "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "7z" | "rar" | "dmg" | "iso" => {
                Self::Archive
            }
            _ => Self::Other,
        }
    }

    pub fn badge_label(self) -> &'static str {
        match self {
            Self::Folder => "FOLDER",
            Self::Image => "IMG",
            Self::Pdf => "PDF",
            Self::Document => "DOC",
            Self::Markdown => "MD",
            Self::Code => "CODE",
            Self::Model3D => "3D",
            Self::Video => "VIDEO",
            Self::Audio => "AUDIO",
            Self::Archive => "ZIP",
            Self::Presentation => "DECK",
            Self::Other => "FILE",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Folder => "Folder",
            Self::Image => "Image",
            Self::Pdf => "PDF Document",
            Self::Document => "Document",
            Self::Markdown => "Markdown",
            Self::Code => "Source Code",
            Self::Model3D => "3D Model",
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Archive => "Archive",
            Self::Presentation => "Presentation",
            Self::Other => "File",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub extension: String,
    pub is_dir: bool,
    pub is_hidden: bool,
    pub is_symlink: bool,
    pub size_bytes: u64,
    pub child_count: Option<usize>,
    pub kind: FileKind,
    pub created: Option<DateTime<Utc>>,
    pub modified: Option<DateTime<Utc>>,
    pub accessed: Option<DateTime<Utc>>,
    pub tags: Vec<FinderTag>,
}

impl FileEntry {
    pub fn subtitle(&self) -> String {
        if self.is_dir {
            match self.child_count {
                Some(1) => "1 item".to_string(),
                Some(n) => format!("{n} items"),
                None => "Folder".to_string(),
            }
        } else {
            format_bytes(self.size_bytes)
        }
    }

    pub fn has_tag(&self, tag_name: &str) -> bool {
        let needle = tag_name.trim_start_matches('#').to_ascii_lowercase();
        self.tags
            .iter()
            .any(|t| t.name.trim_start_matches('#').to_ascii_lowercase() == needle)
    }

    pub fn modified_within_days(&self, days: i64) -> bool {
        let Some(modified) = self.modified else {
            return false;
        };
        let cutoff = Utc::now() - chrono::Duration::days(days);
        modified >= cutoff
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ViewMode {
    Grid,
    List,
    Column,
    Gallery,
    #[default]
    Split,
}

impl ViewMode {
    pub const ALL: [ViewMode; 5] = [
        Self::Grid,
        Self::List,
        Self::Column,
        Self::Gallery,
        Self::Split,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Grid => "Grid",
            Self::List => "List",
            Self::Column => "Column",
            Self::Gallery => "Gallery",
            Self::Split => "Split",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FilterChip {
    Images,
    Pdfs,
    ThisWeek,
    Models3D,
    Media,
    Tag(String),
}

impl FilterChip {
    pub fn label(&self) -> String {
        match self {
            Self::Images => "Images".to_string(),
            Self::Pdfs => "PDFs".to_string(),
            Self::ThisWeek => "This Week".to_string(),
            Self::Models3D => "3D Models".to_string(),
            Self::Media => "Video & Audio".to_string(),
            Self::Tag(name) => {
                if name.starts_with('#') {
                    format!("Tag: {name}")
                } else {
                    format!("Tag: #{name}")
                }
            }
        }
    }

    pub fn matches(&self, entry: &FileEntry) -> bool {
        match self {
            Self::Images => entry.kind == FileKind::Image,
            Self::Pdfs => entry.kind == FileKind::Pdf,
            Self::ThisWeek => entry.modified_within_days(7),
            Self::Models3D => entry.kind == FileKind::Model3D,
            Self::Media => matches!(entry.kind, FileKind::Video | FileKind::Audio),
            Self::Tag(tag) => entry.has_tag(tag),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortField {
    #[default]
    Name,
    Modified,
    Size,
    Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SmartCollection {
    AiCollections,
    RecentlyEdited,
    Shared,
}

impl SmartCollection {
    pub fn label(self) -> &'static str {
        match self {
            Self::AiCollections => "AI Collections",
            Self::RecentlyEdited => "Recently Edited",
            Self::Shared => "Shared",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceProject {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub badge_color: TagColor,
}

/// Format bytes cleanly with Apple-style decimal/binary precision.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    const TB: f64 = 1_000_000_000_000.0;

    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_bytes_scales_cleanly() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1_500), "2 KB");
        assert_eq!(format_bytes(12_400_000), "12.4 MB");
        assert_eq!(format_bytes(1_200_000_000), "1.2 GB");
    }

    #[test]
    fn file_kind_classifies_extensions() {
        assert_eq!(FileKind::from_path(Path::new("deck.pdf"), false), FileKind::Pdf);
        assert_eq!(FileKind::from_path(Path::new("mesh.glb"), false), FileKind::Model3D);
        assert_eq!(FileKind::from_path(Path::new("spec.docx"), false), FileKind::Document);
        assert_eq!(FileKind::from_path(Path::new("clip.mov"), false), FileKind::Video);
        assert_eq!(FileKind::from_path(Path::new("track.flac"), false), FileKind::Audio);
        assert_eq!(FileKind::from_path(Path::new("assets"), true), FileKind::Folder);
    }
}
