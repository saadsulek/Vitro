use crate::model::ViewMode;
use crate::projects::user_home_dir;
use crate::shortcuts::ShortcutAction;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Grey,
    Black,
    White,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 4] = [Self::System, Self::Grey, Self::Black, Self::White];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Grey => "Grey",
            Self::Black => "Black",
            Self::White => "White",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Grey,
            Self::Grey => Self::Black,
            Self::Black => Self::White,
            Self::White => Self::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ListDensity {
    #[default]
    Compact,
    Comfortable,
}

impl ListDensity {
    pub const ALL: [ListDensity; 2] = [Self::Compact, Self::Comfortable];

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Comfortable => "Comfortable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StartupLocation {
    #[default]
    Home,
    Desktop,
    Documents,
    Downloads,
    LastOpened,
}

impl StartupLocation {
    pub const ALL: [StartupLocation; 5] = [
        Self::Home,
        Self::Desktop,
        Self::Documents,
        Self::Downloads,
        Self::LastOpened,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Desktop => "Desktop",
            Self::Documents => "Documents",
            Self::Downloads => "Downloads",
            Self::LastOpened => "Last Opened",
        }
    }

    pub fn resolve_path(self, last_opened: Option<&Path>) -> PathBuf {
        let home = user_home_dir();
        let candidate = match self {
            Self::Home => home.clone(),
            Self::Desktop => home.join("Desktop"),
            Self::Documents => home.join("Documents"),
            Self::Downloads => home.join("Downloads"),
            Self::LastOpened => last_opened
                .filter(|p| p.is_dir())
                .map(Path::to_path_buf)
                .unwrap_or_else(|| home.clone()),
        };
        if candidate.is_dir() { candidate } else { home }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SearchScopeSetting {
    #[default]
    Everywhere,
    CurrentFolder,
}

impl SearchScopeSetting {
    pub const ALL: [SearchScopeSetting; 2] = [Self::Everywhere, Self::CurrentFolder];

    pub fn label(self) -> &'static str {
        match self {
            Self::Everywhere => "Everywhere",
            Self::CurrentFolder => "Current Folder",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FolderIconOverride {
    Preset(String),
    ImageFile(PathBuf),
}

pub const DEFAULT_SIDEBAR_WIDTH: f32 = 188.0;
pub const MIN_SIDEBAR_WIDTH: f32 = 148.0;
pub const MAX_SIDEBAR_WIDTH: f32 = 320.0;

pub const DEFAULT_INSPECTOR_WIDTH: f32 = 264.0;
pub const MIN_INSPECTOR_WIDTH: f32 = 220.0;
pub const MAX_INSPECTOR_WIDTH: f32 = 440.0;

fn default_true() -> bool {
    true
}

fn default_sidebar_width() -> f32 {
    DEFAULT_SIDEBAR_WIDTH
}

fn default_inspector_width() -> f32 {
    DEFAULT_INSPECTOR_WIDTH
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default)]
    pub density: ListDensity,
    #[serde(default = "default_true")]
    pub show_status_bar: bool,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
    #[serde(default = "default_inspector_width")]
    pub inspector_width: f32,
    #[serde(default)]
    pub default_view_mode: ViewMode,
    #[serde(default)]
    pub startup_location: StartupLocation,
    #[serde(default)]
    pub last_opened_dir: Option<PathBuf>,
    #[serde(default = "default_true")]
    pub inspector_open_by_default: bool,
    #[serde(default)]
    pub show_hidden_files: bool,
    #[serde(default = "default_true")]
    pub folders_first: bool,
    #[serde(default)]
    pub default_search_scope: SearchScopeSetting,
    #[serde(default = "default_true")]
    pub exclude_build_cache_in_search: bool,
    #[serde(default)]
    pub custom_folder_icons: HashMap<PathBuf, FolderIconOverride>,
    #[serde(default)]
    pub shortcut_overrides: HashMap<ShortcutAction, String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::System,
            density: ListDensity::Compact,
            show_status_bar: true,
            reduce_motion: false,
            sidebar_width: DEFAULT_SIDEBAR_WIDTH,
            inspector_width: DEFAULT_INSPECTOR_WIDTH,
            default_view_mode: ViewMode::Grid,
            startup_location: StartupLocation::Home,
            last_opened_dir: None,
            inspector_open_by_default: true,
            show_hidden_files: false,
            folders_first: true,
            default_search_scope: SearchScopeSetting::Everywhere,
            exclude_build_cache_in_search: true,
            custom_folder_icons: HashMap::new(),
            shortcut_overrides: HashMap::new(),
        }
    }
}

impl AppSettings {
    pub fn clamped_sidebar_width(&self) -> f32 {
        self.sidebar_width
            .clamp(MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH)
    }

    pub fn clamped_inspector_width(&self) -> f32 {
        self.inspector_width
            .clamp(MIN_INSPECTOR_WIDTH, MAX_INSPECTOR_WIDTH)
    }

    /// Resolve the active GPUI keybinding string for `action` (empty string means unbound).
    pub fn binding_for(&self, action: ShortcutAction) -> &str {
        self.shortcut_overrides
            .get(&action)
            .map(String::as_str)
            .unwrap_or_else(|| action.default_binding())
    }

    pub fn is_shortcut_customized(&self, action: ShortcutAction) -> bool {
        self.shortcut_overrides.contains_key(&action)
    }
}

/// Directory for Vitro-only cached custom folder icon PNGs (`~/Library/Application Support/Vitro/folder_icons`).
pub fn folder_icons_dir() -> PathBuf {
    user_home_dir()
        .join("Library")
        .join("Application Support")
        .join("Vitro")
        .join("folder_icons")
}

