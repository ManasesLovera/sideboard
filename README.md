# Sideboard

Sideboard is a native, local-first infinite canvas for diagrams, sketches, and
technical illustrations. It is built in Rust with `egui`/`eframe` and has no
browser, webview, server, account, or network dependency.

The project is being built in iterations. The current milestone is the
functional foundation: multiple persisted whiteboards and scopes, an infinite
pan/zoom canvas, core drawing tools, selection and transforms, undo/redo, and
JSON/PNG/SVG export.

## Requirements

- Stable Rust (edition 2024, Rust 1.85 or newer)
- Linux desktop libraries: X11 or Wayland, `libxkbcommon`, and GTK 3 for native
  file dialogs

## Build and run

```bash
cargo run --release
```

Development checks:

```bash
cargo fmt --all --check
cargo check
cargo test
```

## Local data

Sideboard stores its workspace and whiteboards under the XDG data directory,
by default `~/.local/share/sideboard/`. Set `SIDEBOARD_DATA_DIR` to use another
location:

```bash
SIDEBOARD_DATA_DIR=/tmp/sideboard-data cargo run
```

Writes are atomic (temporary file plus rename) and the open document autosaves
after edits settle.

## Documentation

- [`docs/architecture.md`](docs/architecture.md) — crate boundaries and runtime
  architecture
- [`docs/document-format.md`](docs/document-format.md) — versioned JSON schema

## Status

Known limitations are documented honestly in the architecture notes. Mermaid
elements preserve their source and are modeled in the document, but native
rendering is planned for a later iteration; no browser fallback is used.
