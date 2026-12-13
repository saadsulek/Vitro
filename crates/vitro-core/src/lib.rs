pub mod activity;
pub mod cache;
pub mod fs_engine;
pub mod model;
pub mod projects;
pub mod search;
pub mod settings;
pub mod shortcuts;
pub mod tabs;
pub mod tags;
pub mod watcher;

pub use activity::{ActivityEvent, ActivityKind, build_file_timeline};
pub use cache::ByteLruCache;
pub use fs_engine::{
    DiskSpace, compress_to_zip, copy_entry, create_folder, duplicate_entry, inspect_entry,
    inspect_entry_fast, move_entry, query_disk_space, read_directory, read_directory_with_options,
    rename_entry, trash_entry,
};
pub use model::{
    FileEntry, FileKind, FilterChip, FinderTag, SmartCollection, SortDirection, SortField,
    StatusTag, TagColor, ViewMode, WorkspaceProject, format_bytes,
};
pub use projects::{QuickAccessItem, WorkspaceStore, default_quick_access};
pub use search::{ParsedQuery, SearchHit, SearchIndex, parse_hybrid_query};
pub use settings::{
    AppSettings, DEFAULT_INSPECTOR_WIDTH, DEFAULT_SIDEBAR_WIDTH, FolderIconOverride, ListDensity,
    MAX_INSPECTOR_WIDTH, MAX_SIDEBAR_WIDTH, MIN_INSPECTOR_WIDTH, MIN_SIDEBAR_WIDTH,
    SearchScopeSetting, SettingsStore, StartupLocation, ThemeMode, folder_icons_dir,
};
pub use shortcuts::{ShortcutAction, ShortcutCategory, format_shortcut_display};
pub use tabs::{TabId, TabManager, TabState};
pub use tags::{read_finder_tags, toggle_finder_tag, write_finder_tags};
pub use watcher::{DirectoryWatcher, WatchEvent};
