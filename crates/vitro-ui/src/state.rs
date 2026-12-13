use crate::anim::{ClosingTabAnim, EaseTween};
use crate::keymap;
use crate::theme::VitroTheme;
use gpui::{
    Context, FocusHandle, FontWeight, IntoElement, Keystroke, PathPromptOptions, Pixels, Point,
    Render, RenderImage, Rgba, ScrollStrategy, SharedString, Styled, UniformListScrollHandle,
    Window, div, prelude::*, px,
};
use image::{Frame, RgbaImage};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use smallvec::smallvec;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use vitro_core::{
    ActivityEvent, ByteLruCache, DEFAULT_INSPECTOR_WIDTH, DEFAULT_SIDEBAR_WIDTH, DirectoryWatcher,
    DiskSpace, FileEntry, FileKind, FilterChip, FolderIconOverride, ListDensity,
    MAX_INSPECTOR_WIDTH, MAX_SIDEBAR_WIDTH, MIN_INSPECTOR_WIDTH, MIN_SIDEBAR_WIDTH,
    QuickAccessItem, SearchHit, SearchIndex, SearchScopeSetting, SettingsStore, ShortcutAction,
    SortDirection, SortField, StartupLocation, StatusTag, TabId, TabManager, TagColor, ThemeMode,
    ViewMode, WorkspaceStore, build_file_timeline, compress_to_zip, copy_entry, create_folder,
    default_quick_access, duplicate_entry, folder_icons_dir, format_shortcut_display,
    inspect_entry_fast, move_entry, query_disk_space, read_directory_with_options, rename_entry,
    toggle_finder_tag, trash_entry,
};
use vitro_macos::{
    MemoryFootprint, MemoryPressureLevel, MemoryPressureMonitor, MountedVolume, NativeMediaPlayer,
    configure_minimal_window, copy_files_to_pasteboard, copy_text_to_pasteboard, enumerate_volumes,
    extract_video_frame, generate_thumbnail_sync, is_dark_appearance, load_custom_icon_bitmap,
    native_file_icon_for_path, open_in_default_app, open_quick_look, process_memory_footprint,
    read_files_from_pasteboard, reduce_motion_enabled, reduce_transparency_enabled,
    reveal_in_finder, show_share_sheet, spotlight_search,
};
use vitro_preview::{
    CameraOrbit, PdfDocumentHandle, PreviewBitmap, PreviewPayload, ShadingMode,
    export_optimized_mesh_obj, export_text_file_to_pdf, load_inline_preview, open_pdf,
    release_shared_3d_renderer, render_mesh_preview, render_pdf_page,
};

/// Hard thumbnail cache memory ceiling (64 MB) enforced by `ByteLruCache`.
pub const THUMBNAIL_CACHE_MAX_BYTES: usize = 64 * 1024 * 1024;
pub const THUMBNAIL_CACHE_MAX_ITEMS: usize = 512;

#[derive(Clone)]
pub struct DraggedFile {
    pub path: PathBuf,
    pub label: String,
    pub is_dir: bool,
    pub bg: Rgba,
    pub fg: Rgba,
}

pub struct DragGhost {
    pub label: String,
    pub bg: Rgba,
    pub fg: Rgba,
}

impl Render for DragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.0))
            .py(px(4.0))
            .rounded(px(6.0))
            .bg(self.bg)
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(self.fg)
            .shadow_md()
            .child(self.label.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    Everywhere,
    CurrentFolder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Appearance,
    Browsing,
    Search,
    Shortcuts,
    FoldersAndStorage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveResize {
    Sidebar,
    Inspector,
}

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

    // Theme, persistent settings & modal states
    pub settings_store: SettingsStore,
    pub system_dark: bool,
    pub system_reduce_motion: bool,
    pub theme: VitroTheme,
    pub window_theme_synced: bool,
    pub settings_open: bool,
    pub settings_section: SettingsSection,
    pub recording_shortcut: Option<ShortcutAction>,
    pub icon_picker_target: Option<PathBuf>,
    pub icon_picker_last_folder: Option<PathBuf>,

    // Finder-style type-ahead quick jump buffer
    pub typeahead_buffer: String,
    pub typeahead_expires_at: Option<Instant>,

    // Smooth UI animations & live panel resizing
    pub active_resize: Option<ActiveResize>,
    pub sidebar_open_anim: EaseTween,
    pub sidebar_width_anim: EaseTween,
    pub inspector_open_anim: EaseTween,
    pub inspector_width_anim: EaseTween,
    pub filter_bar_anim: EaseTween,
    pub rename_bar_anim: EaseTween,
    pub settings_modal_anim: EaseTween,
    pub icon_picker_anim: EaseTween,
    pub context_menu_anim: EaseTween,
    pub toast_anim: EaseTween,
    pub tab_open_anims: HashMap<TabId, EaseTween>,
    pub closing_tabs: Vec<ClosingTabAnim>,
    pub dir_path_copied_until: Option<Instant>,

    // Navigation & tabs
    pub tabs: TabManager,
    pub quick_access: Vec<QuickAccessItem>,
    pub workspaces: WorkspaceStore,
    pub volumes: Vec<MountedVolume>,

    // Directory entries & view state
    pub entries: Vec<FileEntry>,
    pub parent_entries: Vec<FileEntry>,
    pub child_entries: Vec<FileEntry>,
    pub selected_paths: HashSet<PathBuf>,
    pub primary_selection: Option<PathBuf>,
    pub view_mode: ViewMode,
    pub sidebar_collapsed: bool,
    pub inspector_open: bool,
    pub filters_collapsed: bool,
    pub active_filters: Vec<FilterChip>,
    pub sort_field: SortField,
    pub sort_direction: SortDirection,
    pub show_hidden: bool,
    pub takeaway_expanded: bool,

    // Fast async global Spotlight + local FTS5 search
    pub search_query: String,
    pub search_focused: bool,
    pub search_scope: SearchScope,
    pub global_search_results: Vec<FileEntry>,
    pub search_loading: bool,
    pub search_epoch: u64,
    pub search_cache: HashMap<String, (Instant, Vec<FileEntry>)>,
    pub search_hits: Vec<SearchHit>,

    // Inline rename, context menu & auto-expiring feedback toast
    pub renaming_path: Option<PathBuf>,
    pub rename_buffer: String,
    pub context_menu: Option<ContextMenuState>,
    pub toast_message: Option<String>,
    pub toast_expires_at: Option<Instant>,

    // Preview & Thumbnail caches (strictly memory bounded)
    pub preview: ActivePreview,
    pub preview_epoch: u64,
    pub thumbnail_cache: ByteLruCache<PathBuf, Arc<RenderImage>>,
    pub thumbnail_inflight: HashSet<PathBuf>,
    pub thumbnail_epoch: u64,
    pub file_icon_cache: ByteLruCache<String, Arc<RenderImage>>,
    pub custom_icon_cache: ByteLruCache<PathBuf, Arc<RenderImage>>,
    pub orbit_dragging: bool,
    pub last_drag_pos: Option<Point<Pixels>>,

    // Live OS telemetry & watchers
    pub disk_space: Option<DiskSpace>,
    pub memory_footprint: MemoryFootprint,
    pub watcher: Option<DirectoryWatcher>,
    pub memory_monitor: MemoryPressureMonitor,

    // Cached metadata
    pub active_timeline: Vec<ActivityEvent>,
    pub cached_tag_counts: HashMap<String, usize>,
}

