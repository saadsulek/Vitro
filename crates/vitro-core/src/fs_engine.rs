use crate::model::{FileEntry, FileKind, FilterChip, SortDirection, SortField};
use crate::tags::read_finder_tags;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use std::ffi::CString;
use std::fs::{self, File};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use zip::write::SimpleFileOptions;

/// Maximum direct children inspected per subfolder when computing "deck stack" counts,
/// keeping large directory listings instantaneous.
const MAX_SUBFOLDER_COUNT_SCAN: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskSpace {
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub available_bytes: u64,
}

fn system_time_to_utc(time: io::Result<SystemTime>) -> Option<DateTime<Utc>> {
    time.ok().map(DateTime::<Utc>::from)
}

fn count_visible_children(dir: &Path) -> Option<usize> {
    let entries = fs::read_dir(dir).ok()?;
    let mut count = 0usize;
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str()
            && name.starts_with('.')
        {
            continue;
        }
        count += 1;
        if count >= MAX_SUBFOLDER_COUNT_SCAN {
            break;
        }
    }
    Some(count)
}

/// Lightweight single-path inspection for global search results (skips subfolder child scan
/// and xattr reads so hydrating dozens of Spotlight hits takes sub-millisecond time).
pub fn inspect_entry_fast(path: &Path) -> Result<FileEntry> {
    let symlink_meta = fs::symlink_metadata(path)
        .with_context(|| format!("failed to stat {}", path.display()))?;
    let is_symlink = symlink_meta.file_type().is_symlink();
    let meta = fs::metadata(path).unwrap_or(symlink_meta);
    let is_dir = meta.is_dir();

    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.display().to_string());
    let is_hidden = name.starts_with('.');
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let kind = FileKind::from_path(path, is_dir);

    Ok(FileEntry {
        path: path.to_path_buf(),
        name,
        extension,
        is_dir,
        is_hidden,
        is_symlink,
        size_bytes: if is_dir { 0 } else { meta.len() },
        child_count: None,
        kind,
        created: system_time_to_utc(meta.created()),
        modified: system_time_to_utc(meta.modified()),
        accessed: system_time_to_utc(meta.accessed()),
        tags: Vec::new(),
    })
}

/// Inspect a single path and build a `FileEntry` including macOS Finder tags.
pub fn inspect_entry(path: &Path) -> Result<FileEntry> {
    let symlink_meta = fs::symlink_metadata(path)
        .with_context(|| format!("failed to stat {}", path.display()))?;
    let is_symlink = symlink_meta.file_type().is_symlink();
    let meta = fs::metadata(path).unwrap_or(symlink_meta);
    let is_dir = meta.is_dir();

    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.display().to_string());
    let is_hidden = name.starts_with('.');
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let kind = FileKind::from_path(path, is_dir);
    let child_count = if is_dir {
        count_visible_children(path)
    } else {
        None
    };

    Ok(FileEntry {
        path: path.to_path_buf(),
        name,
        extension,
        is_dir,
        is_hidden,
        is_symlink,
        size_bytes: if is_dir { 0 } else { meta.len() },
        child_count,
        kind,
        created: system_time_to_utc(meta.created()),
        modified: system_time_to_utc(meta.modified()),
        accessed: system_time_to_utc(meta.accessed()),
        tags: read_finder_tags(path),
    })
}

/// Read, filter, and sort entries in `dir` with folders grouped first.
pub fn read_directory(
    dir: &Path,
    show_hidden: bool,
    filters: &[FilterChip],
    sort_field: SortField,
    sort_direction: SortDirection,
) -> Result<Vec<FileEntry>> {
    read_directory_with_options(dir, show_hidden, filters, sort_field, sort_direction, true)
}

