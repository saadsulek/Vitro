use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShortcutCategory {
    Navigation,
    SelectionAndTabs,
    FilesAndFolders,
    ViewAndWindow,
}

impl ShortcutCategory {
    pub const ALL: [Self; 4] = [
        Self::Navigation,
        Self::SelectionAndTabs,
        Self::FilesAndFolders,
        Self::ViewAndWindow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Navigation => "Navigation",
            Self::SelectionAndTabs => "Selection & Tabs",
            Self::FilesAndFolders => "Files & Folders",
            Self::ViewAndWindow => "View & Window",
        }
    }
}

/// Every user-customizable keyboard shortcut in Vitro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShortcutAction {
    // Navigation
    NavigateBack,
    NavigateForward,
    NavigateParent,
    OpenSelected,
    GoHome,
    GoDesktop,
    GoDocuments,
    GoDownloads,
    RefreshDirectory,

    // Selection & Tabs
    SelectRowNext,
    SelectRowPrev,
    SelectNext,
    SelectPrev,
    SelectFirst,
    SelectLast,
    SelectAll,
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,

    // Files & Folders
    QuickLookSelected,
    NewFolder,
    StartRename,
    CopySelected,
    CopyCurrentDirPath,
    PasteClipboard,
    DuplicateSelected,
    CompressSelected,
    RevealInFinder,
    TrashSelected,

    // View & Window
    FocusSearch,
    ViewGrid,
    ViewList,
    ViewColumn,
    ViewGallery,
    ToggleSidebar,
    ToggleInspector,
    ToggleFilters,
    ToggleHiddenFiles,
    TogglePinFolder,
    ToggleAppearance,
    OpenSettings,
}

impl ShortcutAction {
    pub const ALL: [Self; 42] = [
        // Navigation
        Self::NavigateBack,
        Self::NavigateForward,
        Self::NavigateParent,
        Self::OpenSelected,
        Self::GoHome,
        Self::GoDesktop,
        Self::GoDocuments,
        Self::GoDownloads,
        Self::RefreshDirectory,
        // Selection & Tabs
        Self::SelectRowNext,
        Self::SelectRowPrev,
        Self::SelectNext,
        Self::SelectPrev,
        Self::SelectFirst,
        Self::SelectLast,
        Self::SelectAll,
        Self::NewTab,
        Self::CloseTab,
        Self::NextTab,
        Self::PrevTab,
        // Files & Folders
        Self::QuickLookSelected,
        Self::NewFolder,
        Self::StartRename,
        Self::CopySelected,
        Self::CopyCurrentDirPath,
        Self::PasteClipboard,
        Self::DuplicateSelected,
        Self::CompressSelected,
        Self::RevealInFinder,
        Self::TrashSelected,
        // View & Window
        Self::FocusSearch,
        Self::ViewGrid,
        Self::ViewList,
        Self::ViewColumn,
        Self::ViewGallery,
        Self::ToggleSidebar,
        Self::ToggleInspector,
        Self::ToggleFilters,
        Self::ToggleHiddenFiles,
        Self::TogglePinFolder,
        Self::ToggleAppearance,
        Self::OpenSettings,
    ];

