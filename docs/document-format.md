# Sideboard document format

## Scope

This document describes the versioned JSON used for whiteboard files and JSON
export/import. The workspace index (`workspace.json`) is a separate
`sideboard-workspace` envelope managed by `sideboard-storage`; it is not part of
the portable whiteboard format.

The current version is **1**. The format is intentionally explicit and typed so
that unknown future fields can be ignored while unsupported future versions are
rejected instead of being silently damaged.

## Envelope

The file is a JSON object with a format marker, version, and the flattened
document fields:

```json
{
  "format": "sideboard",
  "version": 1,
  "id": "5b0e7b1e-3a77-4d2c-9f54-2a6f8c9e6f11",
  "name": "Architecture",
  "elements": [],
  "camera": { "position": { "x": 0.0, "y": 0.0 }, "zoom": 1.0 },
  "metadata": {
    "created_at": 1760000000,
    "updated_at": 1760000000,
    "description": "",
    "tags": []
  }
}
```

## Top-level fields

| Field | Type | Meaning |
| --- | --- | --- |
| `format` | string | Must be `sideboard` |
| `version` | integer | Schema version; this build supports `1` |
| `id` | UUID string | Stable document identity |
| `name` | string | Whiteboard title |
| `elements` | array | Ordered elements; array order is z-order, bottom to top |
| `camera` | object | Saved camera for reopening |
| `metadata` | object | Timestamps and optional document metadata |

## Camera

| Field | Type | Meaning |
| --- | --- | --- |
| `position.x`, `position.y` | number | World coordinate shown at the viewport center |
| `zoom` | number | Scale factor, clamped to `0.05..=8.0` by the app |

Viewport size is not serialized; it is a property of the current window.

## Elements

Every element has the same envelope:

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | UUID string | Unique within the document |
| `x`, `y` | number | World position of the unrotated top-left corner |
| `w`, `h` | number | Unrotated size in world units; must be positive |
| `rotation` | number | Radians, clockwise in screen space, around the element center |
| `style` | object | Shared visual style, documented below |
| `locked` | boolean | When true, move/resize/rotate/delete are prevented |
| `group` | UUID string or null | Shared group identity, or `null` |
| `kind` | object | Typed payload; always contains a `type` field |

Linear and freehand points are stored in element-local space relative to
`(x, y)`. A point `(0, 0)` is the element's local top-left. The element's
rotation is applied to the whole local geometry around its center.

## Element kinds

| `kind.type` | Additional fields | Notes |
| --- | --- | --- |
| `rectangle` | none | Use `style.corner_radius` for rounded rectangles |
| `ellipse` | none | |
| `diamond` | none | |
| `line` | `points: Vec<Point>` | At least two points in normal use |
| `arrow` | `points: Vec<Point>` | Arrowheads come from the style |
| `freehand` | `points: Vec<Point>` | Raw pointer samples in local space |
| `text` | `text: string` | Newlines are preserved; canvas wraps by element width |
| `image` | `mime`, `data`, `name` | `data` is base64 without a data-URI prefix |
| `frame` | `name: string` | Organizational bounds; not a clipping region yet |
| `mermaid` | `source: string` | Source is preserved and editable; native rendering is planned |

A point is `{ "x": number, "y": number }`.

## Style

| Field | Type | Meaning |
| --- | --- | --- |
| `stroke` | hex color string | Stroke/text color; `#rrggbb` or `#rrggbbaa` |
| `background` | hex color string | Fill color including alpha |
| `stroke_width` | number | World stroke width |
| `opacity` | number | Element opacity in `0.0..=1.0` |
| `fill` | `none`, `solid`, `hachure`, or `cross-hatch` | Fill treatment for shapes |
| `corner_radius` | number | Rounded-rectangle radius in world units |
| `font_size` | number | Canvas text size in world units |
| `font_family` | `sans`, `mono`, or `hand` | `hand` uses the proportional fallback on canvas |
| `font_weight` | `normal` or `bold` | Preserved in SVG output |
| `text_align` | `left`, `center`, or `right` | Alignment within the text box |
| `line_style` | `solid`, `dashed`, or `dotted` | Stroke dash treatment |
| `arrow_start` | `none`, `triangle`, `barb`, or `dot` | Start arrowhead |
| `arrow_end` | `none`, `triangle`, `barb`, or `dot` | End arrowhead |