/// Read, filter, and sort entries in `dir` with configurable folder grouping.
pub fn read_directory_with_options(
    dir: &Path,
    show_hidden: bool,
    filters: &[FilterChip],
    sort_field: SortField,
    sort_direction: SortDirection,
    folders_first: bool,
) -> Result<Vec<FileEntry>> {
    let read_dir =
        fs::read_dir(dir).with_context(|| format!("failed to read directory {}", dir.display()))?;

    let mut entries = Vec::new();
    for item in read_dir.flatten() {
        let path = item.path();
        let Ok(entry) = inspect_entry(&path) else {
            continue;
        };
        if !show_hidden && entry.is_hidden {
            continue;
        }
        if !filters.is_empty() && !filters.iter().all(|chip| chip.matches(&entry)) {
            continue;
        }
        entries.push(entry);
    }

    sort_entries_with_options(&mut entries, sort_field, sort_direction, folders_first);
    Ok(entries)
}

pub fn sort_entries(entries: &mut [FileEntry], field: SortField, direction: SortDirection) {
    sort_entries_with_options(entries, field, direction, true);
}

pub fn sort_entries_with_options(
    entries: &mut [FileEntry],
    field: SortField,
    direction: SortDirection,
    folders_first: bool,
) {
    entries.sort_by(|a, b| {
        if folders_first {
            let dir_ord = b.is_dir.cmp(&a.is_dir);
            if dir_ord != std::cmp::Ordering::Equal {
                return dir_ord;
            }
        }
        let ord = match field {
            SortField::Name => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()),
            SortField::Modified => a.modified.cmp(&b.modified),
            SortField::Size => a.size_bytes.cmp(&b.size_bytes),
            SortField::Kind => a.kind.display_name().cmp(b.kind.display_name()),
        };
        match direction {
            SortDirection::Ascending => ord,
            SortDirection::Descending => ord.reverse(),
        }
    });
}

/// Query free and total filesystem capacity using POSIX `statvfs`.
pub fn query_disk_space(path: &Path) -> Option<DiskSpace> {
    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut stats) };
    if rc != 0 {
        return None;
    }
    let block_size = if stats.f_frsize > 0 {
        stats.f_frsize as u64
    } else {
        stats.f_bsize as u64
    };
    Some(DiskSpace {
        total_bytes: (stats.f_blocks as u64).saturating_mul(block_size),
        free_bytes: (stats.f_bfree as u64).saturating_mul(block_size),
        available_bytes: (stats.f_bavail as u64).saturating_mul(block_size),
    })
}

/// Generate a collision-free target path (`name copy.ext`, `name copy 2.ext`, ...).
pub fn unique_destination(dir: &Path, desired_name: &str) -> PathBuf {
    let candidate = dir.join(desired_name);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(desired_name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(desired_name);
    let ext = path.extension().and_then(|e| e.to_str());

    for n in 1..10_000 {
        let next_name = match (n, ext) {
            (1, Some(ext)) => format!("{stem} copy.{ext}"),
            (1, None) => format!("{stem} copy"),
            (k, Some(ext)) => format!("{stem} copy {k}.{ext}"),
            (k, None) => format!("{stem} copy {k}"),
        };
        let next = dir.join(next_name);
        if !next.exists() {
            return next;
        }
    }
    candidate
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if ty.is_symlink() {
            if let Ok(target) = fs::read_link(entry.path()) {
                let _ = std::os::unix::fs::symlink(target, &dst_path);
            }
        } else if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &dst_path)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), &dst_path)?;
        }
    }
    Ok(())
}

fn is_same_or_descendant(src: &Path, target_dir: &Path) -> bool {
    let src_canon = fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let dst_canon = fs::canonicalize(target_dir).unwrap_or_else(|_| target_dir.to_path_buf());
    dst_canon == src_canon || dst_canon.starts_with(&src_canon)
}

/// Copy a file or directory into `target_dir` using a collision-safe name.
pub fn copy_entry(src: &Path, target_dir: &Path) -> Result<PathBuf> {
    if src.is_dir() && is_same_or_descendant(src, target_dir) {
        anyhow::bail!("cannot copy a folder into itself");
    }
    let name = src
        .file_name()
        .and_then(|n| n.to_str())
        .context("source path missing filename")?;
    let dst = unique_destination(target_dir, name);
    if src.is_dir() {
        copy_dir_recursive(src, &dst)?;
    } else {
        fs::copy(src, &dst)
            .with_context(|| format!("failed to copy {} to {}", src.display(), dst.display()))?;
    }
    Ok(dst)
}