    pub fn category(self) -> ShortcutCategory {
        match self {
            Self::NavigateBack
            | Self::NavigateForward
            | Self::NavigateParent
            | Self::OpenSelected
            | Self::GoHome
            | Self::GoDesktop
            | Self::GoDocuments
            | Self::GoDownloads
            | Self::RefreshDirectory => ShortcutCategory::Navigation,

            Self::SelectRowNext
            | Self::SelectRowPrev
            | Self::SelectNext
            | Self::SelectPrev
            | Self::SelectFirst
            | Self::SelectLast
            | Self::SelectAll
            | Self::NewTab
            | Self::CloseTab
            | Self::NextTab
            | Self::PrevTab => ShortcutCategory::SelectionAndTabs,

            Self::QuickLookSelected
            | Self::NewFolder
            | Self::StartRename
            | Self::CopySelected
            | Self::CopyCurrentDirPath
            | Self::PasteClipboard
            | Self::DuplicateSelected
            | Self::CompressSelected
            | Self::RevealInFinder
            | Self::TrashSelected => ShortcutCategory::FilesAndFolders,

            Self::FocusSearch
            | Self::ViewGrid
            | Self::ViewList
            | Self::ViewColumn
            | Self::ViewGallery
            | Self::ToggleSidebar
            | Self::ToggleInspector
            | Self::ToggleFilters
            | Self::ToggleHiddenFiles
            | Self::TogglePinFolder
            | Self::ToggleAppearance
            | Self::OpenSettings => ShortcutCategory::ViewAndWindow,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::NavigateBack => "Back",
            Self::NavigateForward => "Forward",
            Self::NavigateParent => "Enclosing Folder",
            Self::OpenSelected => "Open Selected",
            Self::GoHome => "Go to Home",
            Self::GoDesktop => "Go to Desktop",
            Self::GoDocuments => "Go to Documents",
            Self::GoDownloads => "Go to Downloads",
            Self::RefreshDirectory => "Refresh Folder",

            Self::SelectRowNext => "Move Down",
            Self::SelectRowPrev => "Move Up",
            Self::SelectNext => "Move Right / Enter",
            Self::SelectPrev => "Move Left / Parent",
            Self::SelectFirst => "Jump to First Item",
            Self::SelectLast => "Jump to Last Item",
            Self::SelectAll => "Select All",
            Self::NewTab => "New Tab",
            Self::CloseTab => "Close Tab",
            Self::NextTab => "Next Tab",
            Self::PrevTab => "Previous Tab",

            Self::QuickLookSelected => "Quick Look",
            Self::NewFolder => "New Folder",
            Self::StartRename => "Rename",
            Self::CopySelected => "Copy Selection",
            Self::CopyCurrentDirPath => "Copy Folder Path",
            Self::PasteClipboard => "Paste",
            Self::DuplicateSelected => "Duplicate",
            Self::CompressSelected => "Compress to ZIP",
            Self::RevealInFinder => "Reveal in Finder",
            Self::TrashSelected => "Move to Trash",

            Self::FocusSearch => "Focus Search",
            Self::ViewGrid => "Grid View",
            Self::ViewList => "List View",
            Self::ViewColumn => "Column View",
            Self::ViewGallery => "Gallery View",
            Self::ToggleSidebar => "Toggle Sidebar",
            Self::ToggleInspector => "Toggle Quick View",
            Self::ToggleFilters => "Toggle Filter Bar",
            Self::ToggleHiddenFiles => "Show Hidden Files",
            Self::TogglePinFolder => "Pin Current Folder",
            Self::ToggleAppearance => "Cycle Theme",
            Self::OpenSettings => "Open Settings",
        }
    }

    /// Default GPUI keybinding spec string.
    pub fn default_binding(self) -> &'static str {
        match self {
            Self::NavigateBack => "cmd-[",
            Self::NavigateForward => "cmd-]",
            Self::NavigateParent => "cmd-up",
            Self::OpenSelected => "enter",
            Self::GoHome => "cmd-shift-h",
            Self::GoDesktop => "cmd-shift-d",
            Self::GoDocuments => "cmd-shift-o",
            Self::GoDownloads => "cmd-alt-l",
            Self::RefreshDirectory => "cmd-r",

            Self::SelectRowNext => "down",
            Self::SelectRowPrev => "up",
            Self::SelectNext => "right",
            Self::SelectPrev => "left",
            Self::SelectFirst => "home",
            Self::SelectLast => "end",
            Self::SelectAll => "cmd-a",
            Self::NewTab => "cmd-t",
            Self::CloseTab => "cmd-w",
            Self::NextTab => "ctrl-tab",
            Self::PrevTab => "ctrl-shift-tab",

            Self::QuickLookSelected => "space",
            Self::NewFolder => "cmd-shift-n",
            Self::StartRename => "f2",
            Self::CopySelected => "cmd-c",
            Self::CopyCurrentDirPath => "cmd-shift-c",
            Self::PasteClipboard => "cmd-v",
            Self::DuplicateSelected => "cmd-d",
            Self::CompressSelected => "cmd-alt-c",
            Self::RevealInFinder => "cmd-shift-r",
            Self::TrashSelected => "cmd-backspace",

            Self::FocusSearch => "cmd-f",
            Self::ViewGrid => "cmd-1",
            Self::ViewList => "cmd-2",
            Self::ViewColumn => "cmd-3",
            Self::ViewGallery => "cmd-4",
            Self::ToggleSidebar => "cmd-alt-s",
            Self::ToggleInspector => "cmd-i",
            Self::ToggleFilters => "cmd-shift-f",
            Self::ToggleHiddenFiles => "cmd-shift-.",
            Self::TogglePinFolder => "cmd-shift-p",
            Self::ToggleAppearance => "cmd-shift-l",
            Self::OpenSettings => "cmd-,",
        }
    }

    /// Whether this shortcut should only trigger in the `Browser` key context
    /// so it never hijacks typing in Search or inline Rename.
    pub fn is_browser_only(self) -> bool {
        matches!(
            self,
            Self::QuickLookSelected
                | Self::StartRename
                | Self::CopySelected
                | Self::PasteClipboard
                | Self::DuplicateSelected
                | Self::CompressSelected
                | Self::RevealInFinder
                | Self::TrashSelected
                | Self::SelectRowNext
                | Self::SelectRowPrev
                | Self::SelectNext
                | Self::SelectPrev
                | Self::SelectFirst
                | Self::SelectLast
                | Self::SelectAll
        )
    }

    pub fn in_category(cat: ShortcutCategory) -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(move |a| a.category() == cat)
    }
}

