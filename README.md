<p align="center">
  <img src="vitro.svg" width="96" height="96" alt="Vitro App Icon" />
</p>

<h1 align="center">Vitro</h1>

<p align="center">
  <strong>A fast, native macOS Finder replacement written in 100% GPU-accelerated Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/saadsulek/Vitro/releases/tag/v1.0"><img src="https://img.shields.io/badge/release-v1.0-111111?style=flat-square" alt="Release v1.0" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20(Apple%20Silicon)-111111?style=flat-square" alt="macOS 14+ Apple Silicon" />
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI%20%2B%20Metal-111111?style=flat-square" alt="Built with Rust, GPUI, and Metal" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat-square" alt="MIT License" /></a>
</p>

---

Vitro is a lightweight, native macOS file manager powered by **GPUI 0.3** on Metal and **AppKit (`objc2`)**—with zero Electron, zero WebViews, and zero JavaScript runtimes. It combines instant multi-tab browsing, native macOS Finder interoperability, hybrid Spotlight + SQLite FTS5 search, and a rich inline preview inspector for documents, media, code, and 3D models.

<p align="center">
  <img src="assets/screenshots/vitro-grid-3d.png" alt="Vitro Grid View with live wgpu Metal 3D inspector preview in Grey theme" width="100%" />
  <br />
  <em>Grid View with custom folder icons, Finder tags, and the embedded <code>wgpu</code> Metal 3D viewport in Quick View.</em>
</p>

## Screenshots

| List View & Inline Code Preview (Black OLED) | Column View (White Light Theme) |
| :---: | :---: |
| ![List View & Code Preview](assets/screenshots/vitro-list-code.png) | ![Column View Light Theme](assets/screenshots/vitro-column-light.png) |
| **Gallery View & Audio Waveform Preview** | **Themes, Density & Shortcut Settings** |
| ![Gallery View & Audio Waveform](assets/screenshots/vitro-gallery-audio.png) | ![Settings Modal](assets/screenshots/vitro-settings.png) |

## Features

- **Native Performance & Low Memory Footprint**
  - Built in pure Rust with Metal-backed GPUI rendering, viewport virtualization, byte-budgeted LRU thumbnail caching (`QLThumbnailGenerator`), and a macOS memory-pressure listener (`DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`).
  - Compact LTO-optimized `Vitro.app` bundle (~13 MB) and `7.8 MB` `.dmg` installer.
- **Four Browsing Views + Multi-Tab Workspace**
  - Switch seamlessly between **Grid**, **List**, **Column** (Miller), and **Gallery** views (`⌘1`–`⌘4`).
  - Per-tab Back/Forward history, live `FSEvents` directory watching, collapsible filter chips, pinned projects, custom folder icons (presets or image files), and a live status bar.
- **Inline Multi-Format Preview Inspector**
  - **PDF** — Page-on-demand pure-Rust rasterization (`hayro`) with zoom and page navigation.
  - **DOCX** — Structured Office Open XML extraction (headings, paragraphs, tables).
  - **Markdown & Code** — CommonMark rendering (`pulldown-cmark`) and lazy syntax highlighting (`syntect`) with zero-copy `memmap2` reads.
  - **3D Models** — Embedded offscreen Metal (`wgpu`) viewport for `.glb`, `.gltf`, `.obj`, and `.stl` files with orbit, pan, zoom, Matcap/Wireframe shading, and mesh stats.
  - **Audio & Video** — `AVFoundation` playback & frame extraction with streaming fixed-chunk `symphonia` waveform peaks.
  - **Images & Quick Look** — Fast image metadata previews plus native macOS `QLPreviewPanel` (`Space`) for Keynote, Pages, RAW, PSD, USDZ, and other formats.
- **Hybrid Search**
  - Combines native macOS **Spotlight** (`MDQuery`) with an embedded **SQLite FTS5** local index, supporting faceted and natural-language queries across `Everywhere` or `Current Folder`.
- **First-Class macOS Interoperability**
  - Reads and writes real Finder color tags (`com.apple.metadata:_kMDItemUserTags`), supports `NSPasteboard` file copy/paste with Apple Finder, Trash, ZIP compression, `NSSharingServicePicker`, live mounted volumes via DiskArbitration, and Quick Actions (Copy Path, Reveal in Finder, Extract Stills, Export PDF, Optimize Mesh).
- **Customizable Appearance & Keybindings**
  - Four built-in themes (**System**, **Grey**, **Black**, **White**), compact/comfortable list density, configurable startup location, and **42 customizable keyboard shortcuts** in Settings (`⌘,`).

## Download & Installation

### Prebuilt macOS Installer (Recommended)

1. Download **`Vitro-v1.0.dmg`** from the [**v1.0 Release Page**](https://github.com/saadsulek/Vitro/releases/tag/v1.0).
2. Open the `.dmg` and drag **`Vitro.app`** into **`Applications`**.
3. Launch **Vitro** from Applications or Spotlight.

> **First-launch note (ad-hoc signed build):** Because the release bundle is ad-hoc signed rather than notarized with a Developer ID, macOS Gatekeeper may prompt on first launch. Open Vitro via **Right-click → Open**, or clear the quarantine attribute once in Terminal:
> ```bash
> xattr -dr com.apple.quarantine /Applications/Vitro.app
> ```

### Requirements

- **macOS 14.0 (Sonoma) or later**
- **Apple Silicon (`arm64`)** for the prebuilt `v1.0` installer (Intel Macs can build from source)

## Building from Source

Requires the Rust toolchain (edition 2024) and Xcode Command Line Tools on macOS.

```bash
git clone https://github.com/saadsulek/Vitro.git
cd Vitro

# Run directly in release mode
cargo run --release --bin vitro

# Or build the signed macOS Vitro.app bundle at target/release/Vitro.app
./scripts/bundle-macos.sh
```

Run the workspace test suite and lint checks:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Default Keyboard Shortcuts

All 42 shortcuts can be customized in **Settings (`⌘,`)**.

| Category | Action | Shortcut |
|---|---|---|
| **Navigation** | Back / Forward / Enclosing Folder | `⌘[` / `⌘]` / `⌘↑` |
| | Home / Desktop / Documents / Downloads | `⌘⇧H` / `⌘⇧D` / `⌘⇧O` / `⌘⌥L` |
| | Refresh Folder | `⌘R` |
| **Tabs & Selection** | New Tab / Close Tab | `⌘T` / `⌘W` |
| | Next Tab / Previous Tab | `⌃Tab` / `⌃⇧Tab` |
| | Select All / Open Selected | `⌘A` / `Enter` |
| **Files & Folders** | Quick Look | `Space` |
| | New Folder / Rename | `⌘⇧N` / `F2` |
| | Copy / Copy Folder Path / Paste / Duplicate | `⌘C` / `⌘⇧C` / `⌘V` / `⌘D` |
| | Compress to ZIP / Reveal in Finder / Move to Trash | `⌘⌥C` / `⌘⇧R` / `⌘⌫` |
| **View & Window** | Grid / List / Column / Gallery | `⌘1` / `⌘2` / `⌘3` / `⌘4` |
| | Focus Search / Toggle Filter Bar | `⌘F` / `⌘⇧F` |
| | Toggle Sidebar / Toggle Quick View Inspector | `⌘⌥S` / `⌘I` |
| | Show Hidden Files / Pin Folder / Cycle Theme | `⌘⇧.` / `⌘⇧P` / `⌘⇧L` |
| | Open Settings | `⌘,` |

## Architecture

Vitro is organized as a 4-crate Cargo workspace with strict acyclic boundaries:

```text
crates/
├── vitro-core/     # Headless filesystem engine, FSEvents watcher, tabs, Finder xattr tags, SQLite FTS5 search, settings & shortcuts
├── vitro-macos/    # AppKit/Foundation bridge, Spotlight (MDQuery), Quick Look thumbnails & panel, AVFoundation, DiskArbitration, memory pressure
├── vitro-preview/  # Inline PDF (hayro), DOCX, Markdown/Code (pulldown-cmark + syntect), 3D Metal renderer (wgpu), Symphonia audio waveforms
└── vitro-ui/       # GPUI 0.3 application shell, themes, virtualized views, inspector, settings & icon picker modals
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for the full technical design, composition pipeline, and memory budget specification.

## License

Vitro is open-source software licensed under the [MIT License](LICENSE).
