use objc2_foundation::{NSArray, NSString};
use std::collections::HashSet;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use vitro_core::{FileEntry, FileKind, inspect_entry_fast, parse_hybrid_query};

const K_MD_QUERY_SYNCHRONOUS: usize = 1;

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn MDQueryCreate(
        allocator: *const c_void,
        query_string: *const c_void,
        value_list_attrs: *const c_void,
        sorting_attrs: *const c_void,
    ) -> *mut c_void;
    fn MDQuerySetMaxCount(query: *mut c_void, size: isize);
    fn MDQuerySetSearchScope(
        query: *mut c_void,
        scope_directories: *const c_void,
        scope_options: u32,
    );
    fn MDQueryExecute(query: *mut c_void, option_flags: usize) -> u8;
    fn MDQueryStop(query: *mut c_void);
    fn MDQueryGetResultCount(query: *mut c_void) -> isize;
    fn MDQueryGetResultAtIndex(query: *mut c_void, idx: isize) -> *const c_void;
    fn MDItemCopyAttribute(item: *const c_void, name: *const c_void) -> *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(cf: *const c_void);
}

struct OwnedCf(*const c_void);

impl Drop for OwnedCf {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) };
        }
    }
}

fn escape_md_literal(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\0' | '\n' | '\r' => {}
            _ => out.push(ch),
        }
    }
    out
}

fn spotlight_uti_for_kind(kind: FileKind) -> Option<&'static str> {
    match kind {
        FileKind::Folder => Some("public.folder"),
        FileKind::Image => Some("public.image"),
        FileKind::Pdf => Some("com.adobe.pdf"),
        FileKind::Document => Some("public.text"),
        FileKind::Markdown => Some("net.daringfireball.markdown"),
        FileKind::Code => Some("public.source-code"),
        FileKind::Model3D => Some("public.3d-content"),
        FileKind::Video => Some("public.movie"),
        FileKind::Audio => Some("public.audio"),
        FileKind::Archive => Some("public.archive"),
        FileKind::Presentation => Some("public.presentation"),
        FileKind::Other => None,
    }
}

/// Build a native macOS Spotlight `MDQuery` predicate string from a hybrid query.
pub fn build_spotlight_predicate(raw_query: &str) -> Option<String> {
    let trimmed = raw_query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = parse_hybrid_query(trimmed);
    let mut clauses: Vec<String> = Vec::new();

    for kw in &parsed.keywords {
        let esc = escape_md_literal(kw);
        if !esc.is_empty() {
            clauses.push(format!("kMDItemFSName == \"*{esc}*\"cd"));
        }
    }

    if let Some(glob) = &parsed.glob_pattern {
        let esc = escape_md_literal(glob);
        if !esc.is_empty() {
            clauses.push(format!("kMDItemFSName == \"{esc}\"cd"));
        }
    }

    if !parsed.extensions.is_empty() {
        let ext_clauses: Vec<String> = parsed
            .extensions
            .iter()
            .filter_map(|ext| {
                let esc = escape_md_literal(ext);
                (!esc.is_empty()).then(|| format!("kMDItemFSName == \"*.{esc}\"cd"))
            })
            .collect();
        if !ext_clauses.is_empty() {
            clauses.push(format!("({})", ext_clauses.join(" || ")));
        }
    }

    if !parsed.kinds.is_empty() {
        let kind_clauses: Vec<String> = parsed
            .kinds
            .iter()
            .filter_map(|&k| {
                spotlight_uti_for_kind(k)
                    .map(|uti| format!("kMDItemContentTypeTree == \"{uti}\""))
            })
            .collect();
        if !kind_clauses.is_empty() {
            clauses.push(format!("({})", kind_clauses.join(" || ")));
        }
    }

    for tag in &parsed.tags {
        let esc = escape_md_literal(tag);
        if !esc.is_empty() {
            clauses.push(format!("kMDItemUserTags == \"{esc}\"cd"));
        }
    }

    if let Some(days) = parsed.modified_within_days {
        clauses.push(format!("kMDItemFSContentChangeDate >= $time.today(-{days})"));
    }

    if clauses.is_empty() {
        let esc = escape_md_literal(trimmed);
        if esc.is_empty() {
            return None;
        }
        clauses.push(format!("kMDItemFSName == \"*{esc}*\"cd"));
    }

    Some(clauses.join(" && "))
}

fn is_noisy_path(path_str: &str) -> bool {
    path_str.contains("/Library/Caches/")
        || path_str.contains("/Library/Containers/")
        || path_str.contains("/Library/Group Containers/")
        || path_str.contains("/Library/Application Support/")
        || path_str.contains("/Library/Developer/Xcode/DerivedData/")
        || path_str.contains("/node_modules/")
        || path_str.contains("/.git/")
        || path_str.contains("/target/debug/")
        || path_str.contains("/target/release/")
        || path_str.contains("/.Trash/")
}

fn score_candidate(
    path: &Path,
    name_low: &str,
    query_low: &str,
    keywords: &[String],
    current_dir: &Path,
    is_dir: bool,
) -> i32 {
    let mut score: i32 = 0;
    let stem_low = path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    if name_low == query_low {
        score += 1000;
    } else if stem_low == query_low {
        score += 820;
    } else if name_low.starts_with(query_low) {
        score += 620;
    } else if name_low.contains(query_low) {
        score += 360;
    }

    for kw in keywords {
        if name_low == kw.as_str() {
            score += 400;
        } else if name_low.starts_with(kw.as_str()) {
            score += 260;
        } else if name_low.contains(&format!("_{kw}"))
            || name_low.contains(&format!("-{kw}"))
            || name_low.contains(&format!(" {kw}"))
        {
            score += 180;
        } else if name_low.contains(kw.as_str()) {
            score += 110;
        }
    }

    if path.parent() == Some(current_dir) {
        score += 260;
    } else if path.starts_with(current_dir) {
        score += 120;
    }

    if is_dir && score >= 300 {
        score += 45;
    }

    let path_str = path.to_string_lossy();
    if is_noisy_path(&path_str) {
        score -= 550;
    }

    // Prefer shallower, user-facing paths over deeply nested internals.
    let depth = path.components().count() as i32;
    score -= (depth * 8).min(120);

    score
}