/// Format a GPUI keyspec string (e.g. `"cmd-shift-c"`, `"ctrl-tab"`, `"space"`) into
/// crisp macOS menu-bar glyphs (`"⌘⇧C"`, `"⌃⇥"`, `"Space"`).
pub fn format_shortcut_display(spec: &str) -> String {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return "Unbound".to_string();
    }

    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut cmd = false;
    let mut key_parts: Vec<&str> = Vec::new();

    // Split hyphenated spec carefully so trailing `-` key (e.g. "cmd--") works cleanly.
    let mut rest = trimmed;
    loop {
        if rest == "-" {
            key_parts.push("-");
            break;
        }
        if let Some(idx) = rest.find('-') {
            let token = &rest[..idx];
            let after = &rest[idx + 1..];
            match token.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "alt" | "opt" | "option" => alt = true,
                "shift" => shift = true,
                "cmd" | "super" | "platform" | "secondary" => cmd = true,
                _ => {
                    key_parts.push(rest);
                    break;
                }
            }
            rest = after;
        } else {
            if !rest.is_empty() {
                key_parts.push(rest);
            }
            break;
        }
    }

    let raw_key = key_parts.join("-");
    let key_display = match raw_key.to_ascii_lowercase().as_str() {
        "enter" | "return" => "↩".to_string(),
        "backspace" => "⌫".to_string(),
        "delete" => "⌦".to_string(),
        "escape" | "esc" => "⎋".to_string(),
        "tab" => "⇥".to_string(),
        "space" => "Space".to_string(),
        "up" => "↑".to_string(),
        "down" => "↓".to_string(),
        "left" => "←".to_string(),
        "right" => "→".to_string(),
        "home" => "↖".to_string(),
        "end" => "↘".to_string(),
        "pageup" => "⇞".to_string(),
        "pagedown" => "⇟".to_string(),
        other if other.len() == 1 => other.to_ascii_uppercase(),
        other if other.starts_with('f') && other[1..].chars().all(|c| c.is_ascii_digit()) => {
            other.to_ascii_uppercase()
        }
        other => other.to_string(),
    };

    let mut out = String::new();
    if ctrl {
        out.push('⌃');
    }
    if alt {
        out.push('⌥');
    }
    if shift {
        out.push('⇧');
    }
    if cmd {
        out.push('⌘');
    }
    out.push_str(&key_display);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn default_shortcuts_are_unique_and_non_empty() {
        let mut seen = HashSet::new();
        for action in ShortcutAction::ALL {
            let binding = action.default_binding();
            assert!(!binding.is_empty(), "{action:?} has empty default binding");
            assert!(
                seen.insert(binding),
                "duplicate default shortcut binding '{binding}' on {action:?}"
            );
        }
    }

    #[test]
    fn formats_macos_shortcut_glyphs_cleanly() {
        assert_eq!(format_shortcut_display("cmd-shift-c"), "⇧⌘C");
        assert_eq!(format_shortcut_display("ctrl-shift-tab"), "⌃⇧⇥");
        assert_eq!(format_shortcut_display("cmd-alt-s"), "⌥⌘S");
        assert_eq!(format_shortcut_display("cmd-backspace"), "⌘⌫");
        assert_eq!(format_shortcut_display("cmd-up"), "⌘↑");
        assert_eq!(format_shortcut_display("cmd--"), "⌘-");
        assert_eq!(format_shortcut_display("space"), "Space");
        assert_eq!(format_shortcut_display("f2"), "F2");
        assert_eq!(format_shortcut_display(""), "Unbound");
    }
}
