# Vitro — Architecture Specification

**Brand Identity:** `Vitro` (`Vitro.app`, bundle identifier `app.vitro.finder`)
**Target Platform:** macOS (Apple Silicon `aarch64-apple-darwin` primary, Intel compatible; macOS 26/27+ native Liquid Glass with macOS 13–15 `NSVisualEffectView` fallback)
**Runtime Philosophy:** 100% native GPU-accelerated Rust (**GPUI 0.3** on Metal + **AppKit / objc2 0.6**). Zero WebViews, zero Electron, zero CEF, zero JavaScript runtimes.

---

## 1. Crate Topology & Dependency Boundaries

Vitro is structured as a modular Cargo workspace with strict acyclic dependencies so core filesystem, indexing, and decoding logic can be tested headlessly without launching AppKit or Metal:

```text
vitro/ (Cargo workspace root)
├── Cargo.toml                  # Shared workspace dependencies & release LTO profile
├── ARCHITECTURE.md             # This document
├── README.md                   # Project overview, installation & usage guide
├── scripts/
│   └── bundle-macos.sh         # Builds release Vitro.app with Info.plist & entitlements
└── crates/
    ├── vitro-core/             # Headless domain engine (zero AppKit / zero GPUI)
    │   └── src/
    │       ├── model.rs        # FileEntry, FileKind, FinderTag, WorkspaceState, ViewMode, FilterChip
    │       ├── fs_engine.rs    # Directory scanning, metadata, streaming copy/move/rename, trash
    │       ├── watcher.rs      # FSEvents-backed incremental watcher (notify 9)
    │       ├── tags.rs         # macOS Finder extended attribute tags (com.apple.metadata:_kMDItemUserTags)
    │       ├── tabs.rs         # Multi-tab folder strip & Back/Forward history stack
    │       ├── cache.rs        # Byte-budgeted LRU cache with memory-pressure eviction hooks
    │       ├── search.rs       # Embedded SQLite + FTS5 index & natural-language query parser
    │       ├── projects.rs     # Pinned Projects, Smart Hub collections, Quick Access roots
    │       └── activity.rs     # Per-file activity / history timeline derivation
    │
    ├── vitro-macos/            # Native macOS AppKit / Foundation / QuickLook / DiskArbitration bridge
    │   └── src/
    │       ├── glass.rs        # NSGlassEffectView / NSGlassEffectContainerView (macOS 26/27+) + NSVisualEffectView fallback + Reduce Transparency
    │       ├── volumes.rs      # DiskArbitration + NSWorkspace mounted volume discovery & free space
    │       ├── thumbnails.rs   # Async QLThumbnailGenerator (BGRA bitmap output) with cancellation
    │       ├── quicklook.rs    # Universal QLPreviewPanel fallback & Quick Look integration
    │       ├── sharing.rs      # NSSharingServicePicker & native pasteboard / drag-and-drop hooks
    │       ├── media.rs        # AVFoundation playback state, scrub/seek, and frame extraction
    │       └── memory.rs       # GCD DISPATCH_SOURCE_TYPE_MEMORYPRESSURE listener -> eviction callback
    │
    ├── vitro-preview/          # Multi-format inline previewers (pure-Rust + wgpu Metal)
    │   └── src/
    │       ├── lib.rs          # PreviewEngine dispatcher, bounded preview cache, cancellation token
    │       ├── pdf.rs          # Pure-Rust page-on-demand PDF rasterizer (hayro 0.10)
    │       ├── docx.rs         # OOXML .docx structured text/headings/tables/embedded media extractor
    │       ├── text.rs         # Lazy syntect syntax highlighter + pulldown-cmark CommonMark parser + memmap2
    │       ├── mesh3d.rs       # gltf / tobj / stl_io loaders + wgpu (Metal) offscreen orbit/pan/zoom/wireframe/matcap renderer
    │       ├── audio.rs        # Streaming chunked Symphonia peak waveform extractor (fixed-chunk, never full PCM)
    │       └── image_meta.rs   # Image decode/downsample & EXIF/dimension metadata summary
    │
    └── vitro-ui/               # GPUI 0.3 application shell, design tokens, views, & Vitro binary
        └── src/
            ├── main.rs         # Entrypoint, menu bar ("Vitro"), window bootstrap, Liquid Glass attach
            ├── theme.rs        # Light/Dark semantic tokens, SF Pro type scale, Liquid Glass surface palette
            ├── state.rs        # Root VitroApp GPUI entity, keyboard actions, async task coordination
            ├── header.rs       # Borderless titlebar, traffic-light safe inset, back/fwd, tabs, view switchers, Ask Vitro search pill
            ├── sidebar.rs      # Translucent Quick Access, Smart Hub, Projects, live Locations, interactive Color Tags
            ├── browser.rs      # Virtualized Split Panel / Grid / List / Column / Gallery views + collapsible filter chips
            ├── inspector.rs    # Visual Canvas & Workspace (PDF/DOCX/3D/Video+Waveform/Image/Code/QL) + metadata, tags, takeaway, quick actions, timeline
            └── status_bar.rs   # Live bottom status strip (selection count, size, free disk space, iCloud status)
```