/// Duplicate a file or directory alongside itself.
pub fn duplicate_entry(src: &Path) -> Result<PathBuf> {
    let parent = src.parent().context("entry has no parent directory")?;
    copy_entry(src, parent)
}

/// Move a file or directory into `target_dir` (falls back to copy+remove across filesystems).
pub fn move_entry(src: &Path, target_dir: &Path) -> Result<PathBuf> {
    if src.is_dir() && is_same_or_descendant(src, target_dir) {
        anyhow::bail!("cannot move a folder into itself");
    }
    let name = src
        .file_name()
        .and_then(|n| n.to_str())
        .context("source path missing filename")?;
    let dst = unique_destination(target_dir, name);
    if fs::rename(src, &dst).is_ok() {
        return Ok(dst);
    }
    if src.is_dir() {
        copy_dir_recursive(src, &dst)?;
        fs::remove_dir_all(src)?;
    } else {
        fs::copy(src, &dst)?;
        fs::remove_file(src)?;
    }
    Ok(dst)
}

/// Rename an entry in-place within its parent directory (supports case-only renames on APFS).
pub fn rename_entry(src: &Path, new_name: &str) -> Result<PathBuf> {
    let trimmed = new_name.trim();
    anyhow::ensure!(!trimmed.is_empty(), "new filename cannot be empty");
    anyhow::ensure!(
        !trimmed.contains('/') && !trimmed.contains('\0'),
        "filename cannot contain path separators"
    );
    let parent = src.parent().context("entry has no parent directory")?;
    let dst = parent.join(trimmed);
    let is_case_only = src
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|old| old.eq_ignore_ascii_case(trimmed) && old != trimmed);
    if !is_case_only {
        anyhow::ensure!(!dst.exists(), "a file named '{}' already exists", trimmed);
    }
    fs::rename(src, &dst)
        .with_context(|| format!("failed to rename {} to {}", src.display(), dst.display()))?;
    Ok(dst)
}

/// Create a new folder inside `parent` with collision-safe naming.
pub fn create_folder(parent: &Path, name: &str) -> Result<PathBuf> {
    let dst = unique_destination(parent, name);
    fs::create_dir_all(&dst)
        .with_context(|| format!("failed to create folder {}", dst.display()))?;
    Ok(dst)
}

/// Move an entry to the native macOS Trash via `NSFileManager::trashItemAtURL`
/// (in-process, fast, requires no AppleScript/Finder Automation permissions).
#[cfg(target_os = "macos")]
pub fn trash_entry(path: &Path) -> Result<()> {
    use trash::macos::{DeleteMethod, TrashContextExtMacos};
    let mut ctx = trash::TrashContext::new();
    ctx.set_delete_method(DeleteMethod::NsFileManager);
    ctx.delete(path)
        .with_context(|| format!("failed to move {} to Trash", path.display()))
}

#[cfg(not(target_os = "macos"))]
pub fn trash_entry(path: &Path) -> Result<()> {
    trash::delete(path).with_context(|| format!("failed to move {} to Trash", path.display()))
}

fn add_path_to_zip<W: io::Write + io::Seek>(
    zip: &mut zip::ZipWriter<W>,
    root: &Path,
    current: &Path,
    options: SimpleFileOptions,
) -> Result<()> {
    let meta = fs::symlink_metadata(current)
        .with_context(|| format!("failed to inspect {}", current.display()))?;
    let ft = meta.file_type();
    if ft.is_symlink() {
        return Ok(());
    }
    let rel = current
        .strip_prefix(root)
        .unwrap_or(current)
        .to_string_lossy()
        .into_owned();

    if ft.is_dir() {
        if !rel.is_empty() {
            zip.add_directory(format!("{rel}/"), options)?;
        }
        for entry in fs::read_dir(current)? {
            let entry = entry?;
            add_path_to_zip(zip, root, &entry.path(), options)?;
        }
    } else if ft.is_file() {
        zip.start_file(rel, options)?;
        let mut f = File::open(current)?;
        io::copy(&mut f, zip)?;
    }
    Ok(())
}