/// Manages persistent app preferences stored under `~/Library/Application Support/Vitro/settings.json`.
#[derive(Debug)]
pub struct SettingsStore {
    store_path: PathBuf,
    pub settings: AppSettings,
}

impl SettingsStore {
    pub fn load_default() -> Self {
        let path = user_home_dir()
            .join("Library")
            .join("Application Support")
            .join("Vitro")
            .join("settings.json");
        Self::load_from(path)
    }

    pub fn load_from(store_path: PathBuf) -> Self {
        let settings = fs::read_to_string(&store_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
            .unwrap_or_default();
        Self {
            store_path,
            settings,
        }
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.store_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.settings)?;
        fs::write(&self.store_path, json)?;
        Ok(())
    }

    pub fn set_folder_icon(&mut self, folder: PathBuf, icon: FolderIconOverride) {
        if let Some(FolderIconOverride::ImageFile(old_img)) =
            self.settings.custom_folder_icons.insert(folder, icon)
        {
            cleanup_managed_icon(&old_img);
        }
        let _ = self.save();
    }

    pub fn remove_folder_icon(&mut self, folder: &Path) -> bool {
        if let Some(old) = self.settings.custom_folder_icons.remove(folder) {
            if let FolderIconOverride::ImageFile(old_img) = old {
                cleanup_managed_icon(&old_img);
            }
            let _ = self.save();
            true
        } else {
            false
        }
    }

    pub fn rename_folder_icon(&mut self, old: &Path, new: PathBuf) {
        if let Some(icon) = self.settings.custom_folder_icons.remove(old) {
            self.settings.custom_folder_icons.insert(new, icon);
            let _ = self.save();
        }
    }

    /// Assign `binding` to `action`. If another action uses the exact same non-empty binding,
    /// that conflicting action is unbound and returned so the UI can inform the user.
    pub fn set_shortcut(
        &mut self,
        action: ShortcutAction,
        binding: String,
    ) -> Option<ShortcutAction> {
        let normalized = binding.trim().to_string();
        let mut displaced: Option<ShortcutAction> = None;

        if !normalized.is_empty() {
            for other in ShortcutAction::ALL {
                if other != action && self.settings.binding_for(other) == normalized {
                    self.settings
                        .shortcut_overrides
                        .insert(other, String::new());
                    displaced = Some(other);
                }
            }
        }

        if normalized == action.default_binding() {
            self.settings.shortcut_overrides.remove(&action);
        } else {
            self.settings.shortcut_overrides.insert(action, normalized);
        }
        let _ = self.save();
        displaced
    }

    pub fn reset_shortcut(&mut self, action: ShortcutAction) -> Option<ShortcutAction> {
        let default_binding = action.default_binding().to_string();
        let mut displaced = None;
        for other in ShortcutAction::ALL {
            if other != action && self.settings.binding_for(other) == default_binding {
                self.settings
                    .shortcut_overrides
                    .insert(other, String::new());
                displaced = Some(other);
            }
        }
        self.settings.shortcut_overrides.remove(&action);
        let _ = self.save();
        displaced
    }

    pub fn reset_all_shortcuts(&mut self) {
        self.settings.shortcut_overrides.clear();
        let _ = self.save();
    }

    pub fn reset_defaults(&mut self) {
        for old in self.settings.custom_folder_icons.values() {
            if let FolderIconOverride::ImageFile(p) = old {
                cleanup_managed_icon(p);
            }
        }
        self.settings = AppSettings::default();
        let _ = self.save();
    }
}

fn cleanup_managed_icon(path: &Path) {
    let managed_dir = folder_icons_dir();
    if path.starts_with(&managed_dir) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn settings_roundtrip_and_folder_icon_overrides() {
        let dir = TempDir::new().expect("temp dir");
        let path = dir.path().join("settings.json");

        let mut store = SettingsStore::load_from(path.clone());
        assert_eq!(store.settings.theme_mode, ThemeMode::System);
        assert!(store.settings.folders_first);

        store.settings.theme_mode = ThemeMode::Grey;
        store.settings.density = ListDensity::Comfortable;
        store.settings.reduce_motion = true;
        store.settings.sidebar_width = 230.0;
        store.settings.inspector_width = 320.0;
        store.settings.exclude_build_cache_in_search = false;
        let displaced = store.set_shortcut(ShortcutAction::FocusSearch, "cmd-k".into());
        assert_eq!(displaced, None);
        // Assigning an existing shortcut cleanly unbinds the displaced action.
        let displaced2 = store.set_shortcut(ShortcutAction::NewTab, "cmd-k".into());
        assert_eq!(displaced2, Some(ShortcutAction::FocusSearch));
        let folder = dir.path().join("Projects");
        store.set_folder_icon(folder.clone(), FolderIconOverride::Preset("code".into()));

        let reloaded = SettingsStore::load_from(path);
        assert_eq!(reloaded.settings.theme_mode, ThemeMode::Grey);
        assert_eq!(reloaded.settings.density, ListDensity::Comfortable);
        assert!(reloaded.settings.reduce_motion);
        assert!((reloaded.settings.clamped_sidebar_width() - 230.0).abs() < 0.01);
        assert!((reloaded.settings.clamped_inspector_width() - 320.0).abs() < 0.01);
        assert!(!reloaded.settings.exclude_build_cache_in_search);
        assert_eq!(reloaded.settings.binding_for(ShortcutAction::NewTab), "cmd-k");
        assert_eq!(reloaded.settings.binding_for(ShortcutAction::FocusSearch), "");
        assert_eq!(
            reloaded.settings.custom_folder_icons.get(&folder),
            Some(&FolderIconOverride::Preset("code".into()))
        );
    }
}
