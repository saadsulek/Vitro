use crate::model::{FileEntry, FileKind};
use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{Connection, params};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Structured output of parsing a natural-language or faceted query such as:
/// `"find presentations with blue graphics from last week"` or `kind:pdf tag:#Design`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedQuery {
    pub raw: String,
    pub keywords: Vec<String>,
    pub kinds: Vec<FileKind>,
    pub tags: Vec<String>,
    pub extensions: Vec<String>,
    pub modified_within_days: Option<i64>,
    pub glob_pattern: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub path: PathBuf,
    pub name: String,
    pub kind: FileKind,
    pub size_bytes: u64,
    pub modified_ts: i64,
    pub tags_text: String,
    pub snippet: String,
    pub score: f64,
}

const STOP_WORDS: &[&str] = &[
    "find", "show", "me", "all", "the", "a", "an", "with", "from", "in", "on", "of", "for",
    "that", "have", "has", "files", "file", "my", "please", "search", "get", "list",
];

/// Parse natural-language prompts, faceted tokens (`tag:`, `kind:`, `ext:`, `modified:`),
/// and glob expressions (`*.pdf`) into a deterministic structured query.
pub fn parse_hybrid_query(raw: &str) -> ParsedQuery {
    let trimmed = raw.trim();
    let mut parsed = ParsedQuery {
        raw: trimmed.to_string(),
        ..Default::default()
    };
    if trimmed.is_empty() {
        return parsed;
    }

    let lower = trimmed.to_ascii_lowercase();

    // Natural-language temporal phrases
    if lower.contains("today") {
        parsed.modified_within_days = Some(1);
    } else if lower.contains("yesterday") {
        parsed.modified_within_days = Some(2);
    } else if lower.contains("last week") || lower.contains("this week") || lower.contains("past week") {
        parsed.modified_within_days = Some(7);
    } else if lower.contains("last month") || lower.contains("this month") {
        parsed.modified_within_days = Some(30);
    }

    for token in trimmed.split_whitespace() {
        let clean = token.trim_matches(|c: char| c == '"' || c == '\'' || c == ',');
        if clean.is_empty() {
            continue;
        }
        let tok_lower = clean.to_ascii_lowercase();

        // Faceted tokens
        if let Some(val) = tok_lower.strip_prefix("tag:") {
            let tag = val.trim_start_matches('#');
            if !tag.is_empty() {
                parsed.tags.push(tag.to_string());
            }
            continue;
        }
        if let Some(tag) = clean.strip_prefix('#') {
            if !tag.is_empty() {
                parsed.tags.push(tag.to_ascii_lowercase());
            }
            continue;
        }
        if let Some(val) = tok_lower.strip_prefix("kind:") {
            if let Some(k) = kind_from_word(val) {
                parsed.kinds.push(k);
            }
            continue;
        }
        if let Some(val) = tok_lower.strip_prefix("ext:") {
            let ext = val.trim_start_matches('.');
            if !ext.is_empty() {
                parsed.extensions.push(ext.to_string());
            }
            continue;
        }
        if let Some(val) = tok_lower.strip_prefix("modified:") {
            match val {
                "today" | "day" => parsed.modified_within_days = Some(1),
                "week" => parsed.modified_within_days = Some(7),
                "month" => parsed.modified_within_days = Some(30),
                _ => {}
            }
            continue;
        }

        // Glob pattern (`*.pdf`, `hero_*.png`)
        if clean.contains('*') || clean.contains('?') {
            parsed.glob_pattern = Some(tok_lower);
            continue;
        }

        // Skip temporal words already consumed above
        if matches!(
            tok_lower.as_str(),
            "today" | "yesterday" | "last" | "this" | "past" | "week" | "month"
        ) && parsed.modified_within_days.is_some()
        {
            continue;
        }

        if STOP_WORDS.contains(&tok_lower.as_str()) {
            continue;
        }

        // Natural-language file kind inference
        if let Some(inferred_kind) = kind_from_word(&tok_lower) {
            if !parsed.kinds.contains(&inferred_kind) {
                parsed.kinds.push(inferred_kind);
            }
            continue;
        }

        parsed.keywords.push(tok_lower);
    }

    parsed
}

