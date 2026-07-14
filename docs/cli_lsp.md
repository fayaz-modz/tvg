# TVG CLI & LSP Tooling Guide

TVG provides a fast, native compiler CLI and a compliant Language Server Protocol (LSP) to support high-performance rendering, file watching, and editor integrations.

---

## 1. CLI Commands

The TVG executable provides commands to compile diagrams, watch for changes, or start the editor language server.

### 1. Compilation
Compiles a `.tvg` source file to a standard vector graphic (`.svg`) or raster image (`.png`, `.jpg`, `.jpeg`).

```bash
tvg [file] [output] [options]
```

* **Default behavior**: If `[output]` is omitted, it defaults to the input filename with `.svg` extension (e.g. `examples/demo.tvg` -> `examples/demo.svg`).
* **Format conversion**: The output format is automatically detected from the file extension of `[output]`. Providing a `.png` extension triggers rasterization.

#### Options
* `--scale <value>`: Rescaling multiplier for raster rendering (PNG/JPG outputs). Defaults to `2.0` (Retina resolution).

#### Example
```bash
# Compile to SVG
tvg examples/demo.tvg

# Compile to PNG with 3x scale resolution
tvg examples/demo.tvg examples/output.png --scale 3.0
```

---

### 2. Live File Watching (`watch`)
Listens to changes on the target `.tvg` file and compiles it immediately on file modifications. It is designed to work with hot-reload document viewers.

```bash
tvg watch <file> [output] [options]
```

#### Example
```bash
tvg watch examples/demo.tvg
```

---

### 3. Language Server Protocol (`lsp`)
Launches the built-in Language Server Protocol over standard input/output (`stdio`). This provides editor features for IDEs supporting LSP.

```bash
tvg lsp
```

---

## 2. LSP Features

The TVG Language Server provides native language tooling support:

1. **Auto-Completions**: Completes built-in shape tags (`#rect`, `#text`), layout attributes, relative directions (`rightOf`, `below`), and user-defined custom components.
2. **Hover Documentation**: Extract documentation block comments above components and displays them, along with type signatures and parameters, on hover.
3. **Diagnostics & Validations**: Provides syntax checking, matching brackets/parentheses, type checking, and compilation warnings directly in your editor.
4. **Go-To-Definition**: Jumps directly to definitions for imports, custom components, variables, and referenced `<tag>` elements.