### Acyclic Dependency Graph

```text
vitro-ui ──┬──► vitro-core
           ├──► vitro-macos ──► vitro-core
           └──► vitro-preview ─► vitro-core
```

---

## 2. State & Ownership Model

Vitro enforces a single-writer unidirectional state architecture inside GPUI so UI frames stay lock-free and never stall on disk I/O:

1. **Main UI Thread (GPUI `Entity<VitroApp>`):**
   - Owns tab list (`Vec<TabState>`), active tab index, selection set, view mode (`Grid | List | Column | Gallery | Split`), active filter chips, search query bar state, inspector panel state, and handles to decoded `Arc<gpui::RenderImage>` textures for visible items only.
   - Never performs blocking filesystem reads, SQLite queries, PDF rasterization, 3D mesh parsing, or audio decoding on the main thread.
2. **Background Worker Pools (`vitro-core` / `vitro-preview` / `vitro-macos`):**
   - **Directory & Watcher Pool:** `notify` (`FSEvents`) delivers debounced incremental deltas (`Create`, `Modify`, `Remove`, `Rename`) over bounded channels; only the active tab's directory is watched live (inactive tabs release their watcher handles and revalidate on activation).
   - **Thumbnail Worker Pool:** Bounded semaphore (max 4 concurrent `QLThumbnailGenerator` requests) with generation-epoch cancellation so fast scrolling immediately cancels off-screen thumbnail work.
   - **Preview Worker:** Single-slot cancellable task per active inspector target. Switching selection or switching tabs increments a monotonically increasing `PreviewToken` and drops the prior preview's raster/mesh buffers immediately.
   - **Search Indexer:** Background SQLite writer connection (`WAL` mode + `FTS5`) with a read-only query connection for sub-10ms live filtering as the user types in the `Ask Vitro...` bar.

---

## 3. Metal + AppKit Liquid Glass Composition Pipeline

Vitro blends GPUI's Metal-rendered UI canvas directly with native macOS **Liquid Glass** materials without duplicating compositor passes or introducing WebViews:

```text
NSWindow (full-size content view, transparent titlebar, borderless chrome)
└── root NSView
    ├── [Layer 0 — Background] NSGlassEffectContainerView (macOS 26/27+)
    │   │   spacing = 8.0pt (batches descendant glass passes cleanly)
    │   ├── sidebar_glass: NSGlassEffectView (style = Regular, cornerRadius = 16pt)
    │   ├── toolbar_glass: NSGlassEffectView (style = Clear, effectIsInteractive = true on macOS 27+)
    │   └── inspector_glass: NSGlassEffectView (style = Regular, cornerRadius = 16pt)
    │   (Automatic Fallback on macOS < 26 OR Reduce Transparency enabled:
    │    NSVisualEffectView with NSVisualEffectMaterial::Sidebar / HudWindow,
    │    or opaque semantic surface when accessibilityDisplayShouldReduceTransparency == true)
    │
    └── [Layer 1 — Foreground] GPUI Metal CAMetalLayer (transparent clear color)
        ├── Crisp SF Pro typography, 1px specular borders, virtualized file cards
        ├── Active selection capsules & filter pills
        ├── Inline PDF / DOCX / Code / Waveform / Image surfaces
        └── Offscreen wgpu (Metal) 3D viewport blitted as zero-flicker RenderImage
```

