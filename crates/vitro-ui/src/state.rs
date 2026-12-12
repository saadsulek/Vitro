use crate::theme::VitroTheme;
use gpui::{
    Context, FocusHandle, Pixels, Point, RenderImage, UniformListScrollHandle, Window, actions,
};
use image::{Frame, RgbaImage};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use smallvec::smallvec;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use vitro_core::{
    ActivityEvent, ByteLruCache, DirectoryWatcher, DiskSpace, FileEntry, FileKind, FilterChip,
    QuickAccessItem, SearchHit, SearchIndex, SmartCollection, SortDirection, SortField,
    StatusTag, TabManager, TagColor, ViewMode, WorkspaceStore, build_file_timeline,
    compress_to_zip, copy_entry, create_folder, default_quick_access, duplicate_entry, move_entry,
    query_disk_space, read_directory, rename_entry, toggle_finder_tag, trash_entry,
};
use vitro_macos::{
    GlassBackdropMode, GlassStyle, MemoryFootprint, MemoryPressureLevel, MemoryPressureMonitor,
    MountedVolume, NativeMediaPlayer, attach_liquid_glass_backdrop, copy_files_to_pasteboard,
    copy_text_to_pasteboard, enumerate_volumes, extract_video_frame, generate_thumbnail_sync,
    icloud_status_summary, open_in_default_app, open_quick_look, process_memory_footprint,
    read_files_from_pasteboard, reduce_transparency_enabled, reveal_in_finder, show_share_sheet,
};
use vitro_preview::{
    CameraOrbit, PdfDocumentHandle, PreviewBitmap, PreviewPayload, ShadingMode,
    export_optimized_mesh_obj, export_text_file_to_pdf, load_inline_preview, open_pdf,
    release_shared_3d_renderer, render_mesh_preview, render_pdf_page,
};

/// Hard thumbnail cache memory ceiling (64 MB) enforced by `ByteLruCache`.
pub const THUMBNAIL_CACHE_MAX_BYTES: usize = 64 * 1024 * 1024;
pub const THUMBNAIL_CACHE_MAX_ITEMS: usize = 512;

actions!(
    vitro,
    [
        QuitApp,
        NewTab,
        CloseTab,
        NavigateBack,
        NavigateForward,
        NavigateParent,
        FocusSearch,
        ToggleSidebar,
        ToggleFilters,
        ToggleHiddenFiles,
        ToggleAppearance,
        QuickLookSelected,
        CopySelected,
        PasteClipboard,
        DuplicateSelected,
        StartRename,
        TrashSelected,
        NewFolder,
        SelectNext,
        SelectPrev,
        OpenSelected,
        ViewGrid,
        ViewList,
        ViewColumn,
        ViewGallery,
        ViewSplit,
    ]
);

#[derive(Debug, Clone)]
pub struct ContextMenuState {
    pub position: Point<Pixels>,
}

pub enum ActivePreview {
    Empty,
    Loading,
    Loaded {
        path: PathBuf,
        payload: Box<PreviewPayload>,
        render_image: Option<Arc<RenderImage>>,
        pdf_handle: Option<Arc<PdfDocumentHandle>>,
        media_player: Option<NativeMediaPlayer>,
        video_frame: Option<Arc<RenderImage>>,
        video_duration_secs: f64,
        video_current_secs: f64,
        video_playing: bool,
    },
    Error {
        message: String,
    },
}

pub struct VitroApp {
    pub focus_handle: FocusHandle,
    pub list_scroll: UniformListScrollHandle,

    // Theme & native macOS Liquid Glass backdrop
    pub theme: VitroTheme,
    pub glass_mode: GlassBackdropMode,
    pub glass_attached: bool,

    // Navigation & tabs
    pub tabs: TabManager,
    pub quick_access: Vec<QuickAccessItem>,
    pub workspaces: WorkspaceStore,
    pub volumes: Vec<MountedVolume>,
    pub active_smart_collection: Option<SmartCollection>,

    // Directory entries & view state
    pub entries: Vec<FileEntry>,
    pub parent_entries: Vec<FileEntry>,
    pub child_entries: Vec<FileEntry>,
    pub selected_paths: HashSet<PathBuf>,
    pub primary_selection: Option<PathBuf>,
    pub view_mode: ViewMode,
    pub sidebar_collapsed: bool,
    pub filters_collapsed: bool,
    pub active_filters: Vec<FilterChip>,
    pub sort_field: SortField,
    pub sort_direction: SortDirection,
    pub show_hidden: bool,
    pub takeaway_expanded: bool,

    // Hybrid search (Ask Vitro...)
    pub search_query: String,
    pub search_focused: bool,
    pub search_hits: Vec<SearchHit>,
    pub search_index: Option<SearchIndex>,

