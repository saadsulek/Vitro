use crate::model::{FileEntry, format_bytes};
use chrono::{DateTime, Local, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    Created,
    Modified,
    Accessed,
    Tagged,
    Snapshot,
}

#[derive(Debug, Clone)]
pub struct ActivityEvent {
    pub kind: ActivityKind,
    pub title: String,
    pub detail: String,
    pub timestamp: Option<DateTime<Utc>>,
}

impl ActivityEvent {
    pub fn formatted_time(&self) -> String {
        let Some(ts) = self.timestamp else {
            return "—".to_string();
        };
        let local: DateTime<Local> = ts.with_timezone(&Local);
        let now = Local::now();
        let delta = now.signed_duration_since(local);
        if delta.num_minutes() < 1 {
            "Just now".to_string()
        } else if delta.num_hours() < 1 {
            format!("{}m ago", delta.num_minutes())
        } else if delta.num_hours() < 24 {
            format!("{}h ago", delta.num_hours())
        } else if delta.num_days() < 7 {
            format!("{}d ago", delta.num_days())
        } else {
            local.format("%b %d, %Y").to_string()
        }
    }
}

/// Build an evidence-based file activity timeline directly from filesystem metadata & Finder tags.
pub fn build_file_timeline(entry: &FileEntry) -> Vec<ActivityEvent> {
    let mut events = Vec::new();

    if let Some(modified) = entry.modified {
        events.push(ActivityEvent {
            kind: ActivityKind::Modified,
            title: "Content updated".to_string(),
            detail: format!(
                "{} • {}",
                entry.kind.display_name(),
                entry.subtitle()
            ),
            timestamp: Some(modified),
        });
    }

    if !entry.tags.is_empty() {
        let names: Vec<&str> = entry.tags.iter().map(|t| t.name.as_str()).collect();
        events.push(ActivityEvent {
            kind: ActivityKind::Tagged,
            title: "Finder tags synced".to_string(),
            detail: names.join(", "),
            timestamp: entry.modified,
        });
    }

    if let Some(accessed) = entry.accessed
        && entry.modified != Some(accessed)
    {
        events.push(ActivityEvent {
            kind: ActivityKind::Accessed,
            title: "Last opened".to_string(),
            detail: format!("Accessed on {}", entry.path.display()),
            timestamp: Some(accessed),
        });
    }

    if let Some(created) = entry.created {
        events.push(ActivityEvent {
            kind: ActivityKind::Created,
            title: "Created".to_string(),
            detail: format!(
                "Initial size {}",
                if entry.is_dir {
                    entry.subtitle()
                } else {
                    format_bytes(entry.size_bytes)
                }
            ),
            timestamp: Some(created),
        });
    }

    events.sort_by_key(|e| std::cmp::Reverse(e.timestamp));
    events
}