fn kind_from_word(word: &str) -> Option<FileKind> {
    match word {
        "image" | "images" | "photo" | "photos" | "picture" | "pictures" => Some(FileKind::Image),
        "pdf" | "pdfs" => Some(FileKind::Pdf),
        "doc" | "docs" | "docx" | "document" | "documents" => Some(FileKind::Document),
        "markdown" | "md" | "notes" => Some(FileKind::Markdown),
        "presentation" | "presentations" | "deck" | "decks" | "slides" | "keynote" => {
            Some(FileKind::Presentation)
        }
        "video" | "videos" | "movie" | "movies" | "clip" | "clips" => Some(FileKind::Video),
        "audio" | "music" | "sound" | "podcast" | "tracks" => Some(FileKind::Audio),
        "3d" | "mesh" | "meshes" | "model" | "models" => Some(FileKind::Model3D),
        "code" | "source" | "script" | "scripts" => Some(FileKind::Code),
        "folder" | "folders" | "directory" => Some(FileKind::Folder),
        "archive" | "archives" | "zip" => Some(FileKind::Archive),
        _ => None,
    }
}

/// Embedded SQLite + FTS5 local metadata & content index with strict memory ceilings
/// (`PRAGMA cache_size = -4000` => 4 MB max SQLite page cache, `mmap_size = 0`).
pub struct SearchIndex {
    conn: Connection,
}

