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
            name: "Home".to_string(),
            path: home.clone(),
            icon_key: "home",
        },
        QuickAccessItem {
            name: "Desktop".to_string(),
            path: home.join("Desktop"),
            icon_key: "desktop",
        },
        QuickAccessItem {
            name: "Documents".to_string(),
            path: home.join("Documents"),
            icon_key: "document",
        },
        QuickAccessItem {
            name: "Downloads".to_string(),
            path: home.join("Downloads"),
            icon_key: "download",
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

/// Manages user-pinned folders and favorite files stored under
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
            // Strip legacy placeholder defaults and deduplicate by path.
            // Preserve valid user pins even if macOS TCC hasn't granted folder access yet at startup.
            let mut seen = HashSet::new();
            let mut projects = Vec::new();
            let mut changed = false;
            for proj in parsed.projects {
                if proj.id.starts_with("default-") {
                    changed = true;
                    continue;
                }
                if !seen.insert(proj.path.clone()) {
                    changed = true;
                    continue;
                }
                projects.push(proj);
            }
            let store = Self {
                store_path,
                projects,
                favorites: parsed.favorites.into_iter().collect(),
            };
            if changed {
                let _ = store.save();
            }
            return store;
        }

        Self {
            store_path,
            projects: Vec::new(),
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

    pub fn is_pinned(&self, path: &Path) -> bool {
        self.projects.iter().any(|p| p.path == path)
    }

    pub fn add_project(&mut self, name: String, path: PathBuf, color: TagColor) -> bool {
        if self.is_pinned(&path) {
            return false;
        }
        let id = format!("ws-{}", chrono::Utc::now().timestamp_millis());
        self.projects.push(WorkspaceProject {
            id,
            name,
            path,
            badge_color: color,
        });
        let _ = self.save();
        true
    }

    pub fn remove_project(&mut self, id: &str) -> bool {
        let before = self.projects.len();
        self.projects.retain(|p| p.id != id);
        let removed = self.projects.len() < before;
        if removed {
            let _ = self.save();
        }
        removed
    }

    pub fn remove_project_by_path(&mut self, path: &Path) -> bool {
        let before = self.projects.len();
        self.projects.retain(|p| p.path != path);
        let removed = self.projects.len() < before;
        if removed {
            let _ = self.save();
        }
        removed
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn workspace_store_starts_empty_strips_legacy_defaults_and_deduplicates() {
        let dir = TempDir::new().expect("temp dir");
        let real_folder = dir.path().join("MyProject");
        fs::create_dir(&real_folder).expect("mkdir");
        let store_file = dir.path().join("workspaces.json");

        // Fresh store starts clean (no fake seeded projects).
        let mut store = WorkspaceStore::load_from(store_file.clone());
        assert!(store.projects.is_empty());

        // Adding works once and deduplicates repeat adds.
        assert!(store.add_project("MyProject".into(), real_folder.clone(), TagColor::Gray));
        assert!(!store.add_project("MyProject".into(), real_folder.clone(), TagColor::Gray));
        assert_eq!(store.projects.len(), 1);

        // Simulate legacy file containing default-* placeholders and a duplicate path.
        let legacy = serde_json::json!({
            "projects": [
                { "id": "default-1", "name": "Product Launch", "path": real_folder, "badge_color": "Blue" },
                { "id": "ws-1", "name": "MyProject", "path": real_folder, "badge_color": "Gray" },
                { "id": "ws-2", "name": "Dup", "path": real_folder, "badge_color": "Gray" }
            ],
            "favorites": []
        });
        fs::write(&store_file, legacy.to_string()).expect("write legacy");

        let mut reloaded = WorkspaceStore::load_from(store_file);
        assert_eq!(reloaded.projects.len(), 1);
        assert_eq!(reloaded.projects[0].id, "ws-1");

        assert!(reloaded.remove_project("ws-1"));
        assert!(reloaded.projects.is_empty());
    }
}
