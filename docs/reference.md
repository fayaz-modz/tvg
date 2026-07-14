# TVG Component API Reference

This document provides a detailed reference for all built-in components supported by the TVG compiler.

---

## 1. Canvas (`#canvas`)

The top-level document root. It defines the SVG viewport size and the background color of the diagram. Only one `#canvas` should be declared per file, typically at the top.

### Signature
```typescript
canvas(
  width: number = 800,
  height: number = 600,
  background: color = "white"
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `width` | `number` | `800` | Width of the canvas viewport in pixels. |
| `height` | `number` | `600` | Height of the canvas viewport in pixels. |
| `background` | `color` | `"white"` | Background color. Can be a CSS name, Hex (`#fff`), or RGB. |

### Example
```tsvg
#canvas(width: 1200, height: 800, background: "#1E1E1E")
```

---

## 2. Rectangle (`#rect`)

Draws a rectangle with optional rounded corners. It serves as the basic building block for boxes, cards, containers, and buttons.

### Signature
```typescript
rect(
  x: number = 0,
  y: number = 0,
  width: number = 100,
  height: number = 100,
  fill: color = "none",
  stroke: color = "black",
  strokeWidth: number = 1,
  rx: number = 0,
  dashed: string = null,
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `x` | `number` | `0` | Left-edge horizontal offset. |
| `y` | `number` | `0` | Top-edge vertical offset. |
| `width` | `number` | `100` | Rectangle width. (Auto-fits if omitted and children exist). |
| `height` | `number` | `100` | Rectangle height. (Auto-fits if omitted and children exist). |
| `fill` | `color` | `"none"` | Interior fill color (`"none"` for transparent). |
| `stroke` | `color` | `"black"` | Border stroke color. |
| `strokeWidth`| `number` | `1` | Border width in pixels. |
| `rx` | `number` | `0` | Corner radius in pixels. Set to `width / 2` for a pill. |
| `dashed` | `string` | `null` | Dash pattern as `"length,gap"` (e.g. `"5,3"`). |
| `id` | `string` | `null` | Reference ID for arrow/layout targeting. |

### Example
```tsvg
#rect(width: 120, height: 60, rx: 6, fill: "#E3F2FD", stroke: "#1976D2") <box1>
```

---

## 3. Text (`#text`)

Renders text labels with full typography support. Content can be supplied inline inside `[...]` or through properties.

### Signature
```typescript
text(
  x: number = 0,
  y: number = 0,
  content: string = "",
  fontFamily: string = "sans-serif",
  fontSize: number = 16,
  fill: color = "black",
  fontWeight: string = null,
  fontStyle: string = null,
  textAnchor: string = null,
  dominantBaseline: string = null,
  letterSpacing: number = null,
  rotate: number = null,
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `x` | `number` | `0` | Horizontal coordinate. |
| `y` | `number` | `0` | Vertical coordinate (baseline). |
| `content` | `string` | `""` | Inline content. Can also be supplied via `[...]`. |
| `fontFamily` | `string` | `"sans-serif"`| Font stack name. |
| `fontSize` | `number` | `16` | Font size in pixels. |
| `fill` | `color` | `"black"` | Text color. |
| `fontWeight` | `string` | `null` | Font weight: `"normal"`, `"bold"`, or numeric string. |
| `fontStyle` | `string` | `null` | Font style: `"normal"` or `"italic"`. |
| `textAnchor` | `string` | `null` | Horizontal anchor: `"start"`, `"middle"`, or `"end"`. |
| `dominantBaseline`|`string`| `null` | Vertical alignment: `"auto"`, `"middle"`, `"hanging"`, etc. |
| `letterSpacing`| `number` | `null` | Letter spacing adjustments in pixels. |
| `rotate` | `number` | `null` | Rotation angle clockwise in degrees. |
| `id` | `string` | `null` | Reference ID. |

### Example
```tsvg
#text(fontSize: 18, fontWeight: "bold", textAnchor: "middle")[Title Text]
```

---

## 4. Path (`#path`)

Draws arbitrary shapes, curves, and custom icons using the standard SVG path command notation (`M`, `L`, `C`, `Q`, etc.).

### Signature
```typescript
path(
  d: string = "",
  fill: color = "none",
  stroke: color = "black",
  strokeWidth: number = 1,
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `d` | `string` | `""` | SVG path commands string. |
| `fill` | `color` | `"none"` | Fill color. |
| `stroke` | `color` | `"black"` | Stroke line color. |
| `strokeWidth`| `number` | `1` | Stroke width in pixels. |
| `id` | `string` | `null` | Reference ID. |

### Example
```tsvg
#path(d: "M 10 10 L 90 10 L 50 90 Z", fill: "#ffcc00", stroke: "#000")
```

---

## 5. Group (`#group`)

Organizes multiple children and allows applying transforms (like translations and rotations) to the collective sub-tree.

### Signature
```typescript
group(
  transform: string = "",
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `transform` | `string` | `""` | SVG transform expression (e.g. `"translate(10,20) rotate(45)"`). |
| `id` | `string` | `null` | Reference ID. |

### Example
```tsvg
#group(transform: "translate(100, 200)") {
  #rect(width: 50, height: 50)
  #text(y: 70)[Grouped Element]
}
```

---

## 6. Bounding Box (`#boundingBox`)