Colors serialize as hex strings. An opaque color omits the alpha pair; for
example `"#1e1e1e"`. A translucent color includes it; for example
`"#a5d8ff40"`.

## Ordering, grouping, and locking

- **Ordering** is the position in the `elements` array. Moving to front means
  moving toward the end of the array.
- **Grouping** assigns the same random UUID to `group` on multiple elements.
  Selecting one group member selects the whole group for transforms.
- **Locking** is per element and is serialized so it survives reopening.

## Images

Images are embedded in the JSON to keep documents portable:

```json
{
  "type": "image",
  "mime": "image/png",
  "data": "iVBORw0KGgoAAAANSUhEUgAA...",
  "name": "diagram.png"
}
```

Supported import formats are PNG, JPEG, GIF, WebP, and BMP. File size is bounded
by available memory; there is no external asset sidecar.

## Mermaid

A Mermaid element stores its entire source:

```json
{ "type": "mermaid", "source": "flowchart LR\n  A --> B" }
```

The source round-trips through save, reopen, and JSON import/export. The current
renderer displays a labeled placeholder. No browser fallback is used.

## Versioning and compatibility

- Readers check `format` and `version` before deserialization.
- Version `1` is the current supported schema.
- A version newer than the build is rejected with an explicit error and is never
  overwritten by the workspace loader.
- Unknown extra fields are ignored by serde so additive changes remain possible.
- Duplicate element ids and non-finite geometry are rejected.
- Non-positive sizes, non-finite rotations, out-of-range opacity/stroke values,
  and camera zoom are repaired within safe bounds during import.
- Export validates the document before writing.

## Workspace index

For reference, the workspace index uses:

```json
{
  "format": "sideboard-workspace",
  "version": 1,
  "name": "My Workspace",
  "scopes": [],
  "selected_scope": null,
  "last_board": null,
  "settings": {},
  "recent": []
}
```

Each scope contains `id`, `name`, `collapsed`, and `boards`. Board metadata
contains `id`, `name`, `created_at`, `updated_at`, and `element_count`. The board
payload itself lives in `boards/<uuid>.json` using the document format above.

## Complete example

```json
{
  "format": "sideboard",
  "version": 1,
  "id": "4c2b1a62-3c37-4f0d-9e13-9f5b0c4d8a21",
  "name": "Example",
  "elements": [
    {
      "id": "0e5a7c38-4ce5-41e7-8b1e-69e7f4f1b8e2",
      "x": 0.0,
      "y": 0.0,
      "w": 220.0,
      "h": 110.0,
      "rotation": 0.0,
      "style": {
        "stroke": "#1e1e1e",
        "background": "#a5d8ff",
        "stroke_width": 2.0,
        "opacity": 1.0,
        "fill": "solid",
        "corner_radius": 12.0,
        "font_size": 20.0,
        "font_family": "sans",
        "font_weight": "normal",
        "text_align": "left",
        "line_style": "solid",
        "arrow_start": "none",
        "arrow_end": "triangle"
      },
      "locked": false,
      "group": null,
      "kind": { "type": "rectangle" }
    },
    {
      "id": "1d8f5a74-4f2b-4b5b-9c55-6bf9c8c3a112",
      "x": 260.0,
      "y": 60.0,
      "w": 180.0,
      "h": 80.0,
      "rotation": 0.0,
      "style": {
        "stroke": "#1e1e1e",
        "background": "#a5d8ff",
        "stroke_width": 2.0,
        "opacity": 1.0,
        "fill": "none",
        "corner_radius": 12.0,
        "font_size": 20.0,
        "font_family": "sans",
        "font_weight": "normal",
        "text_align": "left",
        "line_style": "solid",
        "arrow_start": "none",
        "arrow_end": "triangle"
      },
      "locked": false,
      "group": null,
      "kind": {
        "type": "arrow",
        "points": [
          { "x": 0.0, "y": 0.0 },
          { "x": 180.0, "y": 80.0 }
        ]
      }
    }
  ],
  "camera": {
    "position": { "x": 220.0, "y": 120.0 },
    "zoom": 1.0
  },
  "metadata": {
    "created_at": 1760000000,
    "updated_at": 1760000000,
    "description": "A minimal exported document",
    "tags": ["example"]
  }
}
```
