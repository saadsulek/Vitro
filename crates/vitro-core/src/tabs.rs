use std::path::PathBuf;

pub type TabId = u64;

#[derive(Debug, Clone)]
pub struct TabState {
    pub id: TabId,
    pub title: String,
    pub path: PathBuf,
    pub is_shared: bool,
    back_stack: Vec<PathBuf>,
    forward_stack: Vec<PathBuf>,
}

impl TabState {
    pub fn new(id: TabId, path: PathBuf, title_override: Option<String>, is_shared: bool) -> Self {
        let title = title_override.unwrap_or_else(|| title_for_path(&path));
        Self {
            id,
            title,
            path,
            is_shared,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
        }
    }

    pub fn can_go_back(&self) -> bool {
        !self.back_stack.is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward_stack.is_empty()
    }

    pub fn navigate(&mut self, next: PathBuf) {
        if self.path == next {
            return;
        }
        let prev = std::mem::replace(&mut self.path, next);
        self.back_stack.push(prev);
        self.forward_stack.clear();
        self.title = title_for_path(&self.path);
    }

    pub fn go_back(&mut self) -> Option<PathBuf> {
        let target = self.back_stack.pop()?;
        let current = std::mem::replace(&mut self.path, target);
        self.forward_stack.push(current);
        self.title = title_for_path(&self.path);
        Some(self.path.clone())
    }

    pub fn go_forward(&mut self) -> Option<PathBuf> {
        let target = self.forward_stack.pop()?;
        let current = std::mem::replace(&mut self.path, target);
        self.back_stack.push(current);
        self.title = title_for_path(&self.path);
        Some(self.path.clone())
    }
}

pub fn title_for_path(path: &std::path::Path) -> String {
    if path == std::path::Path::new("/") {
        return "Macintosh HD".to_string();
    }
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.display().to_string())
}

/// Manages the multi-tab folder strip and signals previously active tab IDs on switch
/// so the UI can immediately evict inactive tab preview textures.
#[derive(Debug)]
pub struct TabManager {
    tabs: Vec<TabState>,
    active_index: usize,
    next_id: TabId,
}

impl TabManager {
    pub fn with_initial_tabs(initial: Vec<(PathBuf, Option<String>, bool)>) -> Self {
        let mut next_id = 1;
        let tabs: Vec<TabState> = initial
            .into_iter()
            .map(|(path, title, shared)| {
                let id = next_id;
                next_id += 1;
                TabState::new(id, path, title, shared)
            })
            .collect();
        let tabs = if tabs.is_empty() {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/"));
            let id = next_id;
            next_id += 1;
            vec![TabState::new(id, home, None, false)]
        } else {
            tabs
        };
        Self {
            tabs,
            active_index: 0,
            next_id,
        }
    }

    pub fn tabs(&self) -> &[TabState] {
        &self.tabs
    }

    pub fn active_index(&self) -> usize {
        self.active_index
    }

    pub fn active(&self) -> &TabState {
        &self.tabs[self.active_index]
    }

    pub fn active_mut(&mut self) -> &mut TabState {
        &mut self.tabs[self.active_index]
    }

    /// Switch to `index`. Returns the evicted previously-active `TabId` if changed.
    pub fn switch_to(&mut self, index: usize) -> Option<TabId> {
        if index >= self.tabs.len() || index == self.active_index {
            return None;
        }
        let prev_id = self.tabs[self.active_index].id;
        self.active_index = index;
        Some(prev_id)
    }

    /// Open a new tab and focus it. Returns `(new_tab_id, previous_active_tab_id)`.
    pub fn open_tab(&mut self, path: PathBuf, title: Option<String>, is_shared: bool) -> (TabId, TabId) {
        let prev_id = self.tabs[self.active_index].id;
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(TabState::new(id, path, title, is_shared));
        self.active_index = self.tabs.len() - 1;
        (id, prev_id)
    }

    /// Close a tab if more than one exists. Returns the closed `TabId`.
    pub fn close_tab(&mut self, index: usize) -> Option<TabId> {
        if self.tabs.len() <= 1 || index >= self.tabs.len() {
            return None;
        }
        let removed = self.tabs.remove(index);
        if self.active_index >= self.tabs.len() {
            self.active_index = self.tabs.len() - 1;
        } else if index < self.active_index {
            self.active_index -= 1;
        }
        Some(removed.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigates_back_forward_and_switches_tabs() {
        let mut mgr = TabManager::with_initial_tabs(vec![
            (PathBuf::from("/tmp"), Some("Assets".into()), false),
            (PathBuf::from("/var"), Some("Documents".into()), false),
        ]);
        assert_eq!(mgr.active().title, "Assets");
        assert!(!mgr.active().can_go_back());

        mgr.active_mut().navigate(PathBuf::from("/usr"));
        assert!(mgr.active().can_go_back());
        assert_eq!(mgr.active().path, PathBuf::from("/usr"));

        mgr.active_mut().go_back();
        assert_eq!(mgr.active().path, PathBuf::from("/tmp"));
        assert!(mgr.active().can_go_forward());

        mgr.active_mut().go_forward();
        assert_eq!(mgr.active().path, PathBuf::from("/usr"));

        let evicted = mgr.switch_to(1);
        assert_eq!(evicted, Some(1));
        assert_eq!(mgr.active().id, 2);

        let (new_id, prev) = mgr.open_tab(PathBuf::from("/"), None, true);
        assert_eq!(new_id, 3);
        assert_eq!(prev, 2);
        assert_eq!(mgr.tabs().len(), 3);

        assert_eq!(mgr.close_tab(2), Some(3));
        assert_eq!(mgr.tabs().len(), 2);
    }
}