An invisible container used to group elements so that their collective bounding box is computed during layout. Useful inside `#section` structures containing raw SVG paths.

### Signature
```typescript
boundingBox(id: string = null)
```

---

## 7. Section (`#section`)

Renders a labeled visual container box with an optional header text, border, and background fill. Highly useful for demarcating regions of a diagram.

### Signature
```typescript
section(
  label: string = null,
  x: number = 0,
  y: number = 0,
  width: number = 200,
  fill: color = "none",
  stroke: color = null,
  strokeWidth: number = 1.4,
  radius: number = 0,
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `label` | `string` | `null` | Header label text. |
| `x` | `number` | `0` | Left-edge horizontal coordinate. |
| `y` | `number` | `0` | Top-edge vertical coordinate. |
| `width` | `number` | `200` | Section block width. |
| `fill` | `color` | `"none"` | Background fill color. |
| `stroke` | `color` | `null` | Border stroke color. |
| `strokeWidth`| `number` | `1.4` | Border stroke width. |
| `radius` | `number` | `0` | Corner radius in pixels. |
| `id` | `string` | `null` | Reference ID. |

### Example
```tsvg
#section(x: 40, y: 80, width: 300, label: "Database Layer", stroke: "#1C4E80", radius: 6) {
  #rect(width: 80, height: 40)
}
```

---

## 8. Row (`#row`)

A horizontal flexbox container that aligns child elements side-by-side.

### Signature
```typescript
row(
  x: number = 0,
  y: number = 0,
  align: string = "start",
  gap: number = 0,
  mx: number = 0,
  my: number = 0,
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `x` | `number` | `0` | Horizontal offset. |
| `y` | `number` | `0` | Vertical offset. |
| `align` | `string` | `"start"` | Vertical alignment of items: `"start"`, `"center"`, `"end"`/`"bottom"`. |
| `gap` | `number` | `0` | Horizontal separation space between children in pixels. |
| `mx` | `number` | `0` | Horizontal margin buffer in pixels. |
| `my` | `number` | `0` | Vertical margin buffer in pixels. |
| `id` | `string` | `null` | Reference ID. |

### Example
```tsvg
#row(gap: 16, align: "center") {
  #rect(width: 40, height: 40)
  #rect(width: 40, height: 20)
}
```

---

## 9. Column (`#col`)

A vertical flexbox container that stacks children top-to-bottom.

### Signature
```typescript
col(
  x: number = 0,
  y: number = 0,
  align: string = "start",
  gap: number = 0,
  mx: number = 0,
  my: number = 0,
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `x` | `number` | `0` | Horizontal offset. |
| `y` | `number` | `0` | Vertical offset. |
| `align` | `string` | `"start"` | Horizontal alignment of items: `"start"`, `"center"`, `"end"`/`"right"`. |
| `gap` | `number` | `0` | Vertical separation space between children in pixels. |
| `mx` | `number` | `0` | Horizontal margin buffer in pixels. |
| `my` | `number` | `0` | Vertical margin buffer in pixels. |
| `id` | `string` | `null` | Reference ID. |

### Example
```tsvg
#col(gap: 12, align: "center") {
  #text[Row 1]
  #text[Row 2]
}
```

---

## 10. Arrow (`#arrow` / `#flowArrow`)

Draws connecting arrows between points or `@ref` anchors. Support for orthogonal routing and label placement. `flowArrow` behaves identically to `arrow`.

### Signature
```typescript
arrow(
  from: point,
  to: point,
  stroke: color = "#161616",
  strokeWidth: number = 1.4,
  dashed: string = null,
  route: string = "direct",
  label: string = null,
  style: string = "normal",
  id: string = null
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `from` | `point` | *Required* | Start point as `[x, y]` or `@ref.anchor`. |
| `to` | `point` | *Required* | Target point as `[x, y]` or `@ref.anchor`. |
| `stroke` | `color` | `"#161616"`| Line color. |
| `strokeWidth`| `number` | `1.4` | Thickness in pixels. |
| `dashed` | `string` | `null` | Dash pattern (e.g. `"5,5"`). |
| `route` | `string` | `"direct"` | Routing style: `"direct"` (straight line) or `"ortho"` (3-segment orthogonal path). |
| `label` | `string` | `null` | Centered text label placed near the line. |
| `style` | `string` | `"normal"` | Arrowhead type: `"normal"` (filled triangle) or `"open"` (V-shape). *Note: can also be set via `openArrow: true`*. |
| `id` | `string` | `null` | Reference ID. |

### Example
```tsvg
#arrow(@boxA.east, @boxB.west, route: "ortho", label: "trigger")
```

---

## 11. Connector Line (`#line`)

Draws a simple line segment without arrowhead annotations.

### Signature
```typescript
line(
  from: point,
  to: point,
  stroke: color = "#161616",
  strokeWidth: number = 1.4,
  dashed: string = null,
  label: string = null,
  id: string = null
)
```

---

## 12. Typst Math & Markup (`#typst`)

Integrates Typst CLI compilation directly, enabling professional math equation rendering (such as math formulas) or full document snippets.

### Signature
```typescript
typst(
  __typst: string
)
```

### Properties
| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `__typst` | `string` | *Required* | Typst markup or mathematical equations code. |

### Example
```tsvg
#typst[ $ x^2 + y^2 = z^2 $ ]
```