    // Inline rename & context menu & transient feedback toast
    pub renaming_path: Option<PathBuf>,
    pub rename_buffer: String,
    pub context_menu: Option<ContextMenuState>,
    pub toast_message: Option<String>,

    // Preview & Thumbnail caches (strictly memory bounded)
    pub preview: ActivePreview,
    pub preview_epoch: u64,
    pub thumbnail_cache: ByteLruCache<PathBuf, Arc<RenderImage>>,
    pub thumbnail_inflight: HashSet<PathBuf>,
    pub thumbnail_epoch: u64,
    pub orbit_dragging: bool,
    pub last_drag_pos: Option<Point<Pixels>>,

    // Live OS telemetry & watchers
    pub disk_space: Option<DiskSpace>,
    pub icloud_status: String,
    pub memory_footprint: MemoryFootprint,
    pub watcher: Option<DirectoryWatcher>,
    pub memory_monitor: MemoryPressureMonitor,

    // Cached sidebar/filter tags
    pub active_timeline: Vec<ActivityEvent>,
    pub cached_tag_counts: HashMap<String, usize>,
}

impl VitroApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let dark = matches!(
            window.appearance(),
            gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
        );
        let reduce_trans = reduce_transparency_enabled();
        let theme = VitroTheme::new(dark, reduce_trans);

        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"));

        let mut initial_tabs = Vec::new();
        let desktop = home.join("Desktop");
        let documents = home.join("Documents");
        let downloads = home.join("Downloads");

        if desktop.exists() {
            initial_tabs.push((desktop, Some("Desktop".into()), false));
        }
        if documents.exists() {
            initial_tabs.push((documents, Some("Documents".into()), false));
        }
        if downloads.exists() {
            initial_tabs.push((downloads, Some("Downloads".into()), false));
        }
        if let Ok(cwd) = std::env::current_dir() {
            initial_tabs.insert(0, (cwd, Some("Vitro Workspace".into()), true));
        }

        let tabs = TabManager::with_initial_tabs(initial_tabs);
        let active_path = tabs.active().path.clone();
        let volumes = enumerate_volumes();
        let disk_space = query_disk_space(&active_path);
        let icloud_status = icloud_status_summary();
        let memory_monitor = MemoryPressureMonitor::start();
        let memory_footprint = process_memory_footprint();

        let mut watcher = DirectoryWatcher::new().ok();
        if let Some(w) = watcher.as_mut() {
            let _ = w.watch_directory(&active_path);
        }

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            list_scroll: UniformListScrollHandle::new(),
            theme,
            glass_mode: GlassBackdropMode::OpaqueReduceTransparency,
            glass_attached: false,
            tabs,
            quick_access: default_quick_access(),
            workspaces: WorkspaceStore::load_default(),
            volumes,
            active_smart_collection: None,
            entries: Vec::new(),
            parent_entries: Vec::new(),
            child_entries: Vec::new(),
            selected_paths: HashSet::new(),
            primary_selection: None,
            view_mode: ViewMode::Split,
            sidebar_collapsed: false,
            filters_collapsed: false,
            active_filters: Vec::new(),
            sort_field: SortField::Name,
            sort_direction: SortDirection::Ascending,
            show_hidden: false,
            takeaway_expanded: true,
            search_query: String::new(),
            search_focused: false,
            search_hits: Vec::new(),
            search_index: None,
            renaming_path: None,
            rename_buffer: String::new(),
            context_menu: None,
            toast_message: None,
            preview: ActivePreview::Empty,
            preview_epoch: 0,
            thumbnail_cache: ByteLruCache::new(
                THUMBNAIL_CACHE_MAX_BYTES,
                THUMBNAIL_CACHE_MAX_ITEMS,
            ),
            thumbnail_inflight: HashSet::new(),
            thumbnail_epoch: 0,
            orbit_dragging: false,
            last_drag_pos: None,
            disk_space,
            icloud_status,
            memory_footprint,
            watcher,
            memory_monitor,
            active_timeline: Vec::new(),
            cached_tag_counts: HashMap::new(),
        };

        app.attach_glass_if_needed(window);
        app.reload_active_directory(cx);
        app.start_background_maintenance(cx);
        app
    }

    pub fn attach_glass_if_needed(&mut self, window: &Window) {
        if self.glass_attached {
            return;
        }
        if let Ok(handle) = HasWindowHandle::window_handle(window)
            && let RawWindowHandle::AppKit(appkit) = handle.as_raw()
        {
            let ptr = appkit.ns_view.as_ptr();
            self.glass_mode = unsafe { attach_liquid_glass_backdrop(ptr, GlassStyle::Regular) };
            self.glass_attached = true;
        }
    }

    /// Periodic lightweight maintenance loop (500ms): drains FSEvents watcher, polls macOS
    /// `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`, updates live video playback clock, and refreshes RSS.
    fn start_background_maintenance(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let mut tick_count: u64 = 0;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                tick_count = tick_count.wrapping_add(1);

                let alive = this.update(cx, |app, cx| {
                    let mut dirty = false;

                    // 1. Drain macOS memory pressure events.
                    if let Some(level) = app.memory_monitor.poll_highest() {
                        app.handle_memory_pressure(level);
                        dirty = true;
                    }

                    // 2. Drain FSEvents watcher notifications (event-driven, zero polling scan).
                    if let Some(watcher) = &app.watcher
                        && !watcher.drain_events().is_empty()
                    {
                        app.reload_active_directory(cx);
                        dirty = true;
                    }

                    // 3. Advance active media player clock when playing.
                    if let ActivePreview::Loaded {
                        media_player: Some(player),
                        video_current_secs,
                        video_duration_secs,
                        video_playing,
                        ..
                    } = &mut app.preview
                        && *video_playing
                    {
                        let st = player.state();
                        *video_current_secs = st.current_secs;
                        if st.duration_secs > 0.0 {
                            *video_duration_secs = st.duration_secs;
                        }
                        if st.duration_secs > 0.1 && st.current_secs >= st.duration_secs - 0.05 {
                            player.pause();
                            *video_playing = false;
                        }
                        dirty = true;
                    }

                    // 4. Refresh RSS telemetry every ~2 seconds.
                    if tick_count.is_multiple_of(4) {
                        app.memory_footprint = process_memory_footprint();
                        dirty = true;
                    }

                    if dirty {
                        cx.notify();
                    }
                });

                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Respond immediately to macOS `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` notifications.
    pub fn handle_memory_pressure(&mut self, level: MemoryPressureLevel) {
        match level {
            MemoryPressureLevel::Warning => {
                // Shrink thumbnail cache to 16 MB.
                self.thumbnail_cache.evict_to_bytes(16 * 1024 * 1024);
                self.toast_message = Some("Memory pressure: trimmed thumbnail cache".into());
            }
            MemoryPressureLevel::Critical => {
                self.thumbnail_cache.clear();
                self.thumbnail_inflight.clear();
                release_shared_3d_renderer();
                self.preview = ActivePreview::Empty;
                self.toast_message = Some("Critical memory pressure: purged caches".into());
            }
            MemoryPressureLevel::Normal => {}
        }
    }

    pub fn current_dir(&self) -> PathBuf {
        self.tabs.active().path.clone()
    }

    pub fn selected_entry(&self) -> Option<&FileEntry> {
        let primary = self.primary_selection.as_ref()?;
        self.entries.iter().find(|e| &e.path == primary)
    }

    pub fn reload_active_directory(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        if let Some(watcher) = self.watcher.as_mut() {
            let _ = watcher.watch_directory(&dir);
        }

        let entries = read_directory(
            &dir,
            self.show_hidden,
            &self.active_filters,
            self.sort_field,
            self.sort_direction,
        )
        .unwrap_or_default();

        // Update tag counters for sidebar.
        self.cached_tag_counts.clear();
        for e in &entries {
            for t in &e.tags {
                *self.cached_tag_counts.entry(t.name.clone()).or_insert(0) += 1;
            }
        }

        // Update SQLite FTS5 lazily if already opened (keeps idle startup RSS minimal).
        if let Some(idx) = self.search_index.as_mut() {
            let _ = idx.upsert_entries(&entries);
        }

        // Only load parent directory entries when in Column (Miller) mode.
        self.parent_entries = if self.view_mode == ViewMode::Column {
            dir.parent()
                .and_then(|p| {
                    read_directory(
                        p,
                        self.show_hidden,
                        &[],
                        SortField::Name,
                        SortDirection::Ascending,
                    )
                    .ok()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        self.entries = entries;
        self.disk_space = query_disk_space(&dir);
        self.thumbnail_epoch = self.thumbnail_epoch.wrapping_add(1);
        self.thumbnail_inflight.clear();

        // Keep selection if still present; otherwise auto-select a lightweight previewable item
        // (Markdown or Folder) so the right Visual Canvas opens populated without eagerly loading heavy engines.
        let keep_primary = self
            .primary_selection
            .as_ref()
            .is_some_and(|p| self.entries.iter().any(|e| &e.path == p));

        if !keep_primary {
            self.selected_paths.clear();
            let initial = self
                .entries
                .iter()
                .find(|e| e.kind == FileKind::Markdown)
                .or_else(|| self.entries.first())
                .cloned();
            if let Some(item) = initial {
                self.select_path(item.path, false, cx);
            } else {
                self.primary_selection = None;
                self.child_entries.clear();
                self.active_timeline.clear();
                self.evict_inactive_preview();
            }
        }
        cx.notify();
    }

    pub fn navigate_to(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !path.exists() {
            self.toast_message = Some(format!("Path does not exist: {}", path.display()));
            cx.notify();
            return;
        }
        if !path.is_dir() {
            if let Some(parent) = path.parent() {
                let target_file = path.clone();
                self.active_smart_collection = None;
                self.tabs.active_mut().navigate(parent.to_path_buf());
                self.reload_active_directory(cx);
                self.select_path(target_file, false, cx);
            }
            return;
        }
        self.active_smart_collection = None;
        self.context_menu = None;
        self.renaming_path = None;
        self.tabs.active_mut().navigate(path);
        self.reload_active_directory(cx);
    }

    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.tabs.active_mut().go_back().is_some() {
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    pub fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.tabs.active_mut().go_forward().is_some() {
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    pub fn go_parent(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.current_dir().parent() {
            self.navigate_to(parent.to_path_buf(), cx);
        }
    }

    pub fn switch_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if self.tabs.switch_to(idx).is_some() {
            // Mandatory memory rule: evict inactive tab preview immediately on tab switch.
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    pub fn open_new_tab(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        self.tabs.open_tab(dir, None, false);
        self.evict_inactive_preview();
        self.reload_active_directory(cx);
    }

    pub fn close_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if self.tabs.close_tab(idx).is_some() {
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    fn evict_inactive_preview(&mut self) {
        self.preview_epoch = self.preview_epoch.wrapping_add(1);
        self.preview = ActivePreview::Empty;
        release_shared_3d_renderer();
    }

    pub fn select_path(&mut self, path: PathBuf, additive: bool, cx: &mut Context<Self>) {
        self.context_menu = None;
        if additive {
            if self.selected_paths.contains(&path) {
                self.selected_paths.remove(&path);
            } else {
                self.selected_paths.insert(path.clone());
            }
        } else {
            self.selected_paths.clear();
            self.selected_paths.insert(path.clone());
        }
        self.primary_selection = Some(path.clone());

        if let Some(entry) = self.entries.iter().find(|e| e.path == path).cloned() {
            self.active_timeline = build_file_timeline(&entry);
            if entry.is_dir {
                self.child_entries = read_directory(
                    &entry.path,
                    self.show_hidden,
                    &[],
                    SortField::Name,
                    SortDirection::Ascending,
                )
                .unwrap_or_default();
                self.evict_inactive_preview();
            } else {
                self.child_entries.clear();
                self.load_preview_for_entry(entry, cx);
            }
        }
        cx.notify();
    }

    pub fn select_offset(&mut self, delta: isize, cx: &mut Context<Self>) {
        let visible = self.filtered_display_entries();
        if visible.is_empty() {
            return;
        }
        let cur_idx = self
            .primary_selection
            .as_ref()
            .and_then(|p| visible.iter().position(|e| &e.path == p));
        let next_idx = match cur_idx {
            Some(i) => {
                let raw = i as isize + delta;
                raw.clamp(0, (visible.len() - 1) as isize) as usize
            }
            None => 0,
        };
        let path = visible[next_idx].path.clone();
        self.select_path(path, false, cx);
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.selected_entry().cloned() else {
            return;
        };
        if entry.is_dir {
            self.navigate_to(entry.path, cx);
        } else {
            open_in_default_app(&entry.path);
        }
    }

    pub fn toggle_filter(&mut self, chip: FilterChip, cx: &mut Context<Self>) {
        if let Some(pos) = self.active_filters.iter().position(|c| c == &chip) {
            self.active_filters.remove(pos);
        } else {
            self.active_filters.push(chip);
        }
        self.reload_active_directory(cx);
    }

    pub fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.active_filters.clear();
        self.search_query.clear();
        self.search_hits.clear();
        self.reload_active_directory(cx);
    }

    pub fn activate_smart_collection(&mut self, coll: SmartCollection, cx: &mut Context<Self>) {
        self.active_smart_collection = Some(coll);
        match coll {
            SmartCollection::RecentlyEdited => {
                self.active_filters = vec![FilterChip::ThisWeek];
                self.sort_field = SortField::Modified;
                self.sort_direction = SortDirection::Descending;
                self.reload_active_directory(cx);
            }
            SmartCollection::Shared => {
                self.active_filters = vec![FilterChip::Tag("Shared".into())];
                self.reload_active_directory(cx);
                self.toast_message = Some("Showing items tagged #Shared".into());
            }
            SmartCollection::AiCollections => {
                self.active_filters.clear();
                self.search_query = "modified:week".to_string();
                self.run_hybrid_search(cx);
                self.toast_message = Some("Smart Hub: indexed highlights from this week".into());
            }
        }
        cx.notify();
    }

    pub fn run_hybrid_search(&mut self, cx: &mut Context<Self>) {
        let q = self.search_query.trim().to_string();
        if q.is_empty() {
            self.search_hits.clear();
            cx.notify();
            return;
        }
        if self.search_index.is_none()
            && let Ok(mut idx) = SearchIndex::open_default()
        {
            let _ = idx.upsert_entries(&self.entries);
            self.search_index = Some(idx);
        }
        if let Some(idx) = &self.search_index {
            self.search_hits = idx.query(&q, 40).unwrap_or_default();
        }
        cx.notify();
    }

    /// Entries currently displayed in the active browser pane (filtered by search query if active).
    pub fn filtered_display_entries(&self) -> Vec<FileEntry> {
        let q = self.search_query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.entries.clone();
        }
        // Instant filename/tag/kind match inside active directory; global FTS hits appear above in search popover.
        let parsed = vitro_core::parse_hybrid_query(&q);
        self.entries
            .iter()
            .filter(|e| {
                let name_low = e.name.to_ascii_lowercase();
                let kind_ok = parsed.kinds.is_empty() || parsed.kinds.contains(&e.kind);
                let tag_ok = parsed.tags.is_empty() || parsed.tags.iter().all(|t| e.has_tag(t));
                let date_ok = parsed
                    .modified_within_days
                    .is_none_or(|days| e.modified_within_days(days));
                let kw_ok = parsed.keywords.is_empty()
                    || parsed
                        .keywords
                        .iter()
                        .all(|kw| name_low.contains(kw) || e.extension.contains(kw));
                let glob_ok = parsed.glob_pattern.as_ref().is_none_or(|g| {
                    let needle = g.trim_matches('*');
                    name_low.contains(needle)
                });
                (kind_ok && tag_ok && date_ok && kw_ok && glob_ok) || name_low.contains(&q)
            })
            .cloned()
            .collect()
    }

    /// Request a native macOS `QLThumbnailGenerator` thumbnail asynchronously for a visible item.
    /// Enforces hard 64 MB LRU cap and epoch cancellation so fast scrolling never piles up RAM.
    pub fn ensure_thumbnail(&mut self, path: &Path, cx: &mut Context<Self>) -> Option<Arc<RenderImage>> {
        if let Some(img) = self.thumbnail_cache.get(&path.to_path_buf()) {
            return Some(Arc::clone(img));
        }
        if self.thumbnail_inflight.contains(path) || self.thumbnail_inflight.len() >= 4 {
            return None;
        }

        let target_path = path.to_path_buf();
        let epoch = self.thumbnail_epoch;
        self.thumbnail_inflight.insert(target_path.clone());

        cx.spawn(async move |this, cx| {
            let path_bg = target_path.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    generate_thumbnail_sync(&path_bg, 96.0, 2.0, Duration::from_secs(3))
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.thumbnail_inflight.remove(&target_path);
                if app.thumbnail_epoch != epoch {
                    return;
                }
                if let Ok(bmp) = result {
                    let bytes = bmp.byte_len();
                    if let Some(render_img) = bgra_to_render_image(bmp.width, bmp.height, bmp.bgra) {
                        app.thumbnail_cache.insert(target_path, render_img, bytes);
                        cx.notify();
                    }
                }
            });
        })
        .detach();

        None
    }

    /// Asynchronously load inline preview for the selected file (single active preview slot).
    pub fn load_preview_for_entry(&mut self, entry: FileEntry, cx: &mut Context<Self>) {
        self.preview_epoch = self.preview_epoch.wrapping_add(1);
        let epoch = self.preview_epoch;
        let path = entry.path.clone();
        let kind = entry.kind;
        let dark = self.theme.dark;
        self.preview = ActivePreview::Loading;

        cx.spawn(async move |this, cx| {
            let path_bg = path.clone();
            let loaded = cx
                .background_executor()
                .spawn(async move {
                    let payload = load_inline_preview(&path_bg, kind, dark)?;
                    let pdf_handle = if kind == FileKind::Pdf {
                        open_pdf(&path_bg).ok().map(Arc::new)
                    } else {
                        None
                    };
                    let video_still = if kind == FileKind::Video {
                        extract_video_frame(&path_bg, 0.5, 960.0).ok()
                    } else {
                        None
                    };
                    let av_meta = if matches!(kind, FileKind::Video | FileKind::Audio) {
                        vitro_macos::probe_av_metadata(&path_bg).ok()
                    } else {
                        None
                    };
                    anyhow::Ok((payload, pdf_handle, video_still, av_meta))
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                if app.preview_epoch != epoch {
                    return;
                }
                match loaded {
                    Ok((payload, pdf_handle, video_still, av_meta)) => {
                        let render_image = extract_preview_render_image(&payload);
                        let video_frame = video_still.and_then(|s| {
                            bgra_to_render_image(s.width, s.height, s.bgra)
                        });
                        let media_player = if matches!(kind, FileKind::Video | FileKind::Audio) {
                            NativeMediaPlayer::open(&path).ok()
                        } else {
                            None
                        };
                        let video_duration_secs = av_meta
                            .map(|m| m.duration_secs)
                            .filter(|&d| d > 0.0)
                            .unwrap_or(match &payload {
                                PreviewPayload::Audio { waveform, .. } => waveform.duration_secs,
                                PreviewPayload::Video {
                                    waveform: Some(wf), ..
                                } => wf.duration_secs,
                                _ => 0.0,
                            });

                        app.preview = ActivePreview::Loaded {
                            path,
                            payload: Box::new(payload),
                            render_image,
                            pdf_handle,
                            media_player,
                            video_frame,
                            video_duration_secs,
                            video_current_secs: 0.0,
                            video_playing: false,
                        };
                    }
                    Err(err) => {
                        app.preview = ActivePreview::Error {
                            message: err.to_string(),
                        };
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Re-rasterize a single PDF page on demand when the user paginates or zooms.
    pub fn update_pdf_view(&mut self, next_page: usize, next_zoom: f32, cx: &mut Context<Self>) {
        let ActivePreview::Loaded {
            pdf_handle: Some(doc),
            payload,
            render_image,
            ..
        } = &mut self.preview
        else {
            return;
        };
        let PreviewPayload::Pdf {
            page_index,
            page_count,
            zoom,
            bitmap,
            page_points,
            ..
        } = payload.as_mut()
        else {
            return;
        };

        let clamped_page = next_page.min(page_count.saturating_sub(1));
        let clamped_zoom = next_zoom.clamp(0.5, 3.0);
        if let Ok(rendered) = render_pdf_page(doc, clamped_page, clamped_zoom) {
            *page_index = rendered.page_index;
            *zoom = clamped_zoom;
            *page_points = rendered.page_points;
            *render_image = bgra_to_render_image(
                rendered.bitmap.width,
                rendered.bitmap.height,
                rendered.bitmap.bgra.clone(),
            );
            *bitmap = rendered.bitmap;
            cx.notify();
        }
    }

    /// Update 3D camera orbit/pan/zoom or shading mode (`Matcap` / `Wireframe`) and re-render on Metal.
    pub fn update_3d_viewport(
        &mut self,
        f: impl FnOnce(&mut CameraOrbit, &mut ShadingMode),
        cx: &mut Context<Self>,
    ) {
        let ActivePreview::Loaded {
            payload,
            render_image,
            ..
        } = &mut self.preview
        else {
            return;
        };
        let PreviewPayload::Mesh3D {
            mesh,
            camera,
            shading,
            bitmap,
            ..
        } = payload.as_mut()
        else {
            return;
        };

        f(camera, shading);
        if let Ok(next_bmp) = render_mesh_preview(mesh, *camera, *shading, 640, 420) {
            *render_image =
                bgra_to_render_image(next_bmp.width, next_bmp.height, next_bmp.bgra.clone());
            *bitmap = next_bmp;
            cx.notify();
        }
    }

    pub fn toggle_media_playback(&mut self, cx: &mut Context<Self>) {
        if let ActivePreview::Loaded {
            media_player: Some(player),
            video_playing,
            ..
        } = &mut self.preview
        {
            *video_playing = player.toggle();
            cx.notify();
        }
    }

    pub fn seek_media_fraction(&mut self, frac: f32, cx: &mut Context<Self>) {
        let target_info = if let ActivePreview::Loaded {
            path,
            media_player: Some(player),
            video_duration_secs,
            video_current_secs,
            ..
        } = &mut self.preview
        {
            let target = (*video_duration_secs * frac.clamp(0.0, 1.0) as f64).max(0.0);
            player.seek_to(target);
            *video_current_secs = target;
            Some((path.clone(), target))
        } else {
            None
        };

        if let Some((path, target)) = target_info {
            if let Ok(still) = extract_video_frame(&path, target, 960.0)
                && let ActivePreview::Loaded { video_frame, .. } = &mut self.preview
            {
                *video_frame = bgra_to_render_image(still.width, still.height, still.bgra);
            }
            cx.notify();
        }
    }

    pub fn toggle_status_tag(&mut self, status: StatusTag, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        match toggle_finder_tag(&path, status.to_finder_tag()) {
            Ok(updated) => {
                if let Some(entry) = self.entries.iter_mut().find(|e| e.path == path) {
                    entry.tags = updated;
                    self.active_timeline = build_file_timeline(entry);
                }
                self.toast_message = Some(format!("Synced Finder tag '{}'", status.name()));
            }
            Err(err) => {
                self.toast_message = Some(format!("Tag sync failed: {err}"));
            }
        }
        cx.notify();
    }

    pub fn toggle_favorite_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        let now_fav = self.workspaces.toggle_favorite(&path);
        self.toast_message = Some(if now_fav {
            "Added to Favorites".into()
        } else {
            "Removed from Favorites".into()
        });
        cx.notify();
    }

    pub fn share_selected(&mut self, window: &Window, x: f64, y: f64, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        if let Ok(handle) = HasWindowHandle::window_handle(window)
            && let RawWindowHandle::AppKit(appkit) = handle.as_raw()
        {
            let ok = unsafe { show_share_sheet(appkit.ns_view.as_ptr(), &path, x, y) };
            if !ok {
                self.toast_message = Some("Unable to present Share sheet".into());
                cx.notify();
            }
        }
    }

    pub fn copy_selected_files(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = if self.selected_paths.is_empty() {
            self.primary_selection.iter().cloned().collect()
        } else {
            self.selected_paths.iter().cloned().collect()
        };
        if paths.is_empty() {
            return;
        }
        if copy_files_to_pasteboard(&paths) {
            self.toast_message = Some(format!("Copied {} item(s) to clipboard", paths.len()));
        }
        cx.notify();
    }

    pub fn paste_from_clipboard(&mut self, cx: &mut Context<Self>) {
        let sources = read_files_from_pasteboard();
        if sources.is_empty() {
            self.toast_message = Some("Clipboard has no files to paste".into());
            cx.notify();
            return;
        }
        let target_dir = self.current_dir();
        let mut pasted = 0usize;
        for src in sources {
            if copy_entry(&src, &target_dir).is_ok() {
                pasted += 1;
            }
        }
        self.toast_message = Some(format!("Pasted {pasted} item(s)"));
        self.reload_active_directory(cx);
    }

    pub fn duplicate_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        match duplicate_entry(&path) {
            Ok(dst) => {
                self.toast_message = Some(format!(
                    "Duplicated to {}",
                    dst.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.toast_message = Some(format!("Duplicate failed: {err}"));
                cx.notify();
            }
        }
    }

    pub fn trash_selected(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = if self.selected_paths.is_empty() {
            self.primary_selection.iter().cloned().collect()
        } else {
            self.selected_paths.iter().cloned().collect()
        };
        if paths.is_empty() {
            return;
        }
        let mut trashed = 0usize;
        for p in &paths {
            if trash_entry(p).is_ok() {
                trashed += 1;
            }
        }
        self.selected_paths.clear();
        self.primary_selection = None;
        self.evict_inactive_preview();
        self.toast_message = Some(format!("Moved {trashed} item(s) to Trash"));
        self.reload_active_directory(cx);
    }

    pub fn create_new_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        match create_folder(&dir, "Untitled Folder") {
            Ok(created) => {
                self.toast_message = Some("Created Untitled Folder".into());
                self.reload_active_directory(cx);
                self.select_path(created.clone(), false, cx);
                self.renaming_path = Some(created);
                self.rename_buffer = "Untitled Folder".to_string();
                cx.notify();
            }
            Err(err) => {
                self.toast_message = Some(format!("New folder failed: {err}"));
                cx.notify();
            }
        }
    }

    pub fn start_rename_selected(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.selected_entry().cloned() else {
            return;
        };
        self.renaming_path = Some(entry.path);
        self.rename_buffer = entry.name;
        self.search_focused = false;
        self.context_menu = None;
        cx.notify();
    }

    pub fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some(src) = self.renaming_path.take() else {
            return;
        };
        let new_name = self.rename_buffer.trim().to_string();
        self.rename_buffer.clear();
        if new_name.is_empty() {
            cx.notify();
            return;
        }
        match rename_entry(&src, &new_name) {
            Ok(dst) => {
                self.toast_message = Some(format!("Renamed to {new_name}"));
                self.reload_active_directory(cx);
                self.select_path(dst, false, cx);
            }
            Err(err) => {
                self.toast_message = Some(format!("Rename failed: {err}"));
                cx.notify();
            }
        }
    }

    pub fn compress_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        match compress_to_zip(&path) {
            Ok(archive) => {
                self.toast_message = Some(format!(
                    "Compressed -> {}",
                    archive.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.toast_message = Some(format!("Compress failed: {err}"));
                cx.notify();
            }
        }
    }

    pub fn export_pdf_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        match export_text_file_to_pdf(&path) {
            Ok(pdf_path) => {
                self.toast_message = Some(format!(
                    "Exported PDF -> {}",
                    pdf_path.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.toast_message = Some(format!("Export PDF failed: {err}"));
                cx.notify();
            }
        }
    }

    pub fn optimize_mesh_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        match export_optimized_mesh_obj(&path) {
            Ok((out, verts, tris)) => {
                self.toast_message = Some(format!(
                    "Optimized -> {} ({verts}v / {tris}t)",
                    out.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.toast_message = Some(format!("Optimize Mesh failed: {err}"));
                cx.notify();
            }
        }
    }

    /// Move an internally dragged item into a dropped target folder.
    pub fn drop_move_into_folder(&mut self, src: &Path, target_folder: &Path, cx: &mut Context<Self>) {
        if src == target_folder || src.parent() == Some(target_folder) || !target_folder.is_dir() {
            return;
        }
        match move_entry(src, target_folder) {
            Ok(_) => {
                self.toast_message = Some(format!(
                    "Moved {} into {}",
                    src.file_name().unwrap_or_default().to_string_lossy(),
                    target_folder.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.toast_message = Some(format!("Move failed: {err}"));
                cx.notify();
            }
        }
    }

    /// Accept native macOS Finder drag-and-drop (`ExternalPaths`) into the active directory.
    pub fn accept_external_drop(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        let target_dir = self.current_dir();
        let mut copied = 0usize;
        for src in paths {
            if src.parent() != Some(target_dir.as_path()) && copy_entry(src, &target_dir).is_ok() {
                copied += 1;
            }
        }
        if copied > 0 {
            self.toast_message = Some(format!("Dropped {copied} item(s) into workspace"));
            self.reload_active_directory(cx);
        }
    }

    pub fn extract_still_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        let at_secs = if let ActivePreview::Loaded {
            video_current_secs, ..
        } = &self.preview
        {
            *video_current_secs
        } else {
            0.5
        };
        match extract_video_frame(&path, at_secs, 1920.0) {
            Ok(mut bmp) => {
                // Convert BGRA -> RGBA for PNG export.
                for px in bmp.bgra.as_chunks_mut::<4>().0 {
                    px.swap(0, 2);
                }
                if let Some(rgba_img) = RgbaImage::from_raw(bmp.width, bmp.height, bmp.bgra)
                    && let Some(parent) = path.parent()
                {
                    let stem = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("frame");
                    let out = vitro_core::fs_engine::unique_destination(
                        parent,
                        &format!("{stem}_still.png"),
                    );
                    if rgba_img.save(&out).is_ok() {
                        self.toast_message = Some(format!(
                            "Extracted still -> {}",
                            out.file_name().unwrap_or_default().to_string_lossy()
                        ));
                        self.reload_active_directory(cx);
                        return;
                    }
                }
                self.toast_message = Some("Failed to write PNG still".into());
            }
            Err(err) => {
                self.toast_message = Some(format!("Extract Stills failed: {err}"));
            }
        }
        cx.notify();
    }

    pub fn copy_selected_path(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.as_ref() else {
            return;
        };
        let text = path.to_string_lossy().into_owned();
        if copy_text_to_pasteboard(&text) {
            self.toast_message = Some("Copied full path to clipboard".into());
        }
        cx.notify();
    }

    pub fn quick_look_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        if let Err(err) = open_quick_look(&path) {
            self.toast_message = Some(format!("Quick Look error: {err}"));
            cx.notify();
        }
    }

    pub fn reveal_selected_in_finder(&mut self) {
        if let Some(path) = self.primary_selection.as_ref() {
            reveal_in_finder(path);
        }
    }

    pub fn pin_current_as_workspace(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        let name = vitro_core::tabs::title_for_path(&dir);
        let palette = [TagColor::Blue, TagColor::Purple, TagColor::Green, TagColor::Orange];
        let color = palette[self.workspaces.projects.len() % palette.len()];
        self.workspaces.add_project(name.clone(), dir, color);
        self.toast_message = Some(format!("Pinned workspace '{name}'"));
        cx.notify();
    }

    pub fn connect_drive(&mut self, cx: &mut Context<Self>) {
        self.volumes = enumerate_volumes();
        let volumes_dir = PathBuf::from("/Volumes");
        if volumes_dir.exists() {
            self.navigate_to(volumes_dir, cx);
        }
        self.toast_message = Some(format!("Mounted volumes refreshed ({})", self.volumes.len()));
        cx.notify();
    }

    pub fn toggle_appearance(&mut self, cx: &mut Context<Self>) {
        self.theme = VitroTheme::new(!self.theme.dark, self.theme.reduce_transparency);
        cx.notify();
    }

    pub fn selection_total_bytes(&self) -> u64 {
        self.entries
            .iter()
            .filter(|e| self.selected_paths.contains(&e.path))
            .map(|e| e.size_bytes)
            .sum()
    }
}

pub fn bgra_to_render_image(width: u32, height: u32, bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let img = RgbaImage::from_raw(width, height, bgra)?;
    Some(Arc::new(RenderImage::new(smallvec![Frame::new(img)])))
}

fn extract_preview_render_image(payload: &PreviewPayload) -> Option<Arc<RenderImage>> {
    let bmp: &PreviewBitmap = match payload {
        PreviewPayload::Pdf { bitmap, .. } => bitmap,
        PreviewPayload::Mesh3D { bitmap, .. } => bitmap,
        PreviewPayload::Image { preview, .. } => &preview.bitmap,
        PreviewPayload::Docx { document, .. } => document.first_embedded_image.as_ref()?,
        _ => return None,
    };
    bgra_to_render_image(bmp.width, bmp.height, bmp.bgra.clone())
}