impl VitroApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let system_dark = is_dark_appearance();
        let reduce_trans = reduce_transparency_enabled();
        let system_reduce_motion = reduce_motion_enabled();
        let settings_store = SettingsStore::load_default();
        let s = settings_store.settings.clone();
        let theme = VitroTheme::from_mode(s.theme_mode, system_dark, reduce_trans);
        let init_sidebar_w = s.clamped_sidebar_width();
        let init_inspector_w = s.clamped_inspector_width();

        let initial_dir = s
            .startup_location
            .resolve_path(s.last_opened_dir.as_deref());
        let tabs = TabManager::with_initial_tabs(vec![(initial_dir, None, false)]);
        let active_path = tabs.active().path.clone();
        let volumes = enumerate_volumes();
        let disk_space = query_disk_space(&active_path);
        let memory_monitor = MemoryPressureMonitor::start();
        let memory_footprint = process_memory_footprint();

        let mut watcher = DirectoryWatcher::new().ok();
        if let Some(w) = watcher.as_mut() {
            let _ = w.watch_directory(&active_path);
        }

        let initial_scope = match s.default_search_scope {
            SearchScopeSetting::Everywhere => SearchScope::Everywhere,
            SearchScopeSetting::CurrentFolder => SearchScope::CurrentFolder,
        };
        let initial_view = if s.default_view_mode == ViewMode::Split {
            ViewMode::Grid
        } else {
            s.default_view_mode
        };

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            list_scroll: UniformListScrollHandle::new(),
            settings_store,
            system_dark,
            system_reduce_motion,
            theme,
            window_theme_synced: false,
            settings_open: false,
            settings_section: SettingsSection::Appearance,
            recording_shortcut: None,
            icon_picker_target: None,
            icon_picker_last_folder: None,
            typeahead_buffer: String::new(),
            typeahead_expires_at: None,
            active_resize: None,
            sidebar_open_anim: EaseTween::settled(1.0),
            sidebar_width_anim: EaseTween::settled(init_sidebar_w),
            inspector_open_anim: EaseTween::settled(if s.inspector_open_by_default {
                1.0
            } else {
                0.0
            }),
            inspector_width_anim: EaseTween::settled(init_inspector_w),
            filter_bar_anim: EaseTween::settled(0.0),
            rename_bar_anim: EaseTween::settled(0.0),
            settings_modal_anim: EaseTween::settled(0.0),
            icon_picker_anim: EaseTween::settled(0.0),
            context_menu_anim: EaseTween::settled(0.0),
            toast_anim: EaseTween::settled(0.0),
            tab_open_anims: HashMap::new(),
            closing_tabs: Vec::new(),
            dir_path_copied_until: None,
            tabs,
            quick_access: default_quick_access(),
            workspaces: WorkspaceStore::load_default(),
            volumes,
            entries: Vec::new(),
            parent_entries: Vec::new(),
            child_entries: Vec::new(),
            selected_paths: HashSet::new(),
            primary_selection: None,
            view_mode: initial_view,
            sidebar_collapsed: false,
            inspector_open: s.inspector_open_by_default,
            filters_collapsed: true,
            active_filters: Vec::new(),
            sort_field: SortField::Name,
            sort_direction: SortDirection::Ascending,
            show_hidden: s.show_hidden_files,
            takeaway_expanded: true,
            search_query: String::new(),
            search_focused: false,
            search_scope: initial_scope,
            global_search_results: Vec::new(),
            search_loading: false,
            search_epoch: 0,
            search_cache: HashMap::new(),
            search_hits: Vec::new(),
            renaming_path: None,
            rename_buffer: String::new(),
            context_menu: None,
            toast_message: None,
            toast_expires_at: None,
            preview: ActivePreview::Empty,
            preview_epoch: 0,
            thumbnail_cache: ByteLruCache::new(
                THUMBNAIL_CACHE_MAX_BYTES,
                THUMBNAIL_CACHE_MAX_ITEMS,
            ),
            thumbnail_inflight: HashSet::new(),
            thumbnail_epoch: 0,
            file_icon_cache: ByteLruCache::new(4 * 1024 * 1024, 256),
            custom_icon_cache: ByteLruCache::new(4 * 1024 * 1024, 128),
            orbit_dragging: false,
            last_drag_pos: None,
            disk_space,
            memory_footprint,
            watcher,
            memory_monitor,
            active_timeline: Vec::new(),
            cached_tag_counts: HashMap::new(),
        };

        app.sync_window_theme(window);
        app.reload_active_directory(cx);
        app.start_background_maintenance(cx);
        app
    }

    pub fn sync_window_theme(&mut self, window: &Window) {
        let now_system_dark = is_dark_appearance();
        if self.settings_store.settings.theme_mode == ThemeMode::System
            && now_system_dark != self.system_dark
        {
            self.system_dark = now_system_dark;
            self.theme = VitroTheme::from_mode(
                ThemeMode::System,
                self.system_dark,
                self.theme.reduce_transparency,
            );
            self.window_theme_synced = false;
        }
        if self.window_theme_synced {
            return;
        }
        if let Ok(handle) = HasWindowHandle::window_handle(window)
            && let RawWindowHandle::AppKit(appkit) = handle.as_raw()
        {
            let ptr = appkit.ns_view.as_ptr();
            let appearance_override = match self.settings_store.settings.theme_mode {
                ThemeMode::System => None,
                ThemeMode::Grey | ThemeMode::Black => Some(true),
                ThemeMode::White => Some(false),
            };
            unsafe {
                configure_minimal_window(ptr, appearance_override, self.theme.window_bg_rgb());
            }
            self.window_theme_synced = true;
        }
    }

    pub fn effective_reduce_motion(&self) -> bool {
        self.settings_store.settings.reduce_motion || self.system_reduce_motion
    }

    /// Advance all active UI tweens for the current frame and schedule the next vsync frame
    /// ONLY when an animation is actively in motion (zero CPU usage while idle).
    pub fn tick_animations(&mut self, window: &Window) {
        let now = Instant::now();
        let mut any_active = false;
        any_active |= self.sidebar_open_anim.tick(now);
        any_active |= self.sidebar_width_anim.tick(now);
        any_active |= self.inspector_open_anim.tick(now);
        any_active |= self.inspector_width_anim.tick(now);
        any_active |= self.filter_bar_anim.tick(now);
        any_active |= self.rename_bar_anim.tick(now);
        any_active |= self.settings_modal_anim.tick(now);
        any_active |= self.icon_picker_anim.tick(now);
        any_active |= self.context_menu_anim.tick(now);
        any_active |= self.toast_anim.tick(now);

        for tw in self.tab_open_anims.values_mut() {
            any_active |= tw.tick(now);
        }
        self.tab_open_anims.retain(|_, tw| tw.is_active());

        for closing in &mut self.closing_tabs {
            any_active |= closing.tween.tick(now);
        }
        self.closing_tabs.retain(|c| c.tween.is_active());

        if self.icon_picker_target.is_none() && !self.icon_picker_anim.is_active() {
            self.icon_picker_last_folder = None;
        }

        if any_active {
            window.request_animation_frame();
        }
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast_message = Some(msg.into());
        self.toast_expires_at = Some(Instant::now() + Duration::from_millis(3500));
        let instant = self.effective_reduce_motion();
        self.toast_anim = EaseTween::starting(0.0, 1.0, 150, instant);
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.set_sidebar_collapsed(!self.sidebar_collapsed, cx);
    }

    pub fn set_sidebar_collapsed(&mut self, collapsed: bool, cx: &mut Context<Self>) {
        self.sidebar_collapsed = collapsed;
        let instant = self.effective_reduce_motion();
        self.sidebar_open_anim
            .animate_to(if collapsed { 0.0 } else { 1.0 }, 190, instant);
        cx.notify();
    }

    pub fn set_inspector_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.inspector_open = open;
        if !self.inspector_open {
            self.orbit_dragging = false;
            self.last_drag_pos = None;
        }
        let instant = self.effective_reduce_motion();
        self.inspector_open_anim
            .animate_to(if open { 1.0 } else { 0.0 }, 190, instant);
        cx.notify();
    }

    pub fn toggle_filters(&mut self, cx: &mut Context<Self>) {
        self.filters_collapsed = !self.filters_collapsed;
        let instant = self.effective_reduce_motion();
        self.filter_bar_anim.animate_to(
            if self.filters_collapsed { 0.0 } else { 1.0 },
            170,
            instant,
        );
        cx.notify();
    }

    pub fn set_settings_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.settings_open = open;
        if open {
            self.context_menu = None;
            self.search_focused = false;
            self.cancel_rename_silent();
        } else {
            self.recording_shortcut = None;
        }
        let instant = self.effective_reduce_motion();
        self.settings_modal_anim
            .animate_to(if open { 1.0 } else { 0.0 }, 175, instant);
        cx.notify();
    }

    pub fn toggle_settings(&mut self, cx: &mut Context<Self>) {
        self.set_settings_open(!self.settings_open, cx);
    }

    pub fn open_icon_picker(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        self.context_menu = None;
        self.search_focused = false;
        self.cancel_rename_silent();
        self.icon_picker_target = Some(folder.clone());
        self.icon_picker_last_folder = Some(folder);
        let instant = self.effective_reduce_motion();
        self.icon_picker_anim.animate_to(1.0, 175, instant);
        cx.notify();
    }

    pub fn close_icon_picker(&mut self, cx: &mut Context<Self>) {
        self.icon_picker_target = None;
        let instant = self.effective_reduce_motion();
        self.icon_picker_anim.animate_to(0.0, 165, instant);
        if instant {
            self.icon_picker_last_folder = None;
        }
        cx.notify();
    }

    pub fn open_context_menu(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.context_menu = Some(ContextMenuState { position });
        let instant = self.effective_reduce_motion();
        self.context_menu_anim = EaseTween::starting(0.0, 1.0, 130, instant);
        cx.notify();
    }

    pub fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        if self.context_menu.take().is_some() {
            cx.notify();
        }
    }

    fn cancel_rename_silent(&mut self) {
        if self.renaming_path.take().is_some() {
            self.rename_buffer.clear();
            let instant = self.effective_reduce_motion();
            self.rename_bar_anim.animate_to(0.0, 150, instant);
        }
    }

    pub fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        self.cancel_rename_silent();
        cx.notify();
    }

    pub fn start_resize(&mut self, which: ActiveResize, cx: &mut Context<Self>) {
        self.active_resize = Some(which);
        cx.notify();
    }

    pub fn update_resize_drag(
        &mut self,
        mouse_x: f32,
        viewport_width: f32,
        cx: &mut Context<Self>,
    ) {
        let Some(which) = self.active_resize else {
            return;
        };
        let min_content = 320.0f32;
        match which {
            ActiveResize::Sidebar => {
                let inspector_used = if self.inspector_open {
                    self.inspector_width_anim.value()
                } else {
                    0.0
                };
                let max_w = (viewport_width - inspector_used - min_content)
                    .clamp(MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH);
                let next = mouse_x.clamp(MIN_SIDEBAR_WIDTH, max_w);
                self.sidebar_width_anim.snap(next);
                self.settings_store.settings.sidebar_width = next;
                cx.notify();
            }
            ActiveResize::Inspector => {
                let sidebar_used = if !self.sidebar_collapsed {
                    self.sidebar_width_anim.value()
                } else {
                    0.0
                };
                let max_w = (viewport_width - sidebar_used - min_content)
                    .clamp(MIN_INSPECTOR_WIDTH, MAX_INSPECTOR_WIDTH);
                let next = (viewport_width - mouse_x).clamp(MIN_INSPECTOR_WIDTH, max_w);
                self.inspector_width_anim.snap(next);
                self.settings_store.settings.inspector_width = next;
                cx.notify();
            }
        }
    }

    pub fn finish_resize(&mut self, cx: &mut Context<Self>) {
        if self.active_resize.take().is_some() {
            let _ = self.settings_store.save();
            cx.notify();
        }
    }

    pub fn reset_sidebar_width(&mut self, cx: &mut Context<Self>) {
        self.settings_store.settings.sidebar_width = DEFAULT_SIDEBAR_WIDTH;
        let _ = self.settings_store.save();
        let instant = self.effective_reduce_motion();
        self.sidebar_width_anim
            .animate_to(DEFAULT_SIDEBAR_WIDTH, 180, instant);
        cx.notify();
    }

    pub fn reset_inspector_width(&mut self, cx: &mut Context<Self>) {
        self.settings_store.settings.inspector_width = DEFAULT_INSPECTOR_WIDTH;
        let _ = self.settings_store.save();
        let instant = self.effective_reduce_motion();
        self.inspector_width_anim
            .animate_to(DEFAULT_INSPECTOR_WIDTH, 180, instant);
        cx.notify();
    }

    pub fn is_dir_path_recently_copied(&self) -> bool {
        self.dir_path_copied_until
            .is_some_and(|until| Instant::now() < until)
    }

    pub fn copy_current_dir_path(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        let text = dir.to_string_lossy().into_owned();
        if copy_text_to_pasteboard(&text) {
            self.dir_path_copied_until = Some(Instant::now() + Duration::from_millis(1500));
            self.set_toast("Copied folder path");
            cx.notify();
        }
    }

    pub fn grid_columns(&self) -> usize {
        if self.inspector_open { 3 } else { 4 }
    }

    pub fn is_text_input_active(&self) -> bool {
        self.search_focused
            || self.renaming_path.is_some()
            || self.settings_open
            || self.icon_picker_target.is_some()
            || self.recording_shortcut.is_some()
    }

    pub fn is_global_search_active(&self) -> bool {
        !self.search_query.trim().is_empty() && self.search_scope == SearchScope::Everywhere
    }

    /// Periodic lightweight maintenance loop (500ms): drains FSEvents watcher, polls macOS
    /// `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`, expires toasts, and updates live media clock.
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

                    if let Some(level) = app.memory_monitor.poll_highest() {
                        app.handle_memory_pressure(level);
                        dirty = true;
                    }

                    if let Some(expires_at) = app.toast_expires_at
                        && Instant::now() >= expires_at
                    {
                        app.toast_message = None;
                        app.toast_expires_at = None;
                        dirty = true;
                    }

                    if let Some(copied_until) = app.dir_path_copied_until
                        && Instant::now() >= copied_until
                    {
                        app.dir_path_copied_until = None;
                        dirty = true;
                    }

                    if let Some(watcher) = &app.watcher
                        && !watcher.drain_events().is_empty()
                    {
                        app.search_cache.clear();
                        app.reload_active_directory(cx);
                        dirty = true;
                    }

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

                    if tick_count.is_multiple_of(4) {
                        app.memory_footprint = process_memory_footprint();
                        let now_rm = reduce_motion_enabled();
                        if now_rm != app.system_reduce_motion {
                            app.system_reduce_motion = now_rm;
                            dirty = true;
                        }
                    }

                    if app.settings_store.settings.theme_mode == ThemeMode::System {
                        let now_dark = is_dark_appearance();
                        if now_dark != app.system_dark {
                            app.system_dark = now_dark;
                            app.theme = VitroTheme::from_mode(
                                ThemeMode::System,
                                app.system_dark,
                                app.theme.reduce_transparency,
                            );
                            app.window_theme_synced = false;
                            dirty = true;
                        }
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

    pub fn handle_memory_pressure(&mut self, level: MemoryPressureLevel) {
        match level {
            MemoryPressureLevel::Warning => {
                self.thumbnail_cache.evict_to_bytes(16 * 1024 * 1024);
                self.search_cache.clear();
                self.set_toast("Trimmed caches");
            }
            MemoryPressureLevel::Critical => {
                self.thumbnail_cache.clear();
                self.thumbnail_inflight.clear();
                self.file_icon_cache.clear();
                self.custom_icon_cache.clear();
                self.search_cache.clear();
                release_shared_3d_renderer();
                self.preview = ActivePreview::Empty;
                self.set_toast("Purged preview caches");
            }
            MemoryPressureLevel::Normal => {}
        }
    }

    pub fn current_dir(&self) -> PathBuf {
        self.tabs.active().path.clone()
    }

    pub fn selected_entry(&self) -> Option<&FileEntry> {
        let primary = self.primary_selection.as_ref()?;
        if self.is_global_search_active()
            && let Some(hit) = self.global_search_results.iter().find(|e| &e.path == primary)
        {
            return Some(hit);
        }
        self.entries
            .iter()
            .find(|e| &e.path == primary)
            .or_else(|| self.global_search_results.iter().find(|e| &e.path == primary))
            .or_else(|| self.child_entries.iter().find(|e| &e.path == primary))
            .or_else(|| self.parent_entries.iter().find(|e| &e.path == primary))
    }

    pub fn set_view_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        if mode == ViewMode::Split {
            self.view_mode = ViewMode::Grid;
            self.set_inspector_open(true, cx);
        } else {
            self.view_mode = mode;
        }
        if self.view_mode == ViewMode::Column {
            self.reload_active_directory(cx);
        } else {
            cx.notify();
        }
    }

    pub fn toggle_inspector(&mut self, cx: &mut Context<Self>) {
        self.set_inspector_open(!self.inspector_open, cx);
    }

    pub fn set_search_scope(&mut self, scope: SearchScope, cx: &mut Context<Self>) {
        if self.search_scope == scope {
            return;
        }
        self.search_scope = scope;
        self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
        if !self.search_query.trim().is_empty() {
            self.run_hybrid_search(cx);
        } else {
            cx.notify();
        }
    }

    pub fn set_sort_field(&mut self, field: SortField, cx: &mut Context<Self>) {
        self.sort_field = field;
        self.reload_active_directory(cx);
    }

    pub fn toggle_sort_direction(&mut self, cx: &mut Context<Self>) {
        self.sort_direction = match self.sort_direction {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        };
        self.reload_active_directory(cx);
    }

    pub fn click_sort_column(&mut self, field: SortField, cx: &mut Context<Self>) {
        if self.sort_field == field {
            self.toggle_sort_direction(cx);
        } else {
            self.sort_field = field;
            self.sort_direction = SortDirection::Ascending;
            self.reload_active_directory(cx);
        }
    }

    pub fn reload_active_directory(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        if let Some(watcher) = self.watcher.as_mut() {
            let _ = watcher.watch_directory(&dir);
        }

        let folders_first = self.settings_store.settings.folders_first;
        let entries = read_directory_with_options(
            &dir,
            self.show_hidden,
            &self.active_filters,
            self.sort_field,
            self.sort_direction,
            folders_first,
        )
        .unwrap_or_default();

        self.cached_tag_counts.clear();
        for e in &entries {
            for t in &e.tags {
                *self.cached_tag_counts.entry(t.name.clone()).or_insert(0) += 1;
            }
        }

        // Index visited directory into local SQLite FTS5 asynchronously (never blocks UI).
        if !entries.is_empty() && entries.len() <= 600 {
            let entries_for_idx = entries.clone();
            cx.background_executor()
                .spawn(async move {
                    if let Ok(mut idx) = SearchIndex::open_default() {
                        let _ = idx.upsert_entries(&entries_for_idx);
                    }
                })
                .detach();
        }

        self.parent_entries = if self.view_mode == ViewMode::Column {
            dir.parent()
                .and_then(|p| {
                    read_directory_with_options(
                        p,
                        self.show_hidden,
                        &[],
                        SortField::Name,
                        SortDirection::Ascending,
                        folders_first,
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

        let present: HashSet<&PathBuf> = self.entries.iter().map(|e| &e.path).collect();
        self.selected_paths.retain(|p| present.contains(p));

        let keep_primary = self
            .primary_selection
            .as_ref()
            .is_some_and(|p| present.contains(p));

        if keep_primary {
            if let Some(entry) = self.selected_entry().cloned() {
                self.active_timeline = build_file_timeline(&entry);
                if entry.is_dir {
                    self.child_entries = read_directory_with_options(
                        &entry.path,
                        self.show_hidden,
                        &[],
                        SortField::Name,
                        SortDirection::Ascending,
                        folders_first,
                    )
                    .unwrap_or_default();
                }
            }
        } else if !self.is_global_search_active() {
            self.selected_paths.clear();
            let initial = self.entries.first().cloned();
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

    fn reset_transient_navigation_state(&mut self) {
        self.context_menu = None;
        self.cancel_rename_silent();
        self.search_focused = false;
        self.search_query.clear();
        self.search_hits.clear();
        self.global_search_results.clear();
        self.search_loading = false;
        self.search_epoch = self.search_epoch.wrapping_add(1);
        self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
    }

    pub fn navigate_to(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !path.exists() {
            self.set_toast(format!("Not found: {}", path.display()));
            cx.notify();
            return;
        }
        if !path.is_dir() {
            if let Some(parent) = path.parent() {
                let target_file = path.clone();
                self.reset_transient_navigation_state();
                self.tabs.active_mut().navigate(parent.to_path_buf());
                self.reload_active_directory(cx);
                self.select_path(target_file, false, cx);
            }
            return;
        }
        if path == self.current_dir() && !self.is_global_search_active() {
            self.context_menu = None;
            cx.notify();
            return;
        }
        self.reset_transient_navigation_state();
        self.tabs.active_mut().navigate(path.clone());
        self.settings_store.settings.last_opened_dir = Some(path);
        let _ = self.settings_store.save();
        self.reload_active_directory(cx);
    }

    pub fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.tabs.active_mut().go_back().is_some() {
            self.reset_transient_navigation_state();
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    pub fn go_forward(&mut self, cx: &mut Context<Self>) {
        if self.tabs.active_mut().go_forward().is_some() {
            self.reset_transient_navigation_state();
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    pub fn go_parent(&mut self, cx: &mut Context<Self>) {
        if let Some(parent) = self.current_dir().parent() {
            self.navigate_to(parent.to_path_buf(), cx);
        }
    }

    pub fn go_to_place(&mut self, loc: StartupLocation, cx: &mut Context<Self>) {
        let target = loc.resolve_path(None);
        self.navigate_to(target, cx);
    }

    pub fn refresh_directory(&mut self, cx: &mut Context<Self>) {
        self.search_cache.clear();
        self.reload_active_directory(cx);
        self.set_toast("Refreshed");
        cx.notify();
    }

    pub fn switch_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if self.tabs.switch_to(idx).is_some() {
            self.reset_transient_navigation_state();
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    pub fn next_tab(&mut self, cx: &mut Context<Self>) {
        let len = self.tabs.tabs().len();
        if len > 1 {
            let next = (self.tabs.active_index() + 1) % len;
            self.switch_tab(next, cx);
        }
    }

    pub fn prev_tab(&mut self, cx: &mut Context<Self>) {
        let len = self.tabs.tabs().len();
        if len > 1 {
            let prev = (self.tabs.active_index() + len - 1) % len;
            self.switch_tab(prev, cx);
        }
    }

    pub fn open_new_tab(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        let (new_id, _) = self.tabs.open_tab(dir, None, false);
        let instant = self.effective_reduce_motion();
        if !instant {
            self.tab_open_anims
                .insert(new_id, EaseTween::starting(0.0, 1.0, 180, false));
        }
        self.reset_transient_navigation_state();
        self.evict_inactive_preview();
        self.reload_active_directory(cx);
    }

    pub fn close_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if self.tabs.tabs().len() <= 1 || idx >= self.tabs.tabs().len() {
            return;
        }
        let closing_snapshot = self.tabs.tabs()[idx].clone();
        if let Some(closed_id) = self.tabs.close_tab(idx) {
            self.tab_open_anims.remove(&closed_id);
            let instant = self.effective_reduce_motion();
            if !instant {
                self.closing_tabs.push(ClosingTabAnim {
                    id: closed_id,
                    title: closing_snapshot.title,
                    insert_index: idx,
                    tween: EaseTween::starting(1.0, 0.0, 170, false),
                });
            }
            self.reset_transient_navigation_state();
            self.evict_inactive_preview();
            self.reload_active_directory(cx);
        }
    }

    fn evict_inactive_preview(&mut self) {
        self.preview_epoch = self.preview_epoch.wrapping_add(1);
        self.preview = ActivePreview::Empty;
        release_shared_3d_renderer();
    }

    /// Select an item on right-click while preserving an existing multi-selection
    /// when right-clicking one of the already-selected items.
    pub fn select_for_context_menu(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.selected_paths.contains(&path) && self.selected_paths.len() > 1 {
            self.primary_selection = Some(path);
            self.search_focused = false;
            cx.notify();
        } else {
            self.select_path(path, false, cx);
        }
    }

    pub fn select_path(&mut self, path: PathBuf, additive: bool, cx: &mut Context<Self>) {
        self.context_menu = None;
        self.search_focused = false;
        let next_primary = if additive {
            if self.selected_paths.contains(&path) {
                self.selected_paths.remove(&path);
                if self.primary_selection.as_ref() == Some(&path) {
                    self.selected_paths.iter().next().cloned()
                } else {
                    self.primary_selection.clone()
                }
            } else {
                self.selected_paths.insert(path.clone());
                Some(path)
            }
        } else {
            self.selected_paths.clear();
            self.selected_paths.insert(path.clone());
            Some(path)
        };

        self.primary_selection = next_primary.clone();

        let resolved_entry = next_primary.and_then(|p| {
            self.entries
                .iter()
                .find(|e| e.path == p)
                .cloned()
                .or_else(|| {
                    self.global_search_results
                        .iter()
                        .find(|e| e.path == p)
                        .cloned()
                })
                .or_else(|| inspect_entry_fast(&p).ok())
        });

        match resolved_entry {
            Some(entry) => {
                self.active_timeline = build_file_timeline(&entry);
                if entry.is_dir {
                    let folders_first = self.settings_store.settings.folders_first;
                    self.child_entries = read_directory_with_options(
                        &entry.path,
                        self.show_hidden,
                        &[],
                        SortField::Name,
                        SortDirection::Ascending,
                        folders_first,
                    )
                    .unwrap_or_default();
                    self.evict_inactive_preview();
                } else {
                    self.child_entries.clear();
                    self.load_preview_for_entry(entry, cx);
                }
            }
            None => {
                self.child_entries.clear();
                self.active_timeline.clear();
                self.evict_inactive_preview();
            }
        }
        cx.notify();
    }

    pub fn select_offset(&mut self, delta: isize, cx: &mut Context<Self>) {
        let visible = if self.is_global_search_active() {
            self.global_search_results.clone()
        } else {
            self.filtered_display_entries()
        };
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

        let scroll_row = if self.is_global_search_active() {
            next_idx
        } else {
            match self.view_mode {
                ViewMode::Grid | ViewMode::Split => next_idx / self.grid_columns().max(1),
                ViewMode::List => next_idx,
                _ => return,
            }
        };
        self.list_scroll
            .scroll_to_item(scroll_row, ScrollStrategy::Nearest);
    }

    pub fn select_row_offset(&mut self, row_delta: isize, cx: &mut Context<Self>) {
        let step = if self.is_global_search_active() {
            row_delta
        } else {
            match self.view_mode {
                ViewMode::Grid | ViewMode::Split => row_delta * self.grid_columns() as isize,
                _ => row_delta,
            }
        };
        self.select_offset(step, cx);
    }

    /// Navigate search results with Up/Down while keeping the search field focused.
    pub fn select_search_offset(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.select_offset(delta, cx);
        self.search_focused = true;
        cx.notify();
    }

    /// Column-aware horizontal navigation: in Column view Left goes to parent folder and Right
    /// enters the selected folder; in Grid/List/Gallery it moves selection by ±1.
    pub fn select_horizontal(&mut self, delta: isize, cx: &mut Context<Self>) {
        if !self.is_global_search_active() && self.view_mode == ViewMode::Column {
            if delta < 0 {
                self.go_parent(cx);
            } else if delta > 0
                && let Some(entry) = self.selected_entry().cloned()
                && entry.is_dir
                && entry.extension != "app"
            {
                self.navigate_to(entry.path, cx);
            }
            return;
        }
        self.select_offset(delta, cx);
    }

    pub fn select_first(&mut self, cx: &mut Context<Self>) {
        let visible = if self.is_global_search_active() {
            self.global_search_results.clone()
        } else {
            self.filtered_display_entries()
        };
        if let Some(first) = visible.first() {
            self.select_path(first.path.clone(), false, cx);
            self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
        }
    }

    pub fn select_last(&mut self, cx: &mut Context<Self>) {
        let visible = if self.is_global_search_active() {
            self.global_search_results.clone()
        } else {
            self.filtered_display_entries()
        };
        if let Some(last) = visible.last() {
            let last_idx = visible.len().saturating_sub(1);
            self.select_path(last.path.clone(), false, cx);
            let scroll_row = if self.is_global_search_active() {
                last_idx
            } else {
                match self.view_mode {
                    ViewMode::Grid | ViewMode::Split => last_idx / self.grid_columns().max(1),
                    ViewMode::List => last_idx,
                    _ => return,
                }
            };
            self.list_scroll
                .scroll_to_item(scroll_row, ScrollStrategy::Bottom);
        }
    }

    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        let visible = if self.is_global_search_active() {
            self.global_search_results.clone()
        } else {
            self.filtered_display_entries()
        };
        if visible.is_empty() {
            return;
        }
        self.selected_paths = visible.iter().map(|e| e.path.clone()).collect();
        if self.primary_selection.is_none()
            || !self
                .primary_selection
                .as_ref()
                .is_some_and(|p| self.selected_paths.contains(p))
        {
            self.primary_selection = Some(visible[0].path.clone());
        }
        cx.notify();
    }

    /// Finder-style type-ahead quick jump: typing characters in the browser jumps straight
    /// to the matching file/folder and scrolls it into view.
    pub fn handle_typeahead_char(&mut self, ch: &str, cx: &mut Context<Self>) {
        let now = Instant::now();
        let expired = self
            .typeahead_expires_at
            .is_none_or(|until| now >= until);
        if expired {
            self.typeahead_buffer.clear();
        }
        let lower = ch.to_ascii_lowercase();
        let repeated_single = self.typeahead_buffer == lower && lower.chars().count() == 1;
        if !repeated_single {
            self.typeahead_buffer.push_str(&lower);
        }
        self.typeahead_expires_at = Some(now + Duration::from_millis(900));

        let visible = if self.is_global_search_active() {
            self.global_search_results.clone()
        } else {
            self.filtered_display_entries()
        };
        if visible.is_empty() {
            return;
        }

        let needle = self.typeahead_buffer.clone();
        let cur_idx = self
            .primary_selection
            .as_ref()
            .and_then(|p| visible.iter().position(|e| &e.path == p));

        let start = if repeated_single {
            cur_idx.map(|i| (i + 1) % visible.len()).unwrap_or(0)
        } else {
            0
        };

        let found_idx = (0..visible.len())
            .map(|offset| (start + offset) % visible.len())
            .find(|&i| visible[i].name.to_ascii_lowercase().starts_with(&needle));

        if let Some(idx) = found_idx {
            let path = visible[idx].path.clone();
            self.select_path(path, false, cx);
            let scroll_row = if self.is_global_search_active() {
                idx
            } else {
                match self.view_mode {
                    ViewMode::Grid | ViewMode::Split => idx / self.grid_columns().max(1),
                    ViewMode::List => idx,
                    _ => return,
                }
            };
            self.list_scroll
                .scroll_to_item(scroll_row, ScrollStrategy::Nearest);
        }
    }

    pub fn open_selected(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.selected_entry().cloned() else {
            return;
        };
        if entry.is_dir && entry.extension != "app" {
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
        self.global_search_results.clear();
        self.search_loading = false;
        self.search_epoch = self.search_epoch.wrapping_add(1);
        self.reload_active_directory(cx);
    }

    /// Non-blocking, debounced, cached global search powered by native macOS Spotlight (`MDQuery`)
    /// merged with instant local folder matches and SQLite FTS5 hits.
    pub fn run_hybrid_search(&mut self, cx: &mut Context<Self>) {
        let q = self.search_query.trim().to_string();
        self.search_epoch = self.search_epoch.wrapping_add(1);
        let epoch = self.search_epoch;

        if q.is_empty() {
            self.search_hits.clear();
            self.global_search_results.clear();
            self.search_loading = false;
            cx.notify();
            return;
        }

        if self.search_scope == SearchScope::CurrentFolder {
            self.search_loading = false;
            cx.notify();
            return;
        }

        // 0ms cache hit for rapid backspacing or repeated queries (12s TTL).
        let cache_key = q.to_ascii_lowercase();
        if let Some((cached_at, cached_results)) = self.search_cache.get(&cache_key)
            && cached_at.elapsed() < Duration::from_secs(12)
        {
            self.global_search_results = cached_results.clone();
            self.search_loading = false;
            self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
            cx.notify();
            return;
        }

        // Show immediate 0ms local matches while background Spotlight query runs.
        let local_matches = self.filtered_display_entries();
        if !local_matches.is_empty() {
            self.global_search_results = local_matches.clone();
        }
        self.search_loading = true;
        cx.notify();

        let current_dir = self.current_dir();
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"));
        let mut scope_roots = vec![home];
        let apps = PathBuf::from("/Applications");
        if apps.exists() {
            scope_roots.push(apps);
        }
        for vol in &self.volumes {
            if vol.path != Path::new("/") && !scope_roots.iter().any(|r| vol.path.starts_with(r)) {
                scope_roots.push(vol.path.clone());
            }
        }
        let active_filters = self.active_filters.clone();
        let exclude_noisy = self.settings_store.settings.exclude_build_cache_in_search;

        cx.spawn(async move |this, cx| {
            // Brief debounce so fast typing never queues redundant Spotlight queries.
            cx.background_executor()
                .timer(Duration::from_millis(55))
                .await;

            let still_current = this
                .read_with(cx, |app, _| app.search_epoch == epoch)
                .unwrap_or(false);
            if !still_current {
                return;
            }

            let q_bg = q.clone();
            let dir_bg = current_dir.clone();
            let merged = cx
                .background_executor()
                .spawn(async move {
                    let mut results =
                        spotlight_search(&q_bg, &scope_roots, &dir_bg, 64, exclude_noisy);
                    let mut seen: HashSet<PathBuf> =
                        results.iter().map(|e| e.path.clone()).collect();

                    // Merge local directory hits at the front if not already returned by Spotlight.
                    let mut front_local = Vec::new();
                    for item in local_matches {
                        if seen.insert(item.path.clone()) {
                            front_local.push(item);
                        }
                    }
                    if !front_local.is_empty() {
                        front_local.extend(results);
                        results = front_local;
                    }

                    // Merge SQLite FTS5 content/metadata hits for unindexed folders or text snippets.
                    if results.len() < 64
                        && let Ok(idx) = SearchIndex::open_default()
                        && let Ok(fts_hits) = idx.query(&q_bg, 30)
                    {
                        for hit in fts_hits {
                            if seen.insert(hit.path.clone())
                                && let Ok(entry) = inspect_entry_fast(&hit.path)
                            {
                                results.push(entry);
                            }
                        }
                    }

                    if !active_filters.is_empty() {
                        results.retain(|e| active_filters.iter().all(|c| c.matches(e)));
                    }

                    results.truncate(80);
                    results
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                if app.search_epoch != epoch {
                    return;
                }
                if app.search_cache.len() >= 32 {
                    app.search_cache.clear();
                }
                app.search_cache
                    .insert(cache_key, (Instant::now(), merged.clone()));
                app.global_search_results = merged;
                app.search_loading = false;
                app.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
                cx.notify();
            });
        })
        .detach();
    }

    /// Entries filtered synchronously inside the active directory.
    pub fn filtered_display_entries(&self) -> Vec<FileEntry> {
        let q = self.search_query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.entries.clone();
        }
        let parsed = vitro_core::parse_hybrid_query(&q);
        let has_structured = !parsed.kinds.is_empty()
            || !parsed.tags.is_empty()
            || !parsed.extensions.is_empty()
            || parsed.modified_within_days.is_some()
            || !parsed.keywords.is_empty()
            || parsed.glob_pattern.is_some();

        self.entries
            .iter()
            .filter(|e| {
                let name_low = e.name.to_ascii_lowercase();
                if !has_structured {
                    return name_low.contains(&q);
                }
                let kind_ok = parsed.kinds.is_empty() || parsed.kinds.contains(&e.kind);
                let tag_ok = parsed.tags.is_empty() || parsed.tags.iter().all(|t| e.has_tag(t));
                let ext_ok = parsed.extensions.is_empty()
                    || parsed
                        .extensions
                        .iter()
                        .any(|ext| e.extension.eq_ignore_ascii_case(ext));
                let date_ok = parsed
                    .modified_within_days
                    .is_none_or(|days| e.modified_within_days(days));
                let kw_ok = parsed.keywords.is_empty()
                    || parsed
                        .keywords
                        .iter()
                        .all(|kw| name_low.contains(kw) || e.extension.contains(kw));
                let glob_ok = parsed
                    .glob_pattern
                    .as_ref()
                    .is_none_or(|g| glob_matches(g, &name_low));
                (kind_ok && tag_ok && ext_ok && date_ok && kw_ok && glob_ok)
                    || name_low.contains(&q)
            })
            .cloned()
            .collect()
    }

    /// Return the native macOS Finder file-type icon (`NSWorkspace::iconForFile`) for files and
    /// macOS packages/apps, cached compactly by extension (or full path for `.app`/`.xcodeproj`).
    /// Regular folders return `None` so they keep Vitro's minimalist monochrome folder icon.
    pub fn native_file_icon(&mut self, entry: &FileEntry) -> Option<Arc<RenderImage>> {
        let is_pkg = crate::icons::is_package_entry(entry);
        if entry.is_dir && !is_pkg {
            return None;
        }
        let key = if is_pkg {
            format!("pkg:{}", entry.path.display())
        } else if !entry.extension.is_empty() {
            format!("ext:{}", entry.extension)
        } else {
            "ext:__generic__".to_string()
        };

        if let Some(cached) = self.file_icon_cache.get(&key) {
            return Some(Arc::clone(cached));
        }

        let bmp = native_file_icon_for_path(&entry.path, 64)?;
        let bytes = bmp.byte_len();
        let render_img = bgra_to_render_image(bmp.width, bmp.height, bmp.bgra)?;
        self.file_icon_cache
            .insert(key, Arc::clone(&render_img), bytes);
        Some(render_img)
    }

    /// Request a native macOS `QLThumbnailGenerator` thumbnail asynchronously for a visible item.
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
            payload,
            media_player: Some(player),
            video_duration_secs,
            video_current_secs,
            ..
        } = &mut self.preview
        {
            let target = (*video_duration_secs * frac.clamp(0.0, 1.0) as f64).max(0.0);
            player.seek_to(target);
            *video_current_secs = target;
            let is_video = matches!(payload.as_ref(), PreviewPayload::Video { .. });
            Some((path.clone(), target, is_video))
        } else {
            None
        };

        if let Some((path, target, is_video)) = target_info {
            if is_video
                && let Ok(still) = extract_video_frame(&path, target, 960.0)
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
                    entry.tags = updated.clone();
                    self.active_timeline = build_file_timeline(entry);
                }
                if let Some(entry) = self
                    .global_search_results
                    .iter_mut()
                    .find(|e| e.path == path)
                {
                    entry.tags = updated;
                    self.active_timeline = build_file_timeline(entry);
                }
                self.set_toast(format!("Tag updated: {}", status.name()));
            }
            Err(err) => {
                self.set_toast(format!("Tag sync failed: {err}"));
            }
        }
        cx.notify();
    }

    pub fn toggle_favorite_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        let now_fav = self.workspaces.toggle_favorite(&path);
        self.set_toast(if now_fav {
            "Added to Favorites"
        } else {
            "Removed from Favorites"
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
                self.set_toast("Unable to open Share sheet");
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
            self.set_toast(format!("Copied {} item(s)", paths.len()));
        }
        cx.notify();
    }

    pub fn paste_from_clipboard(&mut self, cx: &mut Context<Self>) {
        let sources = read_files_from_pasteboard();
        if sources.is_empty() {
            self.set_toast("Clipboard has no files");
            cx.notify();
            return;
        }
        let target_dir = self.current_dir();
        let count = sources.len();
        self.set_toast(format!("Pasting {count} item(s)…"));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (pasted, last_err) = cx
                .background_executor()
                .spawn(async move {
                    let mut ok = 0usize;
                    let mut err_msg: Option<String> = None;
                    for src in sources {
                        match copy_entry(&src, &target_dir) {
                            Ok(_) => ok += 1,
                            Err(e) => err_msg = Some(e.to_string()),
                        }
                    }
                    (ok, err_msg)
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.search_cache.clear();
                if pasted == 0
                    && let Some(err) = last_err
                {
                    app.set_toast(format!("Paste failed: {err}"));
                    cx.notify();
                } else {
                    app.set_toast(format!("Pasted {pasted} item(s)"));
                    app.reload_active_directory(cx);
                }
            });
        })
        .detach();
    }

    pub fn duplicate_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        let label = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.set_toast(format!("Duplicating {label}…"));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { duplicate_entry(&path) })
                .await;

            let _ = this.update(cx, |app, cx| match res {
                Ok(dst) => {
                    app.search_cache.clear();
                    app.set_toast(format!(
                        "Duplicated → {}",
                        dst.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    app.reload_active_directory(cx);
                }
                Err(err) => {
                    app.set_toast(format!("Duplicate failed: {err}"));
                    cx.notify();
                }
            });
        })
        .detach();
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
        let mut trashed_paths: HashSet<PathBuf> = HashSet::new();
        let mut last_err: Option<String> = None;
        for p in &paths {
            match trash_entry(p) {
                Ok(()) => {
                    trashed_paths.insert(p.clone());
                }
                Err(err) => {
                    last_err = Some(err.to_string());
                }
            }
        }
        let trashed = trashed_paths.len();
        if trashed == 0 {
            let msg = last_err.unwrap_or_else(|| "permission denied".to_string());
            self.set_toast(format!("Move to Trash failed: {msg}"));
            cx.notify();
            return;
        }
        self.global_search_results
            .retain(|e| !trashed_paths.contains(&e.path));
        self.selected_paths.retain(|p| !trashed_paths.contains(p));
        if self
            .primary_selection
            .as_ref()
            .is_some_and(|p| trashed_paths.contains(p))
        {
            self.primary_selection = None;
        }
        self.evict_inactive_preview();
        self.search_cache.clear();
        if let Some(err) = last_err {
            self.set_toast(format!("Trashed {trashed} item(s) (some failed: {err})"));
        } else if trashed == 1 {
            self.set_toast("Moved to Trash");
        } else {
            self.set_toast(format!("Moved {trashed} items to Trash"));
        }
        self.reload_active_directory(cx);
    }

    pub fn create_new_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        match create_folder(&dir, "Untitled Folder") {
            Ok(created) => {
                let created_name = created
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                self.set_toast(format!("Created {created_name}"));
                self.reload_active_directory(cx);
                self.select_path(created.clone(), false, cx);
                self.renaming_path = Some(created);
                self.rename_buffer = created_name;
                let instant = self.effective_reduce_motion();
                self.rename_bar_anim.animate_to(1.0, 160, instant);
                cx.notify();
            }
            Err(err) => {
                self.set_toast(format!("New folder failed: {err}"));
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
        let instant = self.effective_reduce_motion();
        self.rename_bar_anim.animate_to(1.0, 160, instant);
        cx.notify();
    }

    pub fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some(src) = self.renaming_path.take() else {
            return;
        };
        let new_name = self.rename_buffer.trim().to_string();
        self.rename_buffer.clear();
        let instant = self.effective_reduce_motion();
        self.rename_bar_anim.animate_to(0.0, 150, instant);
        if new_name.is_empty() || src.file_name() == Some(OsStr::new(&new_name)) {
            cx.notify();
            return;
        }
        match rename_entry(&src, &new_name) {
            Ok(dst) => {
                self.settings_store.rename_folder_icon(&src, dst.clone());
                if let Some(hit) = self
                    .global_search_results
                    .iter_mut()
                    .find(|e| e.path == src)
                {
                    hit.path = dst.clone();
                    hit.name = new_name.clone();
                }
                self.search_cache.clear();
                self.set_toast(format!("Renamed to {new_name}"));
                self.reload_active_directory(cx);
                self.select_path(dst, false, cx);
            }
            Err(err) => {
                self.set_toast(format!("Rename failed: {err}"));
                cx.notify();
            }
        }
    }

    pub fn compress_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        let label = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.set_toast(format!("Compressing {label}…"));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { compress_to_zip(&path) })
                .await;

            let _ = this.update(cx, |app, cx| match res {
                Ok(archive) => {
                    app.set_toast(format!(
                        "Compressed → {}",
                        archive.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    app.reload_active_directory(cx);
                }
                Err(err) => {
                    app.set_toast(format!("Compress failed: {err}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn export_pdf_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        match export_text_file_to_pdf(&path) {
            Ok(pdf_path) => {
                self.set_toast(format!(
                    "Exported → {}",
                    pdf_path.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.set_toast(format!("Export PDF failed: {err}"));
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
                self.set_toast(format!(
                    "Optimized → {} ({verts}v / {tris}t)",
                    out.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.set_toast(format!("Optimize failed: {err}"));
                cx.notify();
            }
        }
    }

    pub fn drop_move_into_folder(&mut self, src: &Path, target_folder: &Path, cx: &mut Context<Self>) {
        if src == target_folder || src.parent() == Some(target_folder) || !target_folder.is_dir() {
            return;
        }
        match move_entry(src, target_folder) {
            Ok(_) => {
                self.search_cache.clear();
                self.set_toast(format!(
                    "Moved {} → {}",
                    src.file_name().unwrap_or_default().to_string_lossy(),
                    target_folder.file_name().unwrap_or_default().to_string_lossy()
                ));
                self.reload_active_directory(cx);
            }
            Err(err) => {
                self.set_toast(format!("Move failed: {err}"));
                cx.notify();
            }
        }
    }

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
            self.search_cache.clear();
            self.set_toast(format!("Copied {copied} item(s)"));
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
                        self.set_toast(format!(
                            "Saved still → {}",
                            out.file_name().unwrap_or_default().to_string_lossy()
                        ));
                        self.reload_active_directory(cx);
                        return;
                    }
                }
                self.set_toast("Failed to write PNG still");
            }
            Err(err) => {
                self.set_toast(format!("Extract still failed: {err}"));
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
            self.set_toast("Copied path");
        }
        cx.notify();
    }

    pub fn quick_look_selected(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.primary_selection.clone() else {
            return;
        };
        if let Err(err) = open_quick_look(&path) {
            self.set_toast(format!("Quick Look error: {err}"));
            cx.notify();
        }
    }

    pub fn reveal_selected_in_finder(&mut self) {
        if let Some(path) = self.primary_selection.as_ref() {
            reveal_in_finder(path);
        }
    }

    /// Pin a folder to the left sidebar (used by drag-to-sidebar, context menu, and Quick View).
    pub fn pin_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !path.is_dir() {
            self.set_toast("Only folders can be pinned");
            cx.notify();
            return;
        }
        let name = vitro_core::tabs::title_for_path(&path);
        if self.workspaces.add_project(name.clone(), path, TagColor::Gray) {
            self.set_toast(format!("Pinned '{name}'"));
        } else {
            self.set_toast(format!("'{name}' is already pinned"));
        }
        cx.notify();
    }

    pub fn toggle_pin_path(&mut self, path: &Path, cx: &mut Context<Self>) {
        let name = vitro_core::tabs::title_for_path(path);
        if self.workspaces.is_pinned(path) {
            self.workspaces.remove_project_by_path(path);
            self.set_toast(format!("Unpinned '{name}'"));
        } else if path.is_dir() {
            self.workspaces
                .add_project(name.clone(), path.to_path_buf(), TagColor::Gray);
            self.set_toast(format!("Pinned '{name}'"));
        } else {
            self.set_toast("Only folders can be pinned");
        }
        cx.notify();
    }

    pub fn toggle_pin_current_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self.current_dir();
        self.toggle_pin_path(&dir, cx);
    }

    pub fn toggle_pin_selected_folder(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.selected_entry().cloned() else {
            return;
        };
        if entry.is_dir {
            self.toggle_pin_path(&entry.path, cx);
        }
    }

    pub fn pin_external_drop(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let mut pinned = 0usize;
        for p in paths {
            if p.is_dir() {
                let name = vitro_core::tabs::title_for_path(p);
                if self.workspaces.add_project(name, p.clone(), TagColor::Gray) {
                    pinned += 1;
                }
            }
        }
        if pinned > 0 {
            self.set_toast(format!("Pinned {pinned} folder(s)"));
        } else {
            self.set_toast("Drop folders to pin to sidebar");
        }
        cx.notify();
    }

    pub fn unpin_workspace(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.workspaces.remove_project(id) {
            self.set_toast("Unpinned folder");
            cx.notify();
        }
    }

    pub fn folder_icon_override(&self, path: &Path) -> Option<FolderIconOverride> {
        self.settings_store
            .settings
            .custom_folder_icons
            .get(path)
            .cloned()
    }

    pub fn load_custom_folder_image(&mut self, img_path: &Path) -> Option<Arc<RenderImage>> {
        if let Some(cached) = self.custom_icon_cache.get(&img_path.to_path_buf()) {
            return Some(Arc::clone(cached));
        }
        let bmp = load_custom_icon_bitmap(img_path, 128)?;
        let bytes = bmp.byte_len();
        let render_img = bgra_to_render_image(bmp.width, bmp.height, bmp.bgra)?;
        self.custom_icon_cache
            .insert(img_path.to_path_buf(), Arc::clone(&render_img), bytes);
        Some(render_img)
    }

    pub fn open_icon_picker_for_selected(&mut self, cx: &mut Context<Self>) {
        if let Some(entry) = self.selected_entry().cloned()
            && entry.is_dir
        {
            self.open_icon_picker(entry.path, cx);
        }
    }

    pub fn set_folder_icon_preset(
        &mut self,
        folder: PathBuf,
        preset_id: String,
        cx: &mut Context<Self>,
    ) {
        self.settings_store
            .set_folder_icon(folder, FolderIconOverride::Preset(preset_id));
        self.set_toast("Updated folder icon");
        cx.notify();
    }

    pub fn reset_folder_icon(&mut self, folder: &Path, cx: &mut Context<Self>) {
        if let Some(FolderIconOverride::ImageFile(p)) =
            self.settings_store.settings.custom_folder_icons.get(folder)
        {
            self.custom_icon_cache.remove(p);
        }
        if self.settings_store.remove_folder_icon(folder) {
            self.set_toast("Reset folder icon");
            cx.notify();
        }
    }

    /// Open native macOS file dialog to pick any custom image (`.png`, `.jpg`, `.webp`, `.icns`, `.svg`, etc.)
    /// and store a compact `128×128` PNG copy in Vitro's Application Support folder.
    pub fn prompt_custom_folder_icon_image(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from("Choose Folder Icon")),
        });

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(src_path) = paths.into_iter().next() else {
                return;
            };

            let folder_clone = folder.clone();
            let saved = cx
                .background_executor()
                .spawn(async move { import_custom_folder_icon_png(&folder_clone, &src_path) })
                .await;

            let _ = this.update(cx, |app, cx| match saved {
                Ok(dest_png) => {
                    app.custom_icon_cache.remove(&dest_png);
                    app.settings_store.set_folder_icon(
                        folder,
                        FolderIconOverride::ImageFile(dest_png),
                    );
                    app.set_toast("Applied custom folder icon");
                    cx.notify();
                }
                Err(err) => {
                    app.set_toast(format!("Could not load icon: {err}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Pick a folder from Settings -> Folders & Storage and immediately open the Icon Picker for it.
    pub fn prompt_folder_for_custom_icon(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(SharedString::from("Select Folder")),
        });

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |app, cx| {
                if folder.is_dir() {
                    app.set_settings_open(false, cx);
                    app.open_icon_picker(folder, cx);
                }
            });
        })
        .detach();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode, window: &Window, cx: &mut Context<Self>) {
        let prev_dark = self.theme.dark;
        self.system_dark = is_dark_appearance();
        self.settings_store.settings.theme_mode = mode;
        let _ = self.settings_store.save();
        self.theme =
            VitroTheme::from_mode(mode, self.system_dark, self.theme.reduce_transparency);
        self.window_theme_synced = false;
        self.sync_window_theme(window);

        if prev_dark != self.theme.dark {
            let needs_code_reload = matches!(
                &self.preview,
                ActivePreview::Loaded { payload, .. } if matches!(payload.as_ref(), PreviewPayload::Code { .. })
            );
            if needs_code_reload && let Some(entry) = self.selected_entry().cloned() {
                self.load_preview_for_entry(entry, cx);
            }
        }
        cx.notify();
    }

    pub fn toggle_appearance(&mut self, window: &Window, cx: &mut Context<Self>) {
        let next = self.settings_store.settings.theme_mode.next();
        self.set_theme_mode(next, window, cx);
        self.set_toast(format!("Theme: {}", next.label()));
        cx.notify();
    }

    pub fn set_density(&mut self, density: ListDensity, cx: &mut Context<Self>) {
        self.settings_store.settings.density = density;
        let _ = self.settings_store.save();
        cx.notify();
    }

    pub fn toggle_hidden_files(&mut self, cx: &mut Context<Self>) {
        self.show_hidden = !self.show_hidden;
        self.settings_store.settings.show_hidden_files = self.show_hidden;
        let _ = self.settings_store.save();
        self.reload_active_directory(cx);
    }

    pub fn set_default_search_scope(
        &mut self,
        scope: SearchScopeSetting,
        cx: &mut Context<Self>,
    ) {
        self.settings_store.settings.default_search_scope = scope;
        let _ = self.settings_store.save();
        let live_scope = match scope {
            SearchScopeSetting::Everywhere => SearchScope::Everywhere,
            SearchScopeSetting::CurrentFolder => SearchScope::CurrentFolder,
        };
        self.set_search_scope(live_scope, cx);
    }

    pub fn clear_all_caches(&mut self, cx: &mut Context<Self>) {
        self.thumbnail_cache.clear();
        self.thumbnail_inflight.clear();
        self.file_icon_cache.clear();
        self.custom_icon_cache.clear();
        self.search_cache.clear();
        self.set_toast("Cleared caches");
        cx.notify();
    }

    pub fn start_recording_shortcut(&mut self, action: ShortcutAction, cx: &mut Context<Self>) {
        self.recording_shortcut = Some(action);
        cx.notify();
    }

    pub fn cancel_recording_shortcut(&mut self, cx: &mut Context<Self>) {
        if self.recording_shortcut.take().is_some() {
            cx.notify();
        }
    }

    pub fn record_shortcut_keystroke(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) {
        let Some(action) = self.recording_shortcut else {
            return;
        };
        if keystroke.is_modifier_key() {
            return;
        }
        let spec = keystroke.unparse(cx.platform_info().os);
        if spec == "cmd-q" {
            self.recording_shortcut = None;
            self.set_toast("⌘Q is reserved for Quit Vitro");
            cx.notify();
            return;
        }
        if !keymap::validate_binding_spec(&spec, cx) {
            self.recording_shortcut = None;
            self.set_toast("Unsupported key combination");
            cx.notify();
            return;
        }
        self.recording_shortcut = None;
        let displaced = self.settings_store.set_shortcut(action, spec.clone());
        keymap::apply_keybindings(&self.settings_store.settings, cx);

        let pretty = format_shortcut_display(&spec);
        if let Some(other) = displaced {
            self.set_toast(format!(
                "Set {} → {pretty} (unbound {})",
                action.label(),
                other.label()
            ));
        } else {
            self.set_toast(format!("Set {} → {pretty}", action.label()));
        }
        cx.notify();
    }

    pub fn unbind_shortcut(&mut self, action: ShortcutAction, cx: &mut Context<Self>) {
        if self.recording_shortcut == Some(action) {
            self.recording_shortcut = None;
        }
        self.settings_store.set_shortcut(action, String::new());
        keymap::apply_keybindings(&self.settings_store.settings, cx);
        self.set_toast(format!("Unbound {}", action.label()));
        cx.notify();
    }

    pub fn reset_shortcut(&mut self, action: ShortcutAction, cx: &mut Context<Self>) {
        if self.recording_shortcut == Some(action) {
            self.recording_shortcut = None;
        }
        self.settings_store.reset_shortcut(action);
        keymap::apply_keybindings(&self.settings_store.settings, cx);
        self.set_toast(format!("Reset {} to default", action.label()));
        cx.notify();
    }

    pub fn reset_all_shortcuts(&mut self, cx: &mut Context<Self>) {
        self.recording_shortcut = None;
        self.settings_store.reset_all_shortcuts();
        keymap::apply_keybindings(&self.settings_store.settings, cx);
        self.set_toast("All shortcuts reset to defaults");
        cx.notify();
    }

    pub fn reset_all_settings(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.recording_shortcut = None;
        self.settings_store.reset_defaults();
        let s = self.settings_store.settings.clone();
        self.show_hidden = s.show_hidden_files;
        self.set_inspector_open(s.inspector_open_by_default, cx);
        self.reset_sidebar_width(cx);
        self.reset_inspector_width(cx);
        self.search_scope = SearchScope::Everywhere;
        self.custom_icon_cache.clear();
        keymap::apply_keybindings(&self.settings_store.settings, cx);
        self.set_theme_mode(s.theme_mode, window, cx);
        self.set_toast("Settings reset to defaults");
        self.reload_active_directory(cx);
    }

    pub fn selection_total_bytes(&self) -> u64 {
        let source = if self.is_global_search_active() {
            &self.global_search_results
        } else {
            &self.entries
        };
        source
            .iter()
            .filter(|e| self.selected_paths.contains(&e.path))
            .map(|e| e.size_bytes)
            .sum()
    }
}