fn build_fast_entry(path: &Path) -> Option<FileEntry> {
    inspect_entry_fast(path).ok()
}

/// Execute an in-process native macOS Spotlight (`MDQuery`) global search across files and folders.
/// Zero subprocess overhead, strictly bounded result count, and relevance-ranked for instant navigation.
pub fn spotlight_search(
    raw_query: &str,
    scope_roots: &[PathBuf],
    current_dir: &Path,
    limit: usize,
    exclude_noisy: bool,
) -> Vec<FileEntry> {
    let Some(predicate) = build_spotlight_predicate(raw_query) else {
        return Vec::new();
    };

    let fetch_cap = (limit * 3).clamp(90, 240);
    let ns_query = NSString::from_str(&predicate);
    let ns_path_attr = NSString::from_str("kMDItemPath");
    let value_attrs = NSArray::from_retained_slice(std::slice::from_ref(&ns_path_attr));

    let query_ptr = unsafe {
        MDQueryCreate(
            std::ptr::null(),
            (&*ns_query as *const NSString).cast::<c_void>(),
            (&*value_attrs as *const NSArray<NSString>).cast::<c_void>(),
            std::ptr::null(),
        )
    };
    if query_ptr.is_null() {
        return Vec::new();
    }
    let _query_guard = OwnedCf(query_ptr.cast_const());

    unsafe {
        MDQuerySetMaxCount(query_ptr, fetch_cap as isize);
    }

    if !scope_roots.is_empty() {
        let ns_scopes: Vec<_> = scope_roots
            .iter()
            .map(|p| NSString::from_str(&p.to_string_lossy()))
            .collect();
        let scopes_arr = NSArray::from_retained_slice(&ns_scopes);
        unsafe {
            MDQuerySetSearchScope(
                query_ptr,
                (&*scopes_arr as *const NSArray<NSString>).cast::<c_void>(),
                0,
            );
        }
    }

    let ok = unsafe { MDQueryExecute(query_ptr, K_MD_QUERY_SYNCHRONOUS) };
    if ok == 0 {
        return Vec::new();
    }

    let count = unsafe { MDQueryGetResultCount(query_ptr) }.max(0) as usize;
    let mut raw_paths: Vec<PathBuf> = Vec::with_capacity(count.min(fetch_cap));
    let mut seen: HashSet<PathBuf> = HashSet::with_capacity(count.min(fetch_cap));

    for idx in 0..count.min(fetch_cap) {
        let item_ptr = unsafe { MDQueryGetResultAtIndex(query_ptr, idx as isize) };
        if item_ptr.is_null() {
            continue;
        }
        let attr_ptr = unsafe {
            MDItemCopyAttribute(
                item_ptr,
                (&*ns_path_attr as *const NSString).cast::<c_void>(),
            )
        };
        if attr_ptr.is_null() {
            continue;
        }
        let _attr_guard = OwnedCf(attr_ptr);
        let ns_path: &NSString = unsafe { &*(attr_ptr.cast::<NSString>()) };
        let path = PathBuf::from(ns_path.to_string());
        if seen.insert(path.clone()) {
            raw_paths.push(path);
        }
    }

    unsafe {
        MDQueryStop(query_ptr);
    }

    let query_low = raw_query.trim().to_ascii_lowercase();
    let parsed = parse_hybrid_query(raw_query);

    let mut scored: Vec<(i32, FileEntry)> = Vec::with_capacity(raw_paths.len());
    for path in raw_paths {
        if exclude_noisy && is_noisy_path(&path.to_string_lossy()) {
            continue;
        }
        let Some(entry) = build_fast_entry(&path) else {
            continue;
        };
        if entry.is_hidden && !query_low.starts_with('.') {
            continue;
        }
        let name_low = entry.name.to_ascii_lowercase();
        let score = score_candidate(
            &entry.path,
            &name_low,
            &query_low,
            &parsed.keywords,
            current_dir,
            entry.is_dir,
        );
        scored.push((score, entry));
    }

    scored.sort_by(|(sa, a), (sb, b)| {
        sb.cmp(sa)
            .then_with(|| b.modified.cmp(&a.modified))
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });

    scored.into_iter().take(limit).map(|(_, e)| e).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_safe_spotlight_predicates() {
        let p = build_spotlight_predicate("SpendLite").expect("predicate");
        assert!(p.contains("kMDItemFSName == \"*spendlite*\"cd"));

        let faceted = build_spotlight_predicate("kind:pdf ext:pdf modified:week report")
            .expect("faceted predicate");
        assert!(faceted.contains("com.adobe.pdf"));
        assert!(faceted.contains("*.pdf"));
        assert!(faceted.contains("$time.today(-7)"));

        let escaped = build_spotlight_predicate("foo\"bar\\baz").expect("escaped");
        assert!(escaped.contains("foo\\\"bar\\\\baz"));
    }

    #[test]
    fn executes_native_spotlight_query_without_panicking() {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"));
        let results = spotlight_search("Cargo.toml", std::slice::from_ref(&home), &home, 20, true);
        // Should return swiftly and cleanly; every returned item must exist on disk.
        for entry in &results {
            assert!(entry.path.exists());
        }
    }
}
