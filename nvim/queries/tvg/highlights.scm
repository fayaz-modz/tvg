; ── Keywords ──
[
  "import"
  "from"
  "as"
  "export"
  "default"
  "svg"
  "interface"
  "type"
  "const"
  "let"
  "var"
  "for"
  "of"
  "in"
  "if"
  "else"
  "use"
  "function"
  "return"
] @keyword

; ── Directives ──
(directive_keyword) @keyword.directive
(directive_call
  target: (identifier) @property)

; ── Type declarations ──
(interface_declaration
  name: (identifier) @type)
(type_alias_declaration
  name: (identifier) @type)
(predefined_type) @type.builtin
(property_signature
  name: (identifier) @property
  type: (_) @type)

; ── Variables ──
(variable_declarator
  name: (identifier) @variable)
(variable_declarator
  type: (_) @type)
(parameter_property
  name: (identifier) @parameter
  type: (_) @type)

; ── Component definitions ──
(component_def
  name: (identifier) @function)
(export_diagram
  name: (identifier) @function)

; ── Function declarations ──
(function_declaration
  name: (identifier) @function)

; ── Call expressions (regular JS function calls) ──
(call_expression
  function: (identifier) @function.call)

; ── Component calls ──
(component_call
  name: (component_identifier) @function.call)

; ── Import targets ──
(import_statement
  (identifier) @variable)
(import_statement
  (string) @string.special.path)

; ── References ──
(ref_tag
  name: (identifier) @label)
(at_ref) @label

; ── Properties and members ──
(property
  key: (identifier) @property)
(member_expression
  property: (identifier) @property.member)

; ── Content interpolation ──
(content_interpolation
  (identifier) @variable)
(content_interpolation
  (member_expression) @variable.member)
(content_interpolation
  (binary_expression) @operator)

; ── Math expressions ──
(math_expression) @string.special

; ── Built-in JS globals ──
; Type constructors (purple)
((identifier) @type.builtin
  (#any-of? @type.builtin
    "Array" "Object" "String" "Number" "Boolean"
    "Date" "RegExp" "Map" "Set" "Promise" "Error"))

; Namespace globals (orange, like @constant)
((identifier) @constant
  (#any-of? @constant
    "JSON" "Math"))

; Module/variable globals (red)
((identifier) @variable.builtin
  (#any-of? @variable.builtin
    "console"))

; Global utility functions
((identifier) @function.builtin
  (#any-of? @function.builtin
    "parseInt" "parseFloat" "isNaN" "isFinite"))

; Global value constants
((identifier) @constant.builtin
  (#any-of? @constant.builtin
    "NaN" "Infinity" "undefined"))

; ── Literals ──
(string) @string
(number) @number
(hex_color) @string.special
(boolean) @boolean
(comment) @comment

; ── Punctuation ──
[
  ";"
  ":"
  ","
  "."
] @punctuation.delimiter
[
  "["
  "]"
  "{"
  "}"
  "("
  ")"
  "<"
  ">"
] @punctuation.bracket

; ── Operators ──
[
  "="
  "+"
  "-"
  "*"
  "/"
  "%"
  "<"
  ">"
  "<="
  ">="
  "=="
  "==="
  "!="
  "!=="
  "&&"
  "||"
  "!"
  "++"
  "--"
  "+="
  "-="
  "*="
  "/="
] @operator