/// Compress a file or directory into a sibling `.zip` archive (streaming I/O).
pub fn compress_to_zip(src: &Path) -> Result<PathBuf> {
    let parent = src.parent().context("entry has no parent directory")?;
    let stem = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Archive");
    let dst = unique_destination(parent, &format!("{stem}.zip"));
    let result: Result<()> = (|| {
        let file = File::create(&dst)
            .with_context(|| format!("failed to create zip archive {}", dst.display()))?;
        let mut writer = zip::ZipWriter::new(file);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        add_path_to_zip(&mut writer, parent, src, options)?;
        writer.finish()?;
        Ok(())
    })();
    if let Err(err) = result {
        let _ = fs::remove_file(&dst);
        return Err(err);
    }
    Ok(dst)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn scans_filters_copies_renames_and_zips_entries() {
        let tmp = TempDir::new().expect("temp dir");
        let root = tmp.path();

        let sub = create_folder(root, "Campaign Assets").expect("create folder");
        fs::write(sub.join("poster.png"), b"png-data").expect("write png");
        fs::write(root.join("brief.pdf"), b"%PDF-1.4").expect("write pdf");
        fs::write(root.join(".hidden"), b"secret").expect("write hidden");

        let all = read_directory(root, false, &[], SortField::Name, SortDirection::Ascending)
            .expect("read dir");
        assert_eq!(all.len(), 2);
        assert!(all[0].is_dir);
        assert_eq!(all[0].child_count, Some(1));
        assert_eq!(all[1].name, "brief.pdf");

        let only_pdfs = read_directory(
            root,
            false,
            &[FilterChip::Pdfs],
            SortField::Name,
            SortDirection::Ascending,
        )
        .expect("read filtered");
        assert_eq!(only_pdfs.len(), 1);
        assert_eq!(only_pdfs[0].name, "brief.pdf");

        let dup = duplicate_entry(&root.join("brief.pdf")).expect("duplicate");
        assert_eq!(dup.file_name().unwrap(), "brief copy.pdf");

        let renamed = rename_entry(&dup, "deck.pdf").expect("rename");
        assert_eq!(renamed.file_name().unwrap(), "deck.pdf");
        // Case-only rename must succeed even on case-insensitive APFS.
        let case_renamed = rename_entry(&renamed, "Deck.pdf").expect("case-only rename");
        assert_eq!(case_renamed.file_name().unwrap(), "Deck.pdf");

        let archive = compress_to_zip(&case_renamed).expect("zip");
        assert!(archive.exists());
        assert!(fs::metadata(&archive).unwrap().len() > 0);

        // Compressing a folder with an empty subdir and dangling symlink must succeed.
        let nested = create_folder(&sub, "Nested").expect("create nested");
        let _ = std::os::unix::fs::symlink(root.join("nonexistent"), sub.join("broken_link"));
        let folder_zip = compress_to_zip(&sub).expect("zip folder with symlink and empty dir");
        assert!(folder_zip.exists());
        assert!(fs::metadata(&folder_zip).unwrap().len() > 0);

        // Trash non-existent path returns a clean Err rather than panicking.
        assert!(trash_entry(&root.join("does_not_exist")).is_err());

        let space = query_disk_space(root).expect("disk space");
        assert!(space.total_bytes > 0);

        // Guard: copying or moving a folder into itself or a child must fail cleanly.
        assert!(copy_entry(&sub, &sub).is_err());
        assert!(copy_entry(&sub, &nested).is_err());
        assert!(move_entry(&sub, &nested).is_err());
    }
}
