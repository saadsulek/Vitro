# Vitro — Phased Delivery Plan

**Governance:** Every milestone ends with verified `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and (for UI/app milestones) runtime launch & memory measurement (`ps -o rss=` / `footprint`).

---

## Milestone 1: Workspace Scaffold, Core File Engine & Liquid Glass Window Shell
**Goal:** Bootable native Rust GPUI + AppKit `Vitro` macOS application with authentic Liquid Glass window chrome, live sidebar navigation, multi-tab strip, and core filesystem engine.

- **1.1 Workspace & Build Setup**
  - Initialize Cargo workspace (`vitro-core`, `vitro-macos`, `vitro-preview`, `vitro-ui`) with strict clippy lints and release memory profile.
- **1.2 `vitro-core` Foundation**
  - `FileEntry`, `FileKind`, `FinderTag` (macOS 7-color palette + custom tags), `ViewMode`, `FilterChip`, `SortSpec`.
  - Async/non-blocking directory listing with folder item counts ("deck stack" counts), hidden-file toggle, and deterministic sorting.
  - Multi-tab manager (`TabManager`) with per-tab Back/Forward history stacks and active-tab focus.
  - Real macOS extended attribute tag reader/writer (`com.apple.metadata:_kMDItemUserTags` binary plist via `xattr` + `plist`).
  - `FSEvents`-backed directory watcher (`notify 9`) emitting incremental directory refresh signals.
  - Byte-budgeted `ByteLruCache` with hard capacity limits and `evict_to_bytes()` for memory pressure.
- **1.3 `vitro-macos` Native Shell & System Services**
  - `glass.rs`: Native `NSGlassEffectView` + `NSGlassEffectContainerView` attachment (macOS 26/27+ with `effectIsInteractive`), automatic `NSVisualEffectView` fallback on older macOS, and live `Reduce Transparency` check.
  - `volumes.rs`: Mounted volume enumeration (`Macintosh HD`, `iCloud Drive`, `External Drives`, `Team Drive` / cloud providers) with live capacity/free-bytes via `statvfs` + `NSWorkspace` / `DiskArbitration`.
  - `memory.rs`: GCD `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` monitor wired to a callback channel.
- **1.4 `vitro-ui` GPUI Shell**
  - Borderless macOS window with native traffic lights, sidebar collapse button, Back/Forward buttons, multi-tab strip + `+` new tab, view-mode switcher (`Grid`, `List`, `Column`, `Gallery`, `Split`), `Ask Vitro...` search pill, `Connect Drive` & `+ New Workspace` actions.
  - Translucent Left Sidebar (`Quick Access`, `Smart Hub`, `Projects`, live `Locations`, interactive `Color Tags`).
  - Bottom live status bar (`N items selected • size • X GB free • iCloud status`).
  - Light & Dark adaptive semantic theme tokens.
- **Verification Gate M1:** `cargo clippy -- -D warnings`, unit tests for `vitro-core` (tabs, xattr tags, byte-LRU eviction, FS scanning), app launches and renders native Liquid Glass shell cleanly.

---

## Milestone 2: Virtualized Split Panel Browser & Native Thumbnail Engine
**Goal:** Ultra-fast, memory-bounded file browsing across all 5 view modes with live macOS `QLThumbnailGenerator` previews.

- **2.1 Virtualized Browser Panes (`vitro-ui::browser`)**
  - Collapsible filter chip bar (`Images`, `PDFs`, `This Week`, `Tag: #Design`, plus dynamic active tag chips).
  - Viewport-virtualized **Grid / Split Panel**, **List**, **Column (Miller)**, and **Flow / Gallery** renderers — only instantiating cards/rows inside the visible viewport.
  - Folder deck stack cards (showing item count subtitles), video cards with duration badges, design/3D/PDF/code badges, and crisp active selection capsules.
- **2.2 Native Asynchronous Thumbnail Pipeline (`vitro-macos::thumbnails`)**
  - `QLThumbnailGenerator` bridge generating Retina-aware RGBA/BGRA thumbnails off-main-thread, backed by a **64 MB hard-capped** `ByteLruCache`.
  - Viewport cancellation epochs (cancels pending requests when scrolling fast or switching tabs) + immediate inactive-tab texture eviction.
- **2.3 Navigation & Keyboard Ergonomics**
  - Arrow navigation, `Enter` open directory/file, `Cmd+Up` parent directory, `Cmd+[` / `Cmd+]` history, `Cmd+T` / `Cmd+W` tabs, `Space` Quick Look zoom, `Cmd+F` search focus.
- **Verification Gate M2:** Unit tests for virtualization slice math, filter predicates, cache byte-cap eviction, and `QLThumbnailGenerator` smoke test on real macOS files.

---

## Milestone 3: Multi-Format Inline Preview Canvas & Rich Inspector
**Goal:** Rich inline document, media, and 3D inspection directly inside Vitro's right pane without spawning external apps, staying strictly under 150 MB RSS.

- **3.1 Pure-Rust PDF Previewer (`vitro-preview::pdf`)**
  - Page-on-demand rasterization via `hayro 0.10` (renders only the active visible page at current zoom factor), smooth zoom (`50%`–`300%`), page prev/next controls, and document metadata/text summary.
