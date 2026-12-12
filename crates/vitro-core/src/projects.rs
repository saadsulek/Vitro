use crate::model::{TagColor, WorkspaceProject};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickAccessItem {
    pub name: String,
    pub path: PathBuf,
    pub icon_key: &'static str,
}

pub fn user_home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn default_quick_access() -> Vec<QuickAccessItem> {
    let home = user_home_dir();
    let mut items = vec![
        QuickAccessItem {
            name: "Recents".to_string(),
            path: home.clone(),
            icon_key: "clock",
        },
        QuickAccessItem {
            name: "Desktop".to_string(),
            path: home.join("Desktop"),
            icon_key: "desktop",
        },
        QuickAccessItem {
            name: "Downloads".to_string(),
            path: home.join("Downloads"),
            icon_key: "download",
        },
        QuickAccessItem {
            name: "Documents".to_string(),
            path: home.join("Documents"),
            icon_key: "document",
        },
    ];
    items.retain(|item| item.path.exists());
    items
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PersistedStore {
    projects: Vec<WorkspaceProject>,
    favorites: Vec<PathBuf>,
}

/// Manages pinned workspace projects and favorite files stored under
/// `~/Library/Application Support/Vitro/workspaces.json`.
#[derive(Debug)]
pub struct WorkspaceStore {
    store_path: PathBuf,
    pub projects: Vec<WorkspaceProject>,
    pub favorites: HashSet<PathBuf>,
}

impl WorkspaceStore {
    pub fn load_default() -> Self {
        let app_support = user_home_dir()
            .join("Library")
            .join("Application Support")
            .join("Vitro")
            .join("workspaces.json");
        Self::load_from(app_support)
    }

    pub fn load_from(store_path: PathBuf) -> Self {
        if let Ok(raw) = fs::read_to_string(&store_path)
            && let Ok(parsed) = serde_json::from_str::<PersistedStore>(&raw)
        {
            return Self {
                store_path,
                projects: parsed.projects,
                favorites: parsed.favorites.into_iter().collect(),
            };
        }

        let home = user_home_dir();
        let mut defaults = Vec::new();
        let candidates = [
            ("Product Launch", home.join("Documents"), TagColor::Blue),
            ("Brand Redesign", home.join("Pictures"), TagColor::Purple),
            ("Research 2026", home.join("Downloads"), TagColor::Green),
        ];
        for (idx, (name, path, color)) in candidates.into_iter().enumerate() {
            if path.exists() {
                defaults.push(WorkspaceProject {
                    id: format!("default-{}", idx + 1),
                    name: name.to_string(),
                    path,
                    badge_color: color,
                });
            }
        }

        Self {
            store_path,
            projects: defaults,
            favorites: HashSet::new(),
        }
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.store_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let payload = PersistedStore {
            projects: self.projects.clone(),
            favorites: self.favorites.iter().cloned().collect(),
        };
        let json = serde_json::to_string_pretty(&payload)?;
        fs::write(&self.store_path, json)?;
        Ok(())
    }

    pub fn add_project(&mut self, name: String, path: PathBuf, color: TagColor) {
        let id = format!("ws-{}", chrono::Utc::now().timestamp_millis());
        self.projects.push(WorkspaceProject {
            id,
            name,
            path,
            badge_color: color,
        });
        let _ = self.save();
    }

    pub fn is_favorite(&self, path: &Path) -> bool {
        self.favorites.contains(path)
    }

    pub fn toggle_favorite(&mut self, path: &Path) -> bool {
        let now_fav = if self.favorites.contains(path) {
            self.favorites.remove(path);
            false
        } else {
            self.favorites.insert(path.to_path_buf());
            true
        };
        let _ = self.save();
        now_fav
    }
}
