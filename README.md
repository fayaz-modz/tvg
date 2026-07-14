# Typescript Vector Graphics (TVG)

TVG is a Domain-Specific Language (DSL) that extends TypeScript to create beautiful, precise, and easily maintainable vector diagrams using a clean, declarative syntax. It compiles down to JavaScript, driving a smart runtime layout engine and rendering to SVG or raster formats (PNG, JPG).

TVG's syntax is inspired by **Typst**, combining layout flow, CSS-like defaults, relative anchors, and math equations into a fast developer workflow.

---

## Key Features

* **Typst-Inspired Syntax**: Quick, clean component calls using `#` prefix notation (e.g. `#rect(...)`, `#text[...]`).
* **Flexbox Layout Containers**: Automatic horizontal (`#row`) and vertical (`#col`) layout grids with customizable alignment and gaps.
* **Relative Positioning**: Place containers naturally using `rightOf: "id"` or `below: "id"` directions.
* **Connection Anchors**: Connect elements cleanly using `@ref.anchor` target syntax (e.g., `@nodeA.east` to `@nodeB.west`) with automatic coordinate resolution.
* **Perpendicular Offsets**: Shift arrows perpendicularly off edges to easily create parallel connector paths.
* **Typst Math Integration**: Native mathematical equations rendering (`$ x^2 $`, `$$ ... $$`) using local Typst CLI compilers.
* **Editor Integration**: Full Language Server Protocol (LSP) supporting auto-completions, type signatures, diagnostics, and hover documentation.

---

## Documentation

For detailed information, please refer to the specific guides inside the [docs/](file:///data/projects/svgg/tvg/docs/) directory:

1. **[Language Syntax Guide](file:///data/projects/svgg/tvg/docs/language.md)**: Master components (`svg`), text interpolation (`[...]`), directives (`#set`), and reference tags (`<tag>`).
2. **[Component API Reference](file:///data/projects/svgg/tvg/docs/reference.md)**: Property signatures, default values, and usage details for all built-in elements.
3. **[Layout & Positioning Guide](file:///data/projects/svgg/tvg/docs/layout_positioning.md)**: Explore flexboxes, relative positioning, anchors, coordinate arithmetic, and auto-sizing.
4. **[CLI & Tooling Guide](file:///data/projects/svgg/tvg/docs/cli_lsp.md)**: Compiler CLI commands (`tvg compile`, `tvg watch`) and editor LSP setup.

---

## Quick Start

### Build the Compiler
Compile the native compiler from source:
```bash
cargo build --release
```

### Compile a TVG File
Transpile a `.tvg` diagram to SVG:
```bash
target/release/tvg examples/demo.tvg
```

Render to a raster image at 2x resolution scale:
```bash
target/release/tvg examples/demo.tvg output.png --scale 2.0
```

### Start Live Watcher
Watch a file and recompile it automatically on every edit:
```bash
target/release/tvg watch examples/demo.tvg
```

---

## Example Diagram

Below is a simple flowchart illustrating a pipeline using auto-sizing, columns, and connection arrows:

```tsvg
#canvas(background: "#FFFFFF", width: 800, height: 400)

#section(x: 40, y: 50, label: "Application Pipeline", stroke: "#1C4E80", radius: 6) {
  #col(gap: 30, align: "center", my: 20) {
    #rect(width: 140, height: 45, fill: "#E3F2FD", stroke: "#1976D2", rx: 4) <stepA> [
      #set text(fontSize: 12, fontWeight: "bold", textAnchor: "middle")
      #text[Fetch Data]
    ]

    #rect(width: 140, height: 45, fill: "#FCE4EC", stroke: "#C2185B", rx: 4) <stepB> [
      #set text(fontSize: 12, fontWeight: "bold", textAnchor: "middle")
      #text[Process Math $ \int_0^x t^2 dt $]
    ]

    #rect(width: 140, height: 45, fill: "#E8F5E9", stroke: "#388E3C", rx: 4) <stepC> [
      #set text(fontSize: 12, fontWeight: "bold", textAnchor: "middle")
      #text[Render Output]
    ]
  }
}

// Draw connection arrows using anchors
#arrow(@stepA.south, @stepB.north, route: "direct", stroke: "#1976D2")
#arrow(@stepB.south, @stepC.north, route: "direct", stroke: "#C2185B")
```