- **3.2 Word / Markdown / Source Code Previewer (`vitro-preview::docx`, `text`)**
  - Structured `.docx` OOXML parsing (headings, paragraphs, tables, embedded media count/preview).
  - CommonMark Markdown renderer (`pulldown-cmark`) and lazy-loaded syntax-highlighted source code viewer (`syntect`) using `memmap2` zero-copy reads for large files.
- **3.3 Embedded 3D Metal Viewport (`vitro-preview::mesh3d`)**
  - Loaders for `.obj` (`tobj`), `.gltf`/`.glb` (`gltf`), and `.stl` (`stl_io`).
  - Offscreen `wgpu` (Metal backend) renderer with interactive orbit, pan, zoom camera controls, `Matcap` / `Wireframe` shading toggle, and live triangle/vertex/bounding-box telemetry.
  - Watertight test fixtures generated via Forma (`.glb`, `.stl`, `.obj`) to verify all three parsers and GPU rendering deterministically.
- **3.4 Native Media Player & Streaming Waveform (`vitro-macos::media`, `vitro-preview::audio`)**
  - Video & audio playback controls (`play/pause`, `0:00 / -0:20` elapsed/remaining time, scrub bar, fullscreen toggle) backed by `AVFoundation`.
  - Streaming fixed-chunk `symphonia` peak extractor rendering a crisp downsampled amplitude waveform bar directly beneath the player (zero full-PCM RAM allocation).
- **3.5 Universal Fallback & Metadata Inspector (`vitro-macos::quicklook`, `vitro-ui::inspector`)**
  - `QLPreviewPanel` native Quick Look sheet for Keynote, Pages, RAW, PSD, USDZ, and `Space` preview.
  - Right-pane header (canvas controls, collaborator/share badge), file title, Favorite heart, native `NSSharingServicePicker`, context menu (`...`).
  - Interactive status tag pills (`Urgent`, `In Review`, `Approved`) persisted to macOS `xattr` Finder tags.
  - Expandable **Key Takeaway / Metadata Summary** card (page count, image dimensions, duration/codec, polygon count, word/line counts).
  - Contextual **Quick Actions** chips (`Extract Stills`, `Compress`, `Export PDF`, `Optimize Mesh`, `Copy Path`, `Reveal in Finder`).
  - **Activity / History Timeline** showing creation, modification, metadata, and file events.
- **Verification Gate M3:** Automated parser & renderer tests across real `.pdf`, `.docx`, `.md`, `.rs`, `.glb`, `.stl`, `.obj`, `.wav`, and `.png` test fixtures + clippy clean.

---

## Milestone 4: Hybrid Search (SQLite FTS5), Complete Finder Ops & Drag-and-Drop
**Goal:** Production Finder workflows — natural-language/faceted search, file operations, native macOS sharing & drag-and-drop, and context menus.

- **4.1 Hybrid Search & Natural-Language Query Engine (`vitro-core::search`)**
  - Embedded SQLite (`rusqlite` + `FTS5`) local metadata & text-snippet index with incremental updates from `FSEvents`.
  - Query parser translating natural-language and faceted prompts (e.g., `"find presentations with blue graphics from last week"`, `tag:Design kind:pdf modified:week`, glob patterns) into ranked FTS5 + metadata SQL queries.
- **4.2 Complete Finder File Operations**
  - Copy (`Cmd+C`), Paste (`Cmd+V`), Duplicate (`Cmd+D`), Move, Inline Rename (`Enter`/`F2`), Move to Trash (`Cmd+Backspace` via `trash` crate), New Folder (`Cmd+Shift+N`), New Workspace, Connect Drive dialog.
  - Native macOS drag-and-drop (`NSDraggingSource` / `NSDraggingDestination` file URL promises & drop targets) and `NSPasteboard` file URL clipboard interoperability with Apple Finder.
  - Native right-click context menus (`Open`, `Quick Look`, `Copy`, `Copy Path`, `Duplicate`, `Rename`, `Compress`, `Tags`, `Move to Trash`).
- **4.3 Quick Action Implementations**
  - Real working implementations for `Copy Path`, `Compress` (creates `.zip`), `Extract Stills` (extracts frame PNG via AVFoundation), `Optimize Mesh` (writes decimated/cleaned summary or copy), and `Export PDF` / reveal actions.
- **Verification Gate M4:** Integration tests for FTS5 NL query parsing, copy/move/rename/zip/trash lifecycle in temp dirs, and clippy clean.

---

## Milestone 5: `Vitro.app` Bundle, Memory Profiling & Craft Audit
**Goal:** Ship a signed/runnable `Vitro.app` bundle, verify strict RSS memory budgets (< 50 MB idle, < 150 MB active preview) on live macOS hardware, and pass visual & reliability audits.

- **5.1 macOS `.app` Bundle (`scripts/bundle-macos.sh`)**
  - Generates `target/release/Vitro.app` with proper `Info.plist` (`CFBundleName=Vitro`, `CFBundleIdentifier=app.vitro.finder`, `LSMinimumSystemVersion`, `NSPrincipalClass`, Retina HiDPI support).
- **5.2 Hardware Memory Profiling**
  - Launch release `Vitro.app` and measure actual RSS & physical footprint with `ps -o rss,vsz,pid,comm` and `footprint` during idle state and active browsing/previewing.
  - Verify `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` eviction and tab-switch eviction tests.
- **5.3 Final Verification & Gravitas Audit**
  - Full `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings).
  - Full `cargo test --workspace` (100% pass).
  - Final `VERDICT: PASS` backed strictly by observed command outputs.
