# Sideboard architecture

## Overview

Sideboard is a native Rust desktop application. It uses `eframe` for the OS
window and event loop, `egui` for immediate-mode UI, and a small workspace of
Rust crates to keep the document model independent from the UI toolkit.

The application is deliberately local-first. There is no server, account
system, network client, browser, webview, or JavaScript runtime in the build.

```text
┌─────────────────────────────────────────────────────────────┐
│ sideboard (binary)                                          │
│  app.rs · UI panels · tools · interaction state · shortcuts │
└───────────────┬─────────────────────────────┬───────────────┘
                │                             │
       ┌────────▼────────┐          ┌─────────▼─────────┐
       │ sideboard-core  │          │ sideboard-renderer │
       │ document model  │◄─────────│ egui painting      │
       │ geometry camera │          │ textures · PNG     │
       │ history · JSON  │          └────────────────────┘
       └────────┬────────┘
                │
       ┌────────▼─────────┐
       │ sideboard-storage│
       │ workspace index  │
       │ board files      │
       │ autosave clock   │
       └──────────────────┘
```

## Crate responsibilities

| Crate | Responsibility | Depends on egui |
| --- | --- | --- |
| `sideboard-core` | Typed elements, documents, geometry, camera, selection, hit testing, history, JSON validation, SVG generation | No |
| `sideboard-renderer` | Canvas painting, grid, selection chrome, image texture cache, SVG-to-PNG rasterization | Yes |
| `sideboard-storage` | XDG data paths, workspace index, board repository, atomic writes, autosave debounce | No |
| `sideboard` (root binary) | Window lifecycle, UI composition, interaction state machine, file dialogs, shortcuts, settings | Yes |

The core crate has no UI dependency. This keeps document transformations,
history, serialization, and hit testing testable without an event loop.

## Document model

The primary representation is explicit Rust enums, not untyped JSON:

- `Document` owns an ordered `Vec<Element>`, a `Camera`, name, identity, and
  metadata.
- `Element` owns identity, position, size, rotation around its center, shared
  `Style`, lock state, optional group id, and a typed `ElementKind`.
- `ElementKind` is one of rectangle, ellipse, diamond, line, arrow, freehand,
  text, image, frame, or Mermaid source.
- Linear and freehand geometry is stored as local points in the element's
  unrotated coordinate space.
- The vector order is the z-order: later elements paint above and are hit-tested
  first.

The JSON representation is documented in
[`document-format.md`](document-format.md).

## Coordinate systems

Three spaces are kept distinct:

1. **World space** is the infinite canvas. Element positions and sizes are world
   units.
2. **Element-local space** is the element's unrotated rectangle from `(0, 0)` to
   `(width, height)`. Rotation is applied around the element center.
3. **Screen space** is egui points inside the canvas viewport.

`Camera` stores the world point shown at the viewport center and a zoom factor.
Viewport dimensions are supplied per operation, so the same persisted camera
works across window sizes:

```text
screen = viewport_center + (world - camera.position) * zoom
world  = camera.position + (screen - viewport_center) / zoom
```

Cursor-centered zoom converts the cursor to world space under the old zoom,
changes zoom, then re-solves the camera position so the same world point remains
under the cursor. Panning adjusts `camera.position` by a screen delta divided by
zoom.

## Interaction and history

Transient interaction is intentionally separate from the document:

- `Tool` describes the selected tool.
- `Interaction` holds the in-progress gesture, such as creating an element,
  moving a selection, resizing from a handle, rotating, marquee selecting, or
  erasing.
- `Selection` is a transient set with an active/primary element.

Creating an element happens on pointer release. During a drag, the document is
updated live so the canvas can paint the real geometry, but no history entry is
written. On release, the original element clones and final clones are recorded as
one `Command::Replace`. This prevents a drag from producing hundreds of undo
steps.

`History` records already-applied commands:

- `Add`
- `Remove` with original indices so undo restores z-order
- `Replace` with before/after elements
- `Order` with before/after id order

Property edits pass a `MergeKey` (element id plus field name). Repeated edits
inside a short window merge into one entry, so dragging a color or slider does not
flood history. Each whiteboard has its own bounded history.

## Rendering

`sideboard-renderer` reads the document immutably and paints with `egui::Painter`:

- Only elements intersecting the visible world rectangle are visited.
- Solid, hachure, and cross-hatch fills are drawn; hachure lines are clipped to
  convex shape polygons.
- Rotated rectangles, diamonds, and ellipses use transformed polygon/outline
  paths. Unrotated rectangles and ellipses use native egui shapes.
- Text is laid out with egui fonts and rotated around the element center using a
  rotated text shape anchored at the element's rotated top-left.
- Images are cached as GPU textures keyed by element id and drawn with a textured
  mesh, including rotation.
- Selection chrome is painted in screen space: rotated frame, eight resize
  handles, rotation handle, and subtle per-element outlines.
- Eraser previews and marquee rectangles are overlay-only.

SVG export is implemented in `sideboard-core` without egui. PNG export generates
that SVG and rasterizes it with `resvg`/`usvg`, loading system fonts through
`fontdb`. This keeps a single vector description for SVG and PNG output.

## Persistence

`Repository` owns a directory:

```text
<data-dir>/
├── workspace.json
└── boards/
    └── <uuid>.json
```

- `workspace.json` is a versioned workspace envelope (`sideboard-workspace`)
  containing scopes, board metadata, selected scope, last board, recent boards,
  and app settings.
- Each board is a versioned Sideboard document (`sideboard`).
- Writes go to a temporary file in the same directory and are renamed into place.
- If the workspace index is malformed, it is moved aside to a timestamped
  `workspace.corrupt-*.json` backup and a fresh workspace is created.
- A workspace index from a newer Sideboard version is never overwritten; startup
  fails with an explicit error instead.
- The autosave clock debounces edits and is paused while a pointer gesture or text
  edit is active. The current document is also flushed on exit.

The welcome whiteboard is a real persisted document created on first launch.

## Mermaid strategy

Mermaid support is isolated behind the document model:

- `ElementKind::Mermaid` stores the editable source.
- JSON import/export preserves the source exactly.
- The canvas and SVG export show a clearly labeled native placeholder, not an
  embedded browser.
- The Mermaid tool button is disabled with an explicit "planned" tooltip.

A future native renderer can parse Mermaid source into geometry and emit the
same typed elements. No browser or webview fallback is permitted by the product
constraints.

## Performance and future work

Current choices favor predictable behavior and a small codebase:

- Viewport culling avoids painting off-screen elements.
- Images are decoded once and cached as textures.
- History stores affected elements, not whole-document snapshots.
- Rendering and hit testing are linear in visible elements. A spatial index can
  be added inside `sideboard-core` without changing the UI if large documents
  require it.

Planned extension points:

- A native Mermaid parser/renderer adapter producing typed elements.
- Frame clipping and per-frame export.
- Bound text and connector routing.
- Nested scope/folder trees and multiple workspace roots.
- A spatial index for very large documents.
- More text formatting and bundled font families.
