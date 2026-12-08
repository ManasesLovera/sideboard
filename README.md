# Sideboard

Sideboard is a native, local-first infinite canvas for diagrams, sketches, and
technical illustrations. It is built in Rust with `egui`/`eframe` and has no
browser, webview, server, account, or network dependency.

![Sideboard showing an open whiteboard, floating toolbars, and the properties panel](docs/assets/sideboard.png)

## Current milestone

Iteration 1 is complete and usable:

- Multiple locally persisted whiteboards organized into scopes.
- Sidebar with search, scope management, board lifecycle actions, a collapsible
  rail, settings, theme switching, and an overview dashboard.
- Infinite canvas with cursor-centered zoom, natural panning, grid rendering,
  grid snapping, and fit-to-content.
- Typed elements: rectangle (including rounded rectangles), ellipse, diamond,
  line, arrow, freehand, text, image, frame, and a source-preserving Mermaid
  placeholder.
- Selection, group-aware picking, marquee selection, move, eight resize handles,
  rotation, locking, grouping, and z-ordering.
- Contextual properties panel with geometry, style, text, arrowhead, frame, image,
  arrange, alignment, and lock controls.
- Inline text creation/editing with double-click editing on existing text.
- One logical undo/redo entry per drag, with coalesced property edits.
- Clipboard actions, select-all, duplicate, and delete.
- Autosave with debouncing and atomic file replacement.
- Versioned JSON import/export, standalone SVG export, and PNG export through
  native SVG rasterization.
- Native image insertion with embedded image data.

## Requirements

- Stable Rust (edition 2024, Rust 1.85 or newer)
- A Linux desktop session using X11 or Wayland
- `libxkbcommon`, X11/Wayland client libraries, and GTK 3 (for native file
  dialogs)

On Debian/Ubuntu the build dependencies are typically:

```bash
sudo apt install build-essential pkg-config libxkbcommon-dev libgtk-3-dev \
  libx11-dev libwayland-dev
```

## Build and run

```bash
cargo run --release
```

Development checks:

```bash
cargo fmt --all --check
cargo check
cargo test --workspace
```

## Local data

Sideboard stores its workspace and whiteboards under the XDG data directory,
by default `~/.local/share/sideboard/`:

```text
~/.local/share/sideboard/
├── workspace.json
└── boards/
    └── <whiteboard-uuid>.json
```

Set `SIDEBOARD_DATA_DIR` to use another location:

```bash
SIDEBOARD_DATA_DIR=/tmp/sideboard-data cargo run
```

Writes are atomic (temporary file plus rename). The open document autosaves
after edits settle, and the current document is flushed on exit.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `V` | Selection |
| `H` | Hand / pan |
| `R` | Rectangle |
| `D` | Diamond |
| `O` | Ellipse |
| `A` | Arrow |
| `L` | Line |
| `P` | Freehand |
| `T` | Text |
| `I` | Image |
| `E` | Eraser |
| `F` | Frame |
| `Ctrl/Cmd + Z` | Undo |
| `Ctrl/Cmd + Shift + Z` | Redo |
| `Ctrl/Cmd + C` | Copy |
| `Ctrl/Cmd + V` | Paste |
| `Ctrl/Cmd + D` | Duplicate |
| `Ctrl/Cmd + A` | Select all |
| `Delete` / `Backspace` | Delete selection |
| `Ctrl/Cmd + S` | Save now |
| `Ctrl/Cmd + Shift + S` | Export JSON |
| `Space + drag` | Temporary pan |
| Mouse wheel | Zoom at the cursor |
| `Escape` | Cancel interaction, close menus, or clear selection |

## Documentation

- [`docs/architecture.md`](docs/architecture.md) — crate boundaries, runtime
  architecture, and extension points
- [`docs/document-format.md`](docs/document-format.md) — versioned JSON schema and
  compatibility rules

## Known limitations

These are deliberate iteration boundaries, not silent fallbacks:

- **One local workspace per data directory.** Scopes are flat; nested
  folders/workspaces are planned.
- **Mermaid is source-preserving but not rendered natively yet.** Mermaid
  elements store and round-trip their source, display a clearly labeled
  placeholder, and are exported as that placeholder. The Mermaid tool is
  disabled in the toolbar rather than pretending to render. No browser or
  webview is used.
- **Library/stamps is planned and disabled.**
- **Frames are organizational bounds, not clip regions.** Frame export is not
  implemented yet.
- **Text on canvas uses the bundled egui fonts.** The `Hand` family falls back to
  the proportional font; bold weight is approximated on canvas and preserved
  exactly in SVG output. Custom font loading is planned.
- **Copy/paste uses an in-app clipboard**, not the system clipboard.
- **SVG text does not re-wrap automatically.** Explicit line breaks are
  preserved; canvas wrapping is not baked into the SVG.
- **Crash recovery is file-based.** Autosave and atomic writes protect the last
  successful state, but there is no separate recovery prompt.
- **Bound text, smart connectors, and distribution operations** are planned for
  later iterations.
- There is no collaboration, authentication, cloud sync, server, or multi-user
  editing, by design.
