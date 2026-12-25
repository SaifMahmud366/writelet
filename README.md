# Writelet

**Writelet** is a simple, clean, fast, and lightweight native Markdown editor built with **Rust** and **egui**. No Electron, no Tauri, no webview — just a single fast binary with native file dialogs, calm typography, live Markdown preview, a lazy-loaded folder tree, and built-in Bangla text shaping.

## Features

- **Native & lightweight** — Pure Rust desktop app (`eframe` / `egui`) with near-zero CPU usage when idle and LTO-optimized release builds.
- **Calm, distraction-free writing** — Editor and preview centered to a comfortable 760 px reading width, with soft word wrap, undo/redo, selection, copy/paste, and smooth scrolling.
- **Live Markdown preview** — Read-only preview (`egui_commonmark`) with headings, bold, italic, lists, task lists, tables, blockquotes, links, local relative images, and code blocks. Viewport-cached so even 1 MB Markdown files stay responsive.
- **Safe file handling** — Atomic save (writes a sibling temp file, calls `sync_all`, then renames) so crashes never corrupt your documents. Prompts **Save / Discard / Cancel** before discarding unsaved edits on New, Open, switching files, or closing the app. Friendly error modals never panic.
- **Lazy folder tree sidebar** — Resizable collapsible sidebar showing `.md`, `.markdown`, and `.txt` files. Folders first, then files (alphabetical). Hides hidden folders (`.*`), `target`, and `node_modules`. Loads folder contents only when expanded. Includes **Refresh**, **Collapse All**, and active-file highlighting.
- **Live font size settings** — Slider from `10` to `32` px (default `15` px), plus `Ctrl+=`, `Ctrl+-`, and `Ctrl+0`. egui's built-in keyboard zoom is disabled so only the editor font scales. Saved atomically as JSON in your OS config folder.
- **Bangla support out of the box** — Bundles **Noto Sans Bengali** (`assets/fonts/NotoSansBengali-Regular.ttf`, SIL OFL 1.1) and uses `egui` 0.38's `harfrust` text shaping engine for conjuncts and vowel signs in both the editor and preview.
- **System theme & SVG icons** — Automatically follows OS light/dark theme from a single centralized palette, with 17 embedded white-stroke Lucide-style SVG icons tinted to match the theme.

## Screenshot

> _Screenshot placeholder — capture a light/dark screenshot of Writelet and place it at `assets/screenshot.png`, then replace this line with `![Writelet screenshot](assets/screenshot.png)`._

## Requirements

- **Rust** (latest stable, edition 2024; `rustc >= 1.95` required by `egui 0.38`)
- **Linux system packages** (for building/running `eframe`, `winit`, `wgpu`, and `rfd`):

  **Debian / Ubuntu:**
  ```bash
  sudo apt-get install -y \
    pkg-config libssl-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libxkbcommon-dev libwayland-dev libgtk-3-dev
  ```

  **Fedora:**
  ```bash
  sudo dnf install -y \
    pkg-config openssl-devel libxcb-devel libxkbcommon-devel wayland-devel gtk3-devel
  ```

  **Arch Linux:**
  ```bash
  sudo pacman -S --needed pkgconf openssl libxcb libxkbcommon wayland gtk3
  ```

- **Windows / macOS:** Standard Rust toolchain (MSVC build tools on Windows; Xcode Command Line Tools on macOS).

## Build & Run

```bash
# Development build and run
cargo run

# Format check, clippy, and test suite
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Release Build

```bash
cargo build --release
```

The release profile enables:
- `lto = true`
- `codegen-units = 1`
- `strip = true`
- `panic = "abort"`

Output binary: `target/release/writelet` (or `target\release\writelet.exe` on Windows).

## Keyboard Shortcuts

| Action | Shortcut (Windows / Linux) | macOS |
|---|---|---|
| New document | `Ctrl+N` | `Cmd+N` |
| Open File | `Ctrl+O` | `Cmd+O` |
| Open as Folder | `Ctrl+Shift+O` | `Cmd+Shift+O` |
| Save | `Ctrl+S` | `Cmd+S` |
| Save As | `Ctrl+Shift+S` | `Cmd+Shift+S` |
| Toggle Editor / Preview | `Ctrl+E` | `Cmd+E` |
| Increase editor font size | `Ctrl+=` / `Ctrl++` | `Cmd+=` / `Cmd++` |
| Decrease editor font size | `Ctrl+-` | `Cmd+-` |
| Reset editor font size (`15 px`) | `Ctrl+0` | `Cmd+0` |
| Close Settings / Cancel dialog | `Esc` | `Esc` |

## Settings File Location

Writelet stores its JSON settings in the standard OS configuration directory:

| OS | Path |
|---|---|
| Linux | `~/.config/writelet/settings.json` (or `$XDG_CONFIG_HOME/writelet/settings.json`) |
| Windows | `%APPDATA%\writelet\config\settings.json` |
| macOS | `~/Library/Application Support/writelet/settings.json` |

If `settings.json` is missing, unreadable, or invalid JSON, Writelet cleanly falls back to defaults (`font_size: 15.0`). Out-of-range font sizes are clamped to `10`–`32` px.

## Project Structure

```text
writelet/
├── Cargo.toml
├── README.md
├── LICENSE
├── .gitignore
├── assets/
│   ├── icons/          # Embedded white-stroke Lucide-style SVG icons
│   └── fonts/          # Bundled NotoSansBengali-Regular.ttf + OFL.txt
├── src/
│   ├── main.rs         # Entry point only
│   ├── lib.rs          # Library exports & clippy lint rules
│   ├── app.rs          # App state, update loop, modals, close guard
│   ├── actions.rs      # Commands and global keyboard shortcuts
│   ├── config/         # JSON settings load/save with atomic write
│   ├── document/       # Open, atomic save, dirty state, cached counts
│   ├── workspace/      # Lazy folder tree model, filtering, sorting
│   ├── theme/          # Colors, spacing, radii, bundled font setup
│   └── ui/
│       ├── mod.rs
│       ├── top_bar.rs
│       ├── sidebar.rs
│       ├── editor.rs
│       ├── preview.rs
│       ├── settings.rs
│       ├── status_bar.rs
│       ├── dialogs.rs
│       └── icons.rs
└── tests/
    └── writelet_tests.rs
```

## Roadmap

- Split-pane live Editor + Preview mode
- In-document find & replace
- Recent files and restore last opened folder
- Optional monospace font toggle and line numbers
- Export to HTML / PDF
- Syntax highlighting theme selector

## Contributing

Contributions, bug reports, and UI polish suggestions are welcome!

1. Fork the repository and create a feature branch.
2. Keep UI code separate from file/data logic and avoid `unwrap()` / `expect()` outside tests.
3. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` before opening a pull request.

## License

This README targets the **MIT License**. Note: the repository currently ships the initial [LICENSE](LICENSE) file from repo creation (GPL-3.0); please confirm before switching the file to MIT.

Bundled font: **Noto Sans Bengali** is licensed under the **SIL Open Font License, Version 1.1** — see [assets/fonts/OFL.txt](assets/fonts/OFL.txt).