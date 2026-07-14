#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropType {
    Number,
    String,
    Bool,
    Color,
    DashPattern,
    PosArray,
    Route,
    Align,
    Anchor,
    FontWeight,
    FontStyle,
    ArrowStyle,
    Id,
}

#[derive(Debug, Clone)]
pub struct PropDef {
    pub name: &'static str,
    pub prop_type: PropType,
    pub default_expr: Option<&'static str>,
    pub doc: &'static str,
}

impl PropDef {
    pub const fn new(name: &'static str, prop_type: PropType, doc: &'static str) -> Self {
        Self { name, prop_type, default_expr: None, doc }
    }
    pub const fn with_default(name: &'static str, prop_type: PropType, default_expr: &'static str, doc: &'static str) -> Self {
        Self { name, prop_type, default_expr: Some(default_expr), doc }
    }
}

pub struct ComponentSpec {
    pub name: &'static str,
    pub category: &'static str,
    pub doc: &'static str,
    pub props: &'static [PropDef],
    pub has_children: bool,
}

pub static SPECS: &[ComponentSpec] = &[
    ComponentSpec {
        name: "rect",
        category: "Shape",
        doc: "Draw a rectangle with optional rounded corners.

Basic building block for boxes, cards, buttons, and decorative shapes.

Supports fill, stroke, corner radius, and dashed borders.
Style can be inherited via `#set rect(...)`.",
        props: &[
            PropDef::with_default("x", PropType::Number, "0", "Left-edge X position."),
            PropDef::with_default("y", PropType::Number, "0", "Top-edge Y position."),
            PropDef::with_default("width", PropType::Number, "100", "Rectangle width in px."),
            PropDef::with_default("height", PropType::Number, "100", "Rectangle height in px."),
            PropDef::with_default("fill", PropType::Color, "\"none\"", "Fill color. CSS named color, hex (`#RGB` / `#RRGGBB`), or `\"none\"` for transparent."),
            PropDef::with_default("stroke", PropType::Color, "\"black\"", "Stroke/border color."),
            PropDef::with_default("strokeWidth", PropType::Number, "1", "Stroke width in px."),
            PropDef::with_default("rx", PropType::Number, "0", "Corner radius in px. Set to `width/2` for a pill shape."),
            PropDef::new("dashed", PropType::DashPattern, "Dash pattern as `\"length,gap\"` (e.g. `\"5,3\"`)."),
            PropDef::new("id", PropType::Id, "Element id for `ref_tag` targets (`<myId>`)."),
        ],
        has_children: false,
    },
    ComponentSpec {
        name: "text",
        category: "Shape",
        doc: "Render a text label with full typographic control.

Content can be provided via the `content` prop or as child text nodes
inside `[...]`:
```
#text(x: 10, y: 20)[Hello World]
#text(x: 10, y: 40, content: \"Inline\")
```

Supports font family, size, weight, style, alignment, letter spacing,
rotation, and color. Style inherits from `#set text(...)`.",
        props: &[
            PropDef::with_default("x", PropType::Number, "0", "X position (left edge or anchor point)."),
            PropDef::with_default("y", PropType::Number, "0", "Y position (baseline or anchor point)."),
            PropDef::with_default("content", PropType::String, "\"\"", "Text content. Can also be passed as `[...]` child."),
            PropDef::with_default("fontFamily", PropType::String, "\"sans-serif\"", "Font family name or stack."),
            PropDef::with_default("fontSize", PropType::Number, "16", "Font size in px."),
            PropDef::with_default("fill", PropType::Color, "\"black\"", "Text color."),
            PropDef::new("fontWeight", PropType::FontWeight, "Font weight: `\"normal\"`, `\"bold\"`, or a numeric string like `\"600\"`."),
            PropDef::new("fontStyle", PropType::FontStyle, "Font style: `\"normal\"` or `\"italic\"`."),
            PropDef::new("textAnchor", PropType::Align, "Horizontal anchor: `\"start\"` (default), `\"middle\"`, or `\"end\"`."),
            PropDef::new("dominantBaseline", PropType::String, "Vertical alignment: `\"auto\"`, `\"middle\"`, `\"hanging\"`, etc."),
            PropDef::new("letterSpacing", PropType::Number, "Letter spacing in px. Negative values tighten."),
            PropDef::new("rotate", PropType::Number, "Rotation in degrees clockwise."),
            PropDef::new("id", PropType::Id, "Element id for `ref_tag` targets."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "path",
        category: "Shape",
        doc: "Draw an SVG path from a path data string.

Follows the SVG path syntax (`M`, `L`, `C`, `Q`, `T`, `Z`, etc.).
Use for arbitrary shapes, curves, and icons.

```
#path(d: \"M 10 10 L 100 10 L 100 100 Z\", fill: \"#E3F2FD\")
#path(d: \"M 10 50 Q 60 0 110 50 T 210 50\", stroke: \"#7B1FA2\", fill: \"none\")
```",
        props: &[
            PropDef::with_default("d", PropType::String, "\"\"", "SVG path data string. Uses standard SVG path commands."),
            PropDef::with_default("fill", PropType::Color, "\"none\"", "Fill color."),
            PropDef::with_default("stroke", PropType::Color, "\"black\"", "Stroke color."),
            PropDef::with_default("strokeWidth", PropType::Number, "1", "Stroke width in px."),
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: false,
    },
    ComponentSpec {
        name: "canvas",
        category: "Canvas",
        doc: "Top-level document root. Defines the SVG viewport size and background.

Only one `#canvas` should exist per file. It wraps all other elements.

```
#canvas(width: 1200, height: 800, background: \"#FAFAFA\")
```",
        props: &[
            PropDef::with_default("width", PropType::Number, "800", "Canvas width in px."),
            PropDef::with_default("height", PropType::Number, "600", "Canvas height in px."),
            PropDef::with_default("background", PropType::Color, "\"white\"", "Background color."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "group",
        category: "Group",
        doc: "Invisible grouping container. Useful for:
- Applying a transform to multiple children
- Scoping `ref_tag` targets
- Organizing the element tree

Does not produce any visual output itself.",
        props: &[
            PropDef::new("transform", PropType::String, "SVG transform string (e.g. `\"translate(10,20) rotate(45)\"`)."),
            PropDef::new("id", PropType::Id, "Group id for refs."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "boundingBox",
        category: "Group",
        doc: "Invisible bounding-box container. Groups children so their collective
bounding box is used for parent auto-sizing (e.g. wrapping paths inside
a #section). Does not render anything itself.",
        props: &[
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "section",
        category: "Group",
        doc: "Labeled visual section with optional border and background.

Renders as a contained group with a header label. Used to organize
diagrams into visually distinct regions.

```
#section(x: 40, y: 110, width: 420, label: \"Shapes\", fill: \"none\", radius: 6) {
  #rect(...)
}
```",
        props: &[
            PropDef::new("label", PropType::String, "Section header label text."),
            PropDef::new("x", PropType::Number, "X position of the section box."),
            PropDef::new("y", PropType::Number, "Y position of the section box."),
            PropDef::new("width", PropType::Number, "Width of the section box."),
            PropDef::new("fill", PropType::Color, "Background fill color of the section box."),
            PropDef::new("stroke", PropType::Color, "Border stroke color."),
            PropDef::new("strokeWidth", PropType::Number, "Border stroke width."),
            PropDef::new("radius", PropType::Number, "Corner radius of the section box."),
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "row",
        category: "Layout",
        doc: "Horizontal flexbox layout. Children are placed left-to-right.

Supports alignment, gap spacing, and margins. Use inside `#col` or
directly in a section for horizontal arrangement.

```
#row(gap: 12, align: \"center\") {
  #rect(width: 60, height: 36)
  #rect(width: 60, height: 36)
}
```",
        props: &[
            PropDef::new("x", PropType::Number, "X offset for the row."),
            PropDef::new("y", PropType::Number, "Y offset for the row."),
            PropDef::new("align", PropType::Align, "Vertical alignment: `\"start\"`, `\"center\"`, `\"end\"`."),
            PropDef::new("gap", PropType::Number, "Horizontal gap between children in px."),
            PropDef::new("mx", PropType::Number, "Horizontal margin in px."),
            PropDef::new("my", PropType::Number, "Vertical margin in px."),
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "col",
        category: "Layout",
        doc: "Vertical flexbox layout. Children are placed top-to-bottom.

Supports alignment, gap spacing, and margins. Use for stacking elements
vertically.

```
#col(gap: 8, align: \"center\") {
  #text[Item 1]
  #text[Item 2]
  #text[Item 3]
}
```",
        props: &[
            PropDef::new("x", PropType::Number, "X offset for the column."),
            PropDef::new("y", PropType::Number, "Y offset for the column."),
            PropDef::new("align", PropType::Align, "Horizontal alignment: `\"start\"`, `\"center\"`, `\"end\"`."),
            PropDef::new("gap", PropType::Number, "Vertical gap between children in px."),
            PropDef::new("mx", PropType::Number, "Horizontal margin in px."),
            PropDef::new("my", PropType::Number, "Vertical margin in px."),
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "arrow",
        category: "Shape",
        doc: "Draw an arrow between two points or `@ref` anchors.

Supports direct (straight line) and ortho (right-angle) routing.
Arrows can be dashed, labeled, and use different arrowhead styles.

```
// Direct arrow
#arrow(@src.east, @dst.west, stroke: \"#C2185B\")

// Ortho (right-angle) arrow
#arrow(@src.south, @dst.north, route: \"ortho\", label: \"flow\")
```",
        props: &[
            PropDef::new("from", PropType::PosArray, "Start point as `[x, y]` or an `@ref.anchor` (e.g. `@box.east`)."),
            PropDef::new("to", PropType::PosArray, "End point as `[x, y]` or an `@ref.anchor`."),
            PropDef::new("stroke", PropType::Color, "Arrow line color."),
            PropDef::new("strokeWidth", PropType::Number, "Arrow line width."),
            PropDef::new("dashed", PropType::DashPattern, "Dash pattern like `\"6,4\"`."),
            PropDef::new("route", PropType::Route, "Routing: `\"direct\"` (straight) or `\"ortho\"` (right-angle L-shape)."),
            PropDef::new("label", PropType::String, "Label text displayed on the arrow."),
            PropDef::new("style", PropType::ArrowStyle, "Arrowhead style: `\"normal\"` (filled triangle) or `\"open\"` (V-shape)."),
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "flowArrow",
        category: "Shape",
        doc: "Alias for `arrow`. Provided for semantic clarity in flowcharts.

Behaves identically to `arrow` — all props are the same.",
        props: &[
            PropDef::new("from", PropType::PosArray, "Start point as `[x, y]` or `@ref.anchor`."),
            PropDef::new("to", PropType::PosArray, "End point as `[x, y]` or `@ref.anchor`."),
            PropDef::new("stroke", PropType::Color, "Arrow line color."),
            PropDef::new("strokeWidth", PropType::Number, "Arrow line width."),
            PropDef::new("dashed", PropType::DashPattern, "Dash pattern like `\"6,4\"`."),
            PropDef::new("route", PropType::Route, "Routing: `\"direct\"` or `\"ortho\"`."),
            PropDef::new("label", PropType::String, "Label text displayed on the arrow."),
            PropDef::new("style", PropType::ArrowStyle, "Arrowhead style: `\"normal\"` or `\"open\"`."),
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: true,
    },
    ComponentSpec {
        name: "typst",
        category: "Utility",
        doc: "Render Typst math or a full Typst document to SVG.

For inline math, use `$ ... $` syntax. For block math, use `$$ ... $$`.
For full Typst documents, use the `#typst!{ ... }` macro.

The Typst CLI must be installed. The first call may be slow
as Typst downloads packages.",
        props: &[
            PropDef::new("__typst", PropType::String, "Typst source content."),
        ],
        has_children: false,
    },
    ComponentSpec {
        name: "line",
        category: "Shape",
        doc: "Draw a line segment between two points.

Simpler than `arrow` — no arrowhead or routing options.
Useful for connectors, dividers, and axes.

```
#line(from: [20, 290], to: [260, 290], stroke: \"#9E9E9E\")
```",
        props: &[
            PropDef::new("from", PropType::PosArray, "Start point as `[x, y]` or `@ref.anchor`."),
            PropDef::new("to", PropType::PosArray, "End point as `[x, y]` or `@ref.anchor`."),
            PropDef::new("stroke", PropType::Color, "Line color."),
            PropDef::new("strokeWidth", PropType::Number, "Line width in px."),
            PropDef::new("dashed", PropType::DashPattern, "Dash pattern like `\"5,3\"`."),
            PropDef::new("label", PropType::String, "Label text displayed on the line."),
            PropDef::new("id", PropType::Id, "Element id for refs."),
        ],
        has_children: true,
    },
];

pub fn find_spec(name: &str) -> Option<&'static ComponentSpec> {
    SPECS.iter().find(|s| s.name == name)
}

pub fn all_component_names() -> Vec<&'static str> {
    SPECS.iter().map(|s| s.name).collect()
}

pub fn all_prop_names_for(comp: &str) -> Vec<&'static str> {
    find_spec(comp).map(|s| s.props.iter().map(|p| p.name).collect()).unwrap_or_default()
}

pub fn prop_doc(comp: &str, prop: &str) -> Option<&'static str> {
    find_spec(comp)?.props.iter().find(|p| p.name == prop).map(|p| p.doc)
}

pub fn spec_doc(comp: &str) -> Option<&'static str> {
    find_spec(comp).map(|s| s.doc)
}