/// Simple wildcard glob matcher supporting `*` and `?` (case-sensitive; callers pass lowercased strings).
pub fn glob_matches(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_idx: Option<usize> = None;
    let mut match_idx = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

pub fn bgra_to_render_image(width: u32, height: u32, bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let img = RgbaImage::from_raw(width, height, bgra)?;
    Some(Arc::new(RenderImage::new(smallvec![Frame::new(img)])))
}

fn import_custom_folder_icon_png(folder: &Path, src_image: &Path) -> anyhow::Result<PathBuf> {
    let ext = src_image
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let rgba_img: RgbaImage = if ext == "svg" {
        let bytes = std::fs::read(src_image)?;
        let renderer = gpui::SvgRenderer::new(Arc::new(()));
        let parsed = renderer
            .parse_svg(&bytes)
            .map_err(|e| anyhow::anyhow!("invalid SVG: {e}"))?;
        let rendered = renderer
            .render_parsed(
                &parsed,
                gpui::SvgSize::Size(gpui::Size {
                    width: gpui::DevicePixels(128),
                    height: gpui::DevicePixels(128),
                }),
            )
            .map_err(|e| anyhow::anyhow!("SVG raster failed: {e}"))?;
        let mut buf = rendered
            .as_bytes(0)
            .ok_or_else(|| anyhow::anyhow!("empty SVG raster"))?
            .to_vec();
        for px in buf.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
        }
        let sz = rendered.size(0);
        let raw_img = RgbaImage::from_raw(sz.width.0 as u32, sz.height.0 as u32, buf)
            .ok_or_else(|| anyhow::anyhow!("invalid SVG dimensions"))?;
        if raw_img.width() > 128 || raw_img.height() > 128 {
            image::DynamicImage::ImageRgba8(raw_img)
                .thumbnail(128, 128)
                .to_rgba8()
        } else {
            raw_img
        }
    } else if let Some(mut bmp) = load_custom_icon_bitmap(src_image, 128) {
        for px in bmp.bgra.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
            let a = px[3];
            if a > 0 && a < 255 {
                let af = a as f32 / 255.0;
                px[0] = ((px[0] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                px[1] = ((px[1] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                px[2] = ((px[2] as f32 / af).round().clamp(0.0, 255.0)) as u8;
            }
        }
        RgbaImage::from_raw(bmp.width, bmp.height, bmp.bgra)
            .ok_or_else(|| anyhow::anyhow!("invalid image bitmap"))?
    } else {
        let img = image::ImageReader::open(src_image)?
            .with_guessed_format()?
            .decode()?;
        img.thumbnail(128, 128).to_rgba8()
    };

    let dest_dir = folder_icons_dir();
    std::fs::create_dir_all(&dest_dir)?;
    let mut hasher = DefaultHasher::new();
    folder.hash(&mut hasher);
    chrono::Utc::now().timestamp_nanos_opt().hash(&mut hasher);
    let filename = format!("folder_{:016x}.png", hasher.finish());
    let dest_path = dest_dir.join(filename);
    rgba_img.save(&dest_path)?;
    Ok(dest_path)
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

#[cfg(test)]
mod tests {
    use super::glob_matches;

    #[test]
    fn glob_matches_wildcards_accurately() {
        assert!(glob_matches("*.pdf", "report.pdf"));
        assert!(!glob_matches("*.pdf", "report.pdf.bak"));
        assert!(glob_matches("hero_*.png", "hero_banner.png"));
        assert!(glob_matches("v?.rs", "v1.rs"));
        assert!(!glob_matches("v?.rs", "v10.rs"));
    }
}
