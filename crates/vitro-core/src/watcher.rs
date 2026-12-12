use anyhow::{Context, Result};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Clone)]
pub enum WatchEvent {
    Changed(Vec<PathBuf>),
    Error(String),
}

/// Event-driven filesystem watcher backed by macOS `FSEvents` (`notify 9`).
/// Watches strictly the active directory (non-recursive) to avoid background CPU/RAM overhead.
pub struct DirectoryWatcher {
    watcher: RecommendedWatcher,
    watched_path: Option<PathBuf>,
    rx: Receiver<WatchEvent>,
}

impl DirectoryWatcher {
    pub fn new() -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        let watcher = notify::recommended_watcher(move |res: notify::Result<Event>| match res {
            Ok(event) => {
                let relevant = matches!(
                    event.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                );
                if relevant && !event.paths.is_empty() {
                    let _ = tx.send(WatchEvent::Changed(event.paths));
                }
            }
            Err(err) => {
                let _ = tx.send(WatchEvent::Error(err.to_string()));
            }
        })
        .context("failed to initialize FSEvents watcher")?;

        Ok(Self {
            watcher,
            watched_path: None,
            rx,
        })
    }

    /// Switch the watched directory, releasing any previous FSEvents watch handle first.
    pub fn watch_directory(&mut self, dir: &Path) -> Result<()> {
        if self.watched_path.as_deref() == Some(dir) {
            return Ok(());
        }
        if let Some(prev) = self.watched_path.take() {
            let _ = self.watcher.unwatch(&prev);
        }
        self.watcher
            .watch(dir, RecursiveMode::NonRecursive)
            .with_context(|| format!("failed to watch {}", dir.display()))?;
        self.watched_path = Some(dir.to_path_buf());
        Ok(())
    }

    pub fn watched_path(&self) -> Option<&Path> {
        self.watched_path.as_deref()
    }

    /// Non-blocking drain of pending filesystem change notifications.
    pub fn drain_events(&self) -> Vec<WatchEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }
}
