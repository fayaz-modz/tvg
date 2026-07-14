# TVG Language Syntax Guide

Typescript Vector Graphics (TVG) is a Domain-Specific Language (DSL) extending TypeScript to describe vector graphics diagrams. It uses a declarative, tree-based syntax inspired by Typst, which transpiles to JavaScript and evaluates into a smart runtime layout and renderer.

---

## 1. Document Structure & File Format

TVG source files use the `.tvg` file extension. A file can optionally import components, define new components, configure defaults, and describe the diagram tree.

### Simple Example
```tsvg
#canvas(width: 800, height: 600, background: "#fafafa")

#rect(x: 50, y: 50, width: 200, height: 100, rx: 8) [
  #set text(fontSize: 14, fontWeight: "bold")
  #text[Hello, TVG!]
]
```

---

## 2. Component Declarations (`svg`)

Components represent reusable graphical elements or layouts. They are defined using the `svg` keyword (with optional `export` or `export default` prefixes) and accept typed parameters.

### Syntax
```typescript
svg ComponentName(parameterList) {
  // body statement tree
}
```

### Parameters
Parameters can be typed variables or destructured objects:
```typescript
// Named parameters
svg badge(x: number, y: number, label: string) {
  #group(transform: "translate(" + x + ", " + y + ")") {
    #rect(width: 50, height: 20, rx: 10)
    #text[#label]
  }
}

// Destructured parameter object
svg card({ title: string, description: string }) {
  #col(gap: 8) {
    #text(fontWeight: "bold")[#title]
    #text(fill: "#555555")[#description]
  }
}
```

---

## 3. Invoking Components (`#`)

Built-in shapes, layouts, or custom components are called with a `#` prefix followed by properties and content block / children.

### Element Call Syntax
```tsvg
#component_name(properties) {
  // nested children
}

// Shorthand for text or inline children using square brackets
#component_name(properties)[content]
```

Properties are specified inside parentheses as comma-separated key-value pairs. 
* Parameter keys do not need quotes.
* Values can be literals, variables, or expressions.

---

## 4. Text & Math Interpolation (`[...]`)

Content inside square brackets `[...]` represents nested content. Character sequences are parsed as text, while variables and math blocks can be embedded.

* **Variable Interpolation**: Reference variables inside text using `#name` syntax.
* **Inline Math**: Wraps Typst math syntax inside single dollar signs: `$ <typst-math-formula> $`.
* **Block Math**: Wraps Typst math syntax inside double dollar signs: `$$ <typst-math-formula> $$`.
* **Typst Blocks**: Renders fully featured Typst templates using `#typst!{ ... }`.

```tsvg
#text[This is normal text with inline math $ x^2 + y^2 = r^2 $ and variable #label.]
```

---

## 5. Directives (`#set`)

Directives alter style defaults dynamically. They specify a target component and the properties that all subsequent instances in that scope should inherit.

### Syntax
```tsvg
#set component_name(properties)
```

### Example
```tsvg
// Style overrides within this block only
#col(gap: 12) {
  #set rect(fill: "#E3F2FD", stroke: "#1976D2", rx: 4)

  #rect(width: 80, height: 40) // Will inherit fill, stroke, and rx
  #rect(width: 80, height: 40, fill: "#FFEB3B") // Overrides fill only
}
```

---

## 6. Labeled References & Tags (`<tag>`)

You can assign unique identifiers to elements for layout alignment or connector arrow targets.

### Declaring a Tag
A tag is declared by appending `<tagName>` or `<tagName>` after an element call:
```tsvg
#rect(width: 120, height: 50) <myBox>
```

### Referencing a Tag
Refer to a tag using the `@tagName` notation. Points on an element can be targeted using anchors like `.east`, `.west`, `.north`, and `.south`:
```tsvg
#arrow(@boxA.east, @boxB.west)
```

---

## 7. TypeScript Types & Comments

Since TVG is based on TypeScript, it supports standard type annotations, interfaces, type aliases, and comments.

### Type System
The compiler understands types for safety and IDE completions:
* Predefined types: `number`, `string`, `boolean`, `any`, `void`, `color`, `object`.
* Type aliases: `type Point = [number, number]`.
* Interfaces:
  ```typescript
  interface CardProps {
    title: string;
    width?: number;
  }
  ```

### Comments
Standard JavaScript/TypeScript comments are ignored by the layout engine:
```typescript
// Single-line comment

/*
  Multi-line comment
*/
```