impl SearchIndex {
    pub fn open_default() -> Result<Self> {
        let db_path = crate::projects::user_home_dir()
            .join("Library")
            .join("Application Support")
            .join("Vitro")
            .join("index.sqlite3");
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent)?;
        }
        Self::open_path(&db_path)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    pub fn open_path(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)
            .with_context(|| format!("failed to open SQLite index at {}", path.display()))?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self> {
        // Strict memory bounds: 1 MB page cache, zero mmap bloat, WAL concurrency.
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA cache_size = -1000;
            PRAGMA mmap_size = 0;
            PRAGMA temp_store = FILE;

            CREATE TABLE IF NOT EXISTS files (
                path TEXT PRIMARY KEY,
                parent TEXT NOT NULL,
                name TEXT NOT NULL,
                extension TEXT NOT NULL,
                kind TEXT NOT NULL,
                size_bytes INTEGER NOT NULL,
                modified_ts INTEGER NOT NULL,
                tags TEXT NOT NULL,
                content_snippet TEXT NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS files_fts USING fts5(
                path UNINDEXED,
                name,
                tags,
                content_snippet,
                tokenize = 'unicode61 remove_diacritics 2'
            );

            CREATE INDEX IF NOT EXISTS idx_files_parent ON files(parent);
            CREATE INDEX IF NOT EXISTS idx_files_kind ON files(kind);
            CREATE INDEX IF NOT EXISTS idx_files_modified ON files(modified_ts);
            ",
        )
        .context("failed to initialize Vitro SQLite FTS5 schema")?;
        Ok(Self { conn })
    }

    /// Extract a bounded UTF-8 text excerpt (max 8 KB) for FTS indexing without loading huge files.
    fn extract_snippet(entry: &FileEntry) -> String {
        if entry.is_dir {
            return String::new();
        }
        let text_like = matches!(
            entry.kind,
            FileKind::Markdown | FileKind::Code | FileKind::Document
        ) && entry.extension != "docx"
            && entry.extension != "pages";
        if !text_like || entry.size_bytes == 0 {
            return String::new();
        }
        let Ok(file) = fs::File::open(&entry.path) else {
            return String::new();
        };
        let mut buf = Vec::with_capacity(8192.min(entry.size_bytes as usize));
        if file.take(8192).read_to_end(&mut buf).is_err() {
            return String::new();
        }
        String::from_utf8_lossy(&buf)
            .replace('\0', " ")
            .chars()
            .take(2048)
            .collect()
    }

    /// Index a batch of directory entries transactionally.
    pub fn upsert_entries(&mut self, entries: &[FileEntry]) -> Result<usize> {
        let tx = self.conn.transaction()?;
        let mut count = 0usize;
        {
            let mut del_fts = tx.prepare_cached("DELETE FROM files_fts WHERE path = ?1")?;
            let mut ins_file = tx.prepare_cached(
                "INSERT OR REPLACE INTO files
                 (path, parent, name, extension, kind, size_bytes, modified_ts, tags, content_snippet)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            let mut ins_fts = tx.prepare_cached(
                "INSERT INTO files_fts (path, name, tags, content_snippet)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;

            for entry in entries {
                let path_str = entry.path.to_string_lossy();
                let parent_str = entry
                    .path
                    .parent()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let kind_str = kind_to_db(entry.kind);
                let modified_ts = entry.modified.map(|t| t.timestamp()).unwrap_or(0);
                let tags_text = entry
                    .tags
                    .iter()
                    .map(|t| t.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                let snippet = Self::extract_snippet(entry);

                ins_file.execute(params![
                    path_str.as_ref(),
                    parent_str,
                    entry.name,
                    entry.extension,
                    kind_str,
                    entry.size_bytes as i64,
                    modified_ts,
                    tags_text,
                    snippet,
                ])?;
                del_fts.execute(params![path_str.as_ref()])?;
                ins_fts.execute(params![path_str.as_ref(), entry.name, tags_text, snippet])?;
                count += 1;
            }
        }
        tx.commit()?;
        Ok(count)
    }

    /// Execute a hybrid natural-language / faceted / FTS5 search query.
    pub fn query(&self, raw_query: &str, limit: usize) -> Result<Vec<SearchHit>> {
        let parsed = parse_hybrid_query(raw_query);
        if parsed.raw.is_empty() {
            return Ok(Vec::new());
        }

        let mut where_clauses: Vec<String> = Vec::new();
        let mut binds: Vec<rusqlite::types::Value> = Vec::new();

        // Build FTS5 match clause if keywords or tags are present.
        let mut fts_terms: Vec<String> = Vec::new();
        for kw in &parsed.keywords {
            let safe: String = kw
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if !safe.is_empty() {
                fts_terms.push(format!("{safe}*"));
            }
        }
        for tag in &parsed.tags {
            let safe: String = tag.chars().filter(|c| c.is_alphanumeric()).collect();
            if !safe.is_empty() {
                fts_terms.push(format!("tags:{safe}*"));
            }
        }

        let use_fts = !fts_terms.is_empty();
        if use_fts {
            binds.push(rusqlite::types::Value::Text(fts_terms.join(" AND ")));
            where_clauses.push(format!("files_fts MATCH ?{}", binds.len()));
        }

        if !parsed.kinds.is_empty() {
            let placeholders: Vec<String> = parsed
                .kinds
                .iter()
                .map(|k| {
                    binds.push(rusqlite::types::Value::Text(kind_to_db(*k).to_string()));
                    format!("?{}", binds.len())
                })
                .collect();
            where_clauses.push(format!("f.kind IN ({})", placeholders.join(",")));
        }

        if !parsed.extensions.is_empty() {
            let placeholders: Vec<String> = parsed
                .extensions
                .iter()
                .map(|ext| {
                    binds.push(rusqlite::types::Value::Text(ext.clone()));
                    format!("?{}", binds.len())
                })
                .collect();
            where_clauses.push(format!("f.extension IN ({})", placeholders.join(",")));
        }

        if let Some(days) = parsed.modified_within_days {
            let cutoff = (Utc::now() - chrono::Duration::days(days)).timestamp();
            binds.push(rusqlite::types::Value::Integer(cutoff));
            where_clauses.push(format!("f.modified_ts >= ?{}", binds.len()));
        }

        if let Some(glob) = &parsed.glob_pattern {
            binds.push(rusqlite::types::Value::Text(glob.clone()));
            where_clauses.push(format!("lower(f.name) GLOB ?{}", binds.len()));
        }

        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        binds.push(rusqlite::types::Value::Integer(limit.max(1) as i64));
        let limit_idx = binds.len();

        let sql = if use_fts {
            format!(
                "SELECT f.path, f.name, f.kind, f.size_bytes, f.modified_ts, f.tags,
                        substr(f.content_snippet, 1, 160), bm25(files_fts) AS rank
                 FROM files_fts
                 JOIN files f ON f.path = files_fts.path
                 {where_sql}
                 ORDER BY rank ASC, f.modified_ts DESC
                 LIMIT ?{limit_idx}"
            )
        } else {
            format!(
                "SELECT f.path, f.name, f.kind, f.size_bytes, f.modified_ts, f.tags,
                        substr(f.content_snippet, 1, 160), 0.0 AS rank
                 FROM files f
                 {where_sql}
                 ORDER BY f.modified_ts DESC
                 LIMIT ?{limit_idx}"
            )
        };

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(binds.iter()), |row| {
            let path: String = row.get(0)?;
            let name: String = row.get(1)?;
            let kind_str: String = row.get(2)?;
            let size_bytes: i64 = row.get(3)?;
            let modified_ts: i64 = row.get(4)?;
            let tags_text: String = row.get(5)?;
            let snippet: String = row.get(6)?;
            let score: f64 = row.get(7)?;
            Ok(SearchHit {
                path: PathBuf::from(path),
                name,
                kind: kind_from_db(&kind_str),
                size_bytes: size_bytes.max(0) as u64,
                modified_ts,
                tags_text,
                snippet,
                score,
            })
        })?;

        let mut hits = Vec::new();
        for hit in rows.flatten() {
            hits.push(hit);
        }
        Ok(hits)
    }

    pub fn indexed_count(&self) -> usize {
        self.conn
            .query_row("SELECT COUNT(*) FROM files", [], |row| row.get::<_, i64>(0))
            .unwrap_or(0)
            .max(0) as usize
    }
}

fn kind_to_db(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Folder => "folder",
        FileKind::Image => "image",
        FileKind::Pdf => "pdf",
        FileKind::Document => "document",
        FileKind::Markdown => "markdown",
        FileKind::Code => "code",
        FileKind::Model3D => "model3d",
        FileKind::Video => "video",
        FileKind::Audio => "audio",
        FileKind::Archive => "archive",
        FileKind::Presentation => "presentation",
        FileKind::Other => "other",
    }
}

