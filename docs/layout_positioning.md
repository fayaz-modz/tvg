# TVG Layout and Positioning Guide

TVG features a two-pass layout system that resolves shapes and relative placements dynamically. You do not need to hardcode absolute pixel coordinates. Instead, you design layouts using flexbox containers, relative direction modifiers, and connection anchors.

---

## 1. Flexbox Containers (`#row` & `#col`)

Flex containers automatically position their children sequentially, adjusting offsets based on spacing and alignment rules.

### Column Container (`#col`)
Stacks items vertically from top to bottom.
* `gap`: Vertical separation in pixels between children.
* `align`: Horizontal child alignment:
  * `"start"` (left edge, default)
  * `"center"` (horizontally centered)
  * `"end"` / `"right"` (right edge)
* `mx` / `my`: Horizontal/vertical margins around the entire column.

```tsvg
#col(gap: 10, align: "center") {
  #rect(width: 80, height: 30)
  #rect(width: 120, height: 30)
}
```

### Row Container (`#row`)
Arranges items horizontally from left to right.
* `gap`: Horizontal separation in pixels between children.
* `align`: Vertical child alignment:
  * `"start"` (top edge, default)
  * `"center"` (vertically centered)
  * `"end"` / `"bottom"` (bottom edge)
* `mx` / `my`: Horizontal/vertical margins around the entire row.

```tsvg
#row(gap: 15, align: "center") {
  #rect(width: 50, height: 50)
  #rect(width: 50, height: 50)
}
```

---

## 2. Relative Container Placement (`rightOf` / `below`)

Sections and Groups can be positioned relative to other elements using direction modifiers. This is evaluated sequentially during layout compilation.

* `rightOf: "target_id"`: Places this container to the right of the target's east edge plus a default gap of **30px**.
* `below: "target_id"`: Places this container below the target's south edge plus a default gap of **20px**.

### Example
```tsvg
#section(width: 200, label: "Input") <inputSec> {
  #rect(width: 100, height: 50)
}

#section(rightOf: "inputSec", width: 200, label: "Process") <processSec> {
  #rect(width: 100, height: 50)
}
```

---

## 3. Element Anchors (`@ref.anchor`)

You can query specific coordinates of any labeled element (using `<tag>` notation) using the `@ref.anchor` syntax. This is particularly powerful for drawing connecting arrows and lines.

### Supported Anchors
The layout engine computes the bounding box of the target element and returns coordinates for these key anchors:

```
  northWest -------- north -------- northEast
      |                              |
    west ---------- center ---------- east
      |                              |
  southWest -------- south -------- southEast
```

* **Standard edges**: `north`, `south`, `east`, `west`.
* **Alias tags**: `top` (maps to `north`), `bottom` (maps to `south`), `left` (maps to `west`), `right` (maps to `east`).
* **Diagonals**: `northWest`, `northEast`, `southWest`, `southEast`.
* **Middle**: `center`.

---

## 4. Coordinate & Anchor Arithmetic

You can perform arithmetic calculations directly on positions to add offsets or shift routes.

### Perpendicular Edge Offsets
When adding a simple number to an edge anchor, the layout engine shifts the point **perpendicular** to the edge's direction. This is ideal for parallel connection lines:
* Adding/subtracting to `.east` or `.west` shifts the anchor **vertically** (Y-axis).
* Adding/subtracting to `.north` or `.south` shifts the anchor **horizontally** (X-axis).

```tsvg
// Shift connection 20px down from the center-east/west line
#arrow(@boxA.east + 20, @boxB.west + 20)

// Shift connection 15px left/right
#arrow(@boxA.south - 15, @boxB.north - 15)
```

### Coordinate Binops & Arrays
You can apply operators (`+`, `-`, `*`, `/`) using either a single scalar or a coordinate array `[dx, dy]`:
* **Scalar addition**: `@box.center + 50` adds `50` to both X and Y coordinates.
* **Coordinate array addition**: `@box.center + [100, 0]` adds `100` to X and `0` to Y.

```tsvg
#arrow(@refBox.east, @refBox.east + [100, 0])
#arrow(@refBox.south, @refBox.south + [0, 40])
```

---

## 5. Container Auto-Sizing

If you omit the `width` or `height` properties on container elements (such as `rect` or `section` with nested children), the layout engine will automatically fit the container's bounds to match the maximum extent of its children. 

A default padding of **16px** is added around the children bounds to ensure they do not clip the borders.