### Key Composition Guarantees
- **Runtime Class Resolution:** `vitro-macos::glass` resolves `NSGlassEffectView` and `NSGlassEffectContainerView` via `objc2-app-kit` and Objective-C runtime class lookup (`AnyClass::get`), probing `respondsToSelector:` for macOS 27's `setEffectIsInteractive:`. Zero hard link failures on older macOS.
- **Accessibility & Appearance Parity:** Observes `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification` (`accessibilityDisplayShouldReduceTransparency`) and `NSApplication` effective appearance (`NSAppearanceNameAqua` vs `NSAppearanceNameDarkAqua`), propagating theme tokens dynamically to GPUI.
- **3D Viewport Without Z-Order Conflicts:** Embedding a separate `NSView` for `wgpu` on top of GPUI's `CAMetalLayer` causes clipping bugs with dropdowns/popovers/tooltips. Instead, `vitro-preview::mesh3d` uses a lazy-initialized `wgpu` Metal device rendering into an offscreen RGBA8/BGRA8 texture only when the camera moves, a mesh loads, or shading mode toggles (`Matcap` / `Wireframe` / `Flat`), presenting via GPUI's `RenderImage` so popovers, overlays, and Liquid Glass chrome layer effortlessly over it.

---

## 4. Memory Budget Breakdown (Hard Engineering Limits)

| Subsystem | Idle Budget (< 50 MB RSS) | Active + Preview Budget (< 150 MB RSS) | Enforcement Mechanism |
|---|---:|---:|---|
| Base binary, Rust std, AppKit, GPUI Metal context | ~26 MB | ~32 MB | Release LTO (`lto = "thin"`, `strip = true`), lazy-init `syntect` & `wgpu` |
| Directory state & virtualized viewport entries | ~2 MB | ~6 MB | Only visible rows/cards instantiated (`uniform_list` / virtualized grid slices) |
| Thumbnail LRU Cache (`vitro-core::cache`) | 0 MB (cold) | **≤ 64 MB hard byte cap** | Byte-weighted LRU (`w * h * 4`); evicts oldest decoded bitmaps strictly at 64 MB |
| SQLite FTS5 Search Index (`rusqlite`) | ~3 MB | ~8 MB | `PRAGMA cache_size = -4000` (4 MB cap), `PRAGMA mmap_size = 0`, WAL checkpointing |
| Active Inline Previewer (PDF / DOCX / 3D / Audio) | 0 MB (lazy) | **≤ 32 MB** | Single active preview slot; 1 PDF page rasterized on demand; `memmap2` for large files; fixed 16 KB chunk streaming for `symphonia` peaks; `wgpu` device dropped on idle/pressure |
| Inactive Tab Previews & Scratch Buffers | 0 MB | 0 MB | Evicted immediately on tab switch |
| macOS Memory Pressure Guard (`DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`) | Active | Active | On `WARN`: shrink thumbnail cache to 16 MB; on `CRITICAL`: clear all thumbnails, drop inactive preview textures & `wgpu` surface |
| **Total Target RSS** | **~31 MB (< 50 MB)** | **~142 MB max (< 150 MB)** | Verified via `footprint` & `ps -o rss=` on release `Vitro.app` |

---

## 5. Design System & Interaction Craft (Operate Mode)

Grounded in our bound design skills (`impeccable` Operate mode, `emil-design-eng`, `ui-taste`, `ios-design` Apple HIG):

- **Mode:** **Operate** — high scanability, earned macOS familiarity, quiet restraint. Brand lives in precision, glass refraction, and micro-interaction craft.
- **Typography:** Single family (`SF Pro` / system macOS sans, `SF Mono` strictly for code, file sizes, paths, timestamps, and 3D stats — tabular numerals everywhere for zero jitter). Tight 1.15–1.2 scale (`11px` micro badges/metadata, `12px` sidebar/chips, `13px` primary file labels/body, `15px` section/inspector titles, `18px` hero document title).
- **Motion Rules (`emil-design-eng`):**
  - **Zero animation** on 100+/day keyboard actions (`Space` Quick Look toggle, arrow selection, `Cmd+T` tab switch, `Cmd+F` search focus, `Cmd+Backspace` trash).
  - Subtle **120–180 ms** ease-out feedback only on pointer interactions (press scale `0.97`, filter chip toggle, sidebar collapse, popover reveal from trigger origin, never `scale(0)`).
  - Full respect for macOS `Reduce Motion` and `Reduce Transparency`.
- **Visual Specular Grammar:**
  - Light & Dark adaptive semantic palette (surface, elevated glass, subtle `1px` top-edge specular hairline, accent tint strictly reserved for active selection, focused controls, and semantic status tags).
  - Clean empty states, skeleton placeholders during async thumbnail/preview decode, and inline status banners instead of intrusive modal dialogs.