fn kind_from_db(raw: &str) -> FileKind {
    match raw {
        "folder" => FileKind::Folder,
        "image" => FileKind::Image,
        "pdf" => FileKind::Pdf,
        "document" => FileKind::Document,
        "markdown" => FileKind::Markdown,
        "code" => FileKind::Code,
        "model3d" => FileKind::Model3D,
        "video" => FileKind::Video,
        "audio" => FileKind::Audio,
        "archive" => FileKind::Archive,
        "presentation" => FileKind::Presentation,
        _ => FileKind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FinderTag, TagColor};

    #[test]
    fn parses_natural_language_and_faceted_queries() {
        let q = parse_hybrid_query("find presentations with blue graphics from last week");
        assert_eq!(q.kinds, vec![FileKind::Presentation]);
        assert_eq!(q.modified_within_days, Some(7));
        assert_eq!(q.keywords, vec!["blue", "graphics"]);

        let q2 = parse_hybrid_query("tag:#Design kind:pdf *.pdf");
        assert_eq!(q2.tags, vec!["design"]);
        assert_eq!(q2.kinds, vec![FileKind::Pdf]);
        assert_eq!(q2.glob_pattern.as_deref(), Some("*.pdf"));
    }

    #[test]
    fn indexes_and_searches_with_sqlite_fts5() {
        let mut idx = SearchIndex::open_in_memory().expect("open fts5");
        let now = Utc::now();
        let entries = vec![
            FileEntry {
                path: PathBuf::from("/tmp/Q4_Blue_Graphics.key"),
                name: "Q4_Blue_Graphics.key".to_string(),
                extension: "key".to_string(),
                is_dir: false,
                is_hidden: false,
                is_symlink: false,
                size_bytes: 4_200_000,
                child_count: None,
                kind: FileKind::Presentation,
                created: Some(now),
                modified: Some(now),
                accessed: Some(now),
                tags: vec![FinderTag::new("Design", TagColor::Blue)],
            },
            FileEntry {
                path: PathBuf::from("/tmp/budget_old.pdf"),
                name: "budget_old.pdf".to_string(),
                extension: "pdf".to_string(),
                is_dir: false,
                is_hidden: false,
                is_symlink: false,
                size_bytes: 120_000,
                child_count: None,
                kind: FileKind::Pdf,
                created: Some(now - chrono::Duration::days(45)),
                modified: Some(now - chrono::Duration::days(45)),
                accessed: Some(now),
                tags: Vec::new(),
            },
        ];

        assert_eq!(idx.upsert_entries(&entries).expect("upsert"), 2);
        assert_eq!(idx.indexed_count(), 2);

        let hits = idx
            .query("find presentations with blue graphics from last week", 10)
            .expect("query");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "Q4_Blue_Graphics.key");

        let tag_hits = idx.query("tag:#Design", 10).expect("tag query");
        assert_eq!(tag_hits.len(), 1);
        assert_eq!(tag_hits[0].name, "Q4_Blue_Graphics.key");
    }
}
