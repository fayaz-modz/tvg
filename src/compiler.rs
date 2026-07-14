use std::cell::RefCell;
use std::path::Path;
use anyhow::Result;
use tree_sitter::{Parser, Language, Node};

thread_local! {
    static SOURCE_DIR: RefCell<Option<String>> = RefCell::new(None);
}

unsafe extern "C" {
    fn tree_sitter_tvg() -> Language;
}

pub fn parse_to_js(source: &str, source_path: Option<&str>) -> Result<String> {
    if let Some(path) = source_path {
        if let Some(parent) = Path::new(path).parent() {
            SOURCE_DIR.with(|d| *d.borrow_mut() = Some(parent.to_string_lossy().to_string()));
        }
    }
    let mut parser = Parser::new();
    let language = unsafe { tree_sitter_tvg() };
    parser.set_language(&language)?;

    let tree = parser.parse(source, None).ok_or_else(|| anyhow::anyhow!("Parse error"))?;
    let root = tree.root_node();
    
    let mut out = String::new();
    transpile_node(root, source.as_bytes(), &mut out).map_err(|e| {
        let msg = e.to_string();
        // Append source location if the error has file info
        anyhow::anyhow!("{}", msg)
    })?;
    
    Ok(out)
}

fn transpile_node(node: Node, source: &[u8], out: &mut String) -> Result<()> {
    let kind = node.kind();
    
    match kind {
        "source_file" => {
            let mut cursor = node.walk();
            let mut prelude = Vec::new();
            let mut body = Vec::new();
            let mut has_export_diagram = false;
            let mut export_diagram_name = String::new();
            
            for child in node.children(&mut cursor) {
                match child.kind() {
                    "import_statement" | "component_def" => prelude.push(child),
                    "export_diagram" => {
                        has_export_diagram = true;
                        if let Some(name_node) = child.child_by_field_name("name") {
                            export_diagram_name = name_node.utf8_text(source)?.to_string();
                        }
                        prelude.push(child);
                    }
                    _ => body.push(child),
                }
            }
            
            for child in prelude {
                transpile_node(child, source, out)?;
                out.push('\n');
            }
            
            if has_export_diagram && body.is_empty() {
                // Old-style export default svg Name() { ... }
                out.push_str(&format!("{export_diagram_name}();\n"));
            } else {
                // New-style: implicit Main wrapping
                out.push_str("\nfunction __Main() {\n  const __children = [];\n  let __context = {};\n");
                
                for child in body {
                    let src_ln = child.start_position().row + 1;
                    if child.kind() == "expression_statement" || child.kind() == "component_call" {
                        out.push_str(&format!("// tvg:{src_ln}\n  __children.push("));
                        transpile_node(child, source, out)?;
                        out.push_str(");\n");
                    } else if child.kind() == "directive_call" {
                        out.push_str(&format!("// tvg:{src_ln}\n"));
                        transpile_node(child, source, out)?;
                        out.push_str(";\n");
                    } else if child.kind() == "variable_declaration" {
                        out.push_str(&format!("// tvg:{src_ln}\n"));
                        transpile_node(child, source, out)?;
                        out.push_str(";\n");
                    } else if child.kind() == "for_statement" || child.kind() == "if_statement" || child.kind() == "function_declaration" {
                        out.push_str(&format!("// tvg:{src_ln}\n"));
                        transpile_node(child, source, out)?;
                        out.push_str("\n");
                    } else if child.kind() != "comment" {
                        transpile_node(child, source, out)?;
                    }
                }
                
                out.push_str("\n  return group({}, __children);\n}\n");
                out.push_str("__Main();\n");
            }
        }
        "export_diagram" => {
            // Old-style: export default svg Name(...) { ... }
            let name = node.child_by_field_name("name").unwrap().utf8_text(source)?;
            out.push_str(&format!("function {}(", name));
            
            let mut has_params = false;
            if let Some(params) = node.child_by_field_name("parameters") {
                let mut cursor = params.walk();
                for child in params.children(&mut cursor) {
                    if child.kind() == "(" || child.kind() == ")" { continue; }
                    if !has_params { has_params = true; } else { out.push_str(", "); }
                    out.push_str(child.utf8_text(source)?);
                }
            }
            if has_params {
                out.push_str(", __childrenArg, refId) {\n");
            } else {
                out.push_str("__childrenArg, refId) {\n");
            }
            out.push_str("  const __children = __childrenArg || [];\n  let __context = {};\n");
            
            let body = node.child_by_field_name("body").unwrap();
            let mut cursor = body.walk();
            for child in body.children(&mut cursor) {
                if child.kind() == "{" || child.kind() == "}" { continue; }
                let src_ln = child.start_position().row + 1;
                if child.kind() == "expression_statement" || child.kind() == "component_call" {
                    out.push_str(&format!("// tvg:{src_ln}\n  __children.push("));
                    transpile_node(child, source, out)?;
                    out.push_str(");\n");
                } else if child.kind() == "directive_call" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    transpile_node(child, source, out)?;
                    out.push_str(";\n");
                } else if child.kind() == "variable_declaration" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    transpile_node(child, source, out)?;
                    out.push_str(";\n");
                } else if child.kind() == "for_statement" || child.kind() == "if_statement" || child.kind() == "function_declaration" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    transpile_node(child, source, out)?;
                    out.push_str("\n");
                } else if child.kind() != "comment" {
                    transpile_node(child, source, out)?;
                }
            }
            out.push_str("\n  return group({}, __children, refId);\n}\n");
        }
        "import_statement" => {
            let mut cursor = node.walk();
            let mut import_path = None;
            for child in node.children(&mut cursor) {
                if child.kind() == "string" {
                    import_path = Some(child.utf8_text(source)?.trim_matches('"').trim_matches('\'').trim_matches('`').to_string());
                }
            }
            if let Some(path) = import_path {
                if path.ends_with("std.tvg") {
                    let possible_paths = vec!["examples/std.tvg", "../examples/std.tvg", "std.tvg"];
                    for p in possible_paths {
                        if let Ok(std_src) = std::fs::read_to_string(p) {
                            let mut parser = Parser::new();
                            let language = unsafe { tree_sitter_tvg() };
                            parser.set_language(&language).unwrap();
                            let std_tree = parser.parse(&std_src, None).unwrap();
                            let mut std_cursor = std_tree.root_node().walk();
                            for std_child in std_tree.root_node().children(&mut std_cursor) {
                                if std_child.kind() == "component_def" {
                                    transpile_node(std_child, std_src.as_bytes(), out)?;
                                    out.push('\n');
                                }
                            }
                            break;
                        }
                    }
                } else {
                    // Resolve non-std import
                    let resolved = SOURCE_DIR.with(|d| {
                        let dir = d.borrow();
                        dir.as_ref().map(|d| {
                            let base = Path::new(d);
                            base.join(&path)
                        })
                    });
                    if let Some(resolved_path) = resolved {
                        let resolved_str = resolved_path.to_string_lossy().to_string();
                        if let Ok(import_src) = std::fs::read_to_string(&resolved_path) {
                            // Strip export keywords and emit as top-level JS with source annotations
                            let stripped = strip_export_keywords(&import_src);
                            for (i, line) in stripped.lines().enumerate() {
                                out.push_str(&format!("// tvgsrc:{}:{}\n{}\n", resolved_str, i + 1, line));
                            }
                            out.push('\n');
                        } else {
                            anyhow::bail!("import file not found: {}", resolved_str);
                        }
                    } else {
                        anyhow::bail!("cannot resolve import: {} (no source directory)", path);
                    }
                }
            }
        }
        "component_def" => {
            let name = node.child_by_field_name("name").unwrap().utf8_text(source)?;
            out.push_str(&format!("function {}(", name));
            
            let mut has_params = false;
            let params = node.child_by_field_name("parameters").unwrap();
            let mut cursor = params.walk();
            for child in params.children(&mut cursor) {
                if child.kind() == "(" || child.kind() == ")" { continue; }
                if has_params { out.push_str(", "); }
                has_params = true;
                if child.kind() == "object_pattern" {
                    out.push('{');
                    let mut pcursor = child.walk();
                    for prop in child.children(&mut pcursor) {
                        if prop.kind() == "{" || prop.kind() == "}" || prop.kind() == "," { continue; }
                        if prop.kind() == "parameter_property" {
                            let prop_name = prop.child_by_field_name("name").unwrap().utf8_text(source)?;
                            out.push_str(prop_name);
                            out.push_str(", ");
                        }
                    }
                    out.push('}');
                } else {
                    out.push_str(child.utf8_text(source)?);
                }
            }
            if has_params { out.push_str(", "); } else { out.push_str("_args, "); }
            out.push_str("__childrenArg, refId) {\n  const __children = __childrenArg || [];\n  let __context = {};\n");
            
            let body = node.child_by_field_name("body").unwrap();
            let mut cursor = body.walk();
            for child in body.children(&mut cursor) {
                if child.kind() == "{" || child.kind() == "}" { continue; }
                
                let src_ln = child.start_position().row + 1;
                if child.kind() == "expression_statement" || child.kind() == "component_call" {
                    out.push_str(&format!("// tvg:{src_ln}\n  __children.push("));
                    transpile_node(child, source, out)?;
                    out.push_str(");\n");
                } else if child.kind() == "directive_call" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    transpile_node(child, source, out)?;
                    out.push_str(";\n");
                } else if child.kind() == "variable_declaration" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    transpile_node(child, source, out)?;
                    out.push_str(";\n");
                } else if child.kind() == "for_statement" || child.kind() == "if_statement" || child.kind() == "function_declaration" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    out.push_str("\n");
                } else if child.kind() != "comment" {
                    transpile_node(child, source, out)?;
                }
            }
            out.push_str("\n  return group({}, __children, refId);\n}\n");
        }
        "block" => {
            out.push_str("{\n  let __context_parent = __context;\n  __context = { ...__context_parent };\n");
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "{" || child.kind() == "}" { continue; }
                
                let src_ln = child.start_position().row + 1;
                if child.kind() == "expression_statement" || child.kind() == "component_call" {
                    out.push_str(&format!("// tvg:{src_ln}\n  __children.push("));
                    transpile_node(child, source, out)?;
                    out.push_str(");\n");
                } else if child.kind() == "directive_call" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    transpile_node(child, source, out)?;
                    out.push_str(";\n");
                } else if child.kind() == "variable_declaration" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    transpile_node(child, source, out)?;
                    out.push_str(";\n");
                } else if child.kind() == "for_statement" || child.kind() == "if_statement" || child.kind() == "function_declaration" {
                    out.push_str(&format!("// tvg:{src_ln}\n"));
                    out.push_str("\n");
                } else if child.kind() != "comment" {
                    transpile_node(child, source, out)?;
                }
            }
            out.push_str("\n  __context = __context_parent;\n}");
        }
        "directive_call" => {
            let target = node.child_by_field_name("target").unwrap().utf8_text(source)?;
            out.push_str(&format!("__context[{:?}] = Object.assign(__context[{:?}] || {{}}, ", target, target));
            
            out.push('{');
            let mut pos_args = Vec::new();
            if let Some(args_node) = node.child_by_field_name("arguments") {
                let mut cursor = args_node.walk();
                for child in args_node.children(&mut cursor) {
                    if child.kind() == "argument" {
                        if child.child_count() == 3 {
                            let name = child.child_by_field_name("name").unwrap().utf8_text(source)?;
                            let value = child.child_by_field_name("value").unwrap();
                            out.push_str(name);
                            out.push_str(": ");
                            transpile_node(value, source, out)?;
                            out.push_str(", ");
                        } else {
                            pos_args.push(child);
                        }
                    }
                }
            }
            if !pos_args.is_empty() {
                out.push_str("__pos: [");
                for (i, p) in pos_args.iter().enumerate() {
                    transpile_node(*p, source, out)?;
                    if i < pos_args.len() - 1 {
                        out.push_str(", ");
                    }
                }
                out.push_str("], ");
            }
            out.push_str("})");
        }
        "component_call" | "content_interpolation" => {
            if kind == "content_interpolation" {
                let expr = node.child(1).unwrap();
                transpile_node(expr, source, out)?;
                return Ok(());
            }

            let name_node = node.child_by_field_name("name").unwrap();
            let name_text = name_node.utf8_text(source)?;
            let name = name_text.trim().trim_start_matches('#');
            
            out.push_str(name);
            out.push('(');
            
            out.push_str(&format!("Object.assign({{}}, __context[{:?}] || {{}}, {{", name));
            let mut pos_args = Vec::new();
            if let Some(args_node) = node.child_by_field_name("arguments") {
                let mut cursor = args_node.walk();
                for child in args_node.children(&mut cursor) {
                    if child.kind() == "argument" {
                        if child.child_count() == 3 {
                            let name = child.child_by_field_name("name").unwrap().utf8_text(source)?;
                            let value = child.child_by_field_name("value").unwrap();
                            out.push_str(name);
                            out.push_str(": ");
                            transpile_node(value, source, out)?;
                            out.push_str(", ");
                        } else {
                            pos_args.push(child);
                        }
                    }
                }
            }
            if !pos_args.is_empty() {
                out.push_str("__pos: [");
                for (i, p) in pos_args.iter().enumerate() {
                    transpile_node(*p, source, out)?;
                    if i < pos_args.len() - 1 {
                        out.push_str(", ");
                    }
                }
                out.push_str("], ");
            }
            out.push_str("})");
            
            if let Some(content_node) = node.child_by_field_name("content") {
                out.push_str(", (function() {\n  const __children = [];\n  let __context_parent = __context;\n  __context = { ...__context_parent };\n");
                let mut cursor = content_node.walk();
                for child in content_node.children(&mut cursor) {
                    if child.kind() == "[" || child.kind() == "]" || child.kind() == "{" || child.kind() == "}" { continue; }
                    
                    let src_ln = child.start_position().row + 1;
                    if child.kind() == "content_text" {
                        let text = child.utf8_text(source)?.trim();
                        if !text.is_empty() {
                            out.push_str(&format!("// tvg:{src_ln}\n  __children.push(text({{content: {:?}}}));\n", text));
                        }
                    } else if child.kind() == "content_interpolation" || child.kind() == "string" {
                        out.push_str(&format!("// tvg:{src_ln}\n  __children.push(text({{content: "));
                        transpile_node(child, source, out)?;
                        out.push_str("}));\n");
                    } else if child.kind() == "component_call" {
                        // Check if this is a bare #name reference (no args, no content, no ref)
                        let has_args = child.child_by_field_name("arguments").is_some();
                        let has_content = child.child_by_field_name("content").is_some();
                        let has_ref = child.child_by_field_name("ref").is_some() || child.child_by_field_name("ref_after").is_some();
                        if !has_args && !has_content && !has_ref {
                            let name_node = child.child_by_field_name("name").unwrap();
                            let name = name_node.utf8_text(source)?.trim_start_matches('#');
                            out.push_str(&format!("// tvg:{src_ln}\n  __children.push(text({{content: {:?}}}));\n", name));
                        } else {
                            out.push_str(&format!("// tvg:{src_ln}\n  __children.push("));
                            transpile_node(child, source, out)?;
                            out.push_str(");\n");
                        }
                    } else if child.kind() == "expression_statement" {
                        out.push_str(&format!("// tvg:{src_ln}\n  __children.push("));
                        transpile_node(child, source, out)?;
                        out.push_str(");\n");
                    } else if child.kind() == "directive_call" {
                        out.push_str(&format!("// tvg:{src_ln}\n"));
                        transpile_node(child, source, out)?;
                        out.push_str(";\n");
                    } else if child.kind() == "math_expression" || child.kind() == "typst_macro" {
                        out.push_str(&format!("// tvg:{src_ln}\n  __children.push("));
                        transpile_node(child, source, out)?;
                        out.push_str(");\n");
                    } else if child.kind() != "comment" {
                        out.push_str(&format!("// tvg:{src_ln}\n"));
                        transpile_node(child, source, out)?;
                        out.push_str("\n");
                    }
                }
                out.push_str("  __context = __context_parent;\n  return __children;\n})()");
            } else {
                out.push_str(", []");
            }
            
            let mut found_ref = false;
            if let Some(ref_node) = node.child_by_field_name("ref") {
                let ref_name = ref_node.child_by_field_name("name").unwrap().utf8_text(source)?;
                out.push_str(&format!(", {:?}", ref_name));
                found_ref = true;
            } else if let Some(ref_node) = node.child_by_field_name("ref_after") {
                let ref_name = ref_node.child_by_field_name("name").unwrap().utf8_text(source)?;
                out.push_str(&format!(", {:?}", ref_name));
                found_ref = true;
            }
            if !found_ref {
                out.push_str(", null");
            }
            
            out.push(')');
        }
        "binary_expression" => {
            let left = node.child_by_field_name("left").unwrap();
            let op = node.child_by_field_name("operator").unwrap().utf8_text(source)?;
            let right = node.child_by_field_name("right").unwrap();
            
            out.push_str("__expr(");
            out.push_str(&format!("{:?}, ", op));
            transpile_node(left, source, out)?;
            out.push_str(", ");
            transpile_node(right, source, out)?;
            out.push(')');
        }
        "array" => {
            out.push('[');
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "[" || child.kind() == "]" { continue; }
                transpile_node(child, source, out)?;
            }
            out.push(']');
        }
        "variable_declaration" => {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                let kind = child.kind();
                if kind == "let" || kind == "const" || kind == "var" || kind == "export" {
                    out.push_str(child.utf8_text(source)?);
                    out.push(' ');
                } else if kind == "variable_declarator" {
                    transpile_node(child, source, out)?;
                }
            }
        }
        "variable_declarator" => {
            let name = node.child_by_field_name("name").unwrap();
            transpile_node(name, source, out)?;
            if let Some(value) = node.child_by_field_name("value") {
                out.push_str(" = ");
                transpile_node(value, source, out)?;
            }
        }
        "interface_declaration" | "type_alias_declaration" => {
            // TypeScript-only constructs — no JS output needed
        }
        "property_signature" => {
            // Used inside interfaces/objects — skip in JS output
        }
        "array_type" | "object_type" | "union_type" | "generic_type" | "predefined_type" => {
            // TypeScript type annotations — no JS output
        }
        "type_parameters" => {
            // TypeScript generic type params — no JS output
        }
        "for_statement" => {
            let mut cursor = node.walk();
            let mut semi_count = 0u32;
            for child in node.children(&mut cursor) {
                let kind = child.kind();
                if kind == "for" { out.push_str("for"); }
                else if kind == "(" { out.push('('); }
                else if kind == ")" { out.push(')'); }
                else if kind == ";" { out.push(';'); semi_count += 1; }
                else if kind == "block" {
                    transpile_node(child, source, out)?;
                } else if kind != "comment" {
                    // Use real JS operators for condition (before 2nd semicolon) and step (after)
                    if semi_count >= 1 {
                        transpile_as_js(child, source, out)?;
                    } else {
                        transpile_node(child, source, out)?;
                    }
                }
            }
        }
        "if_statement" => {
            out.push_str("if (");
            if let Some(cond) = node.child_by_field_name("condition") {
                transpile_as_js(cond, source, out)?;
            }
            out.push(')');
            if let Some(cons) = node.child_by_field_name("consequence") {
                transpile_node(cons, source, out)?;
            }
            if let Some(alt) = node.child_by_field_name("alternative") {
                out.push_str(" else ");
                transpile_node(alt, source, out)?;
            }
        }
        "function_declaration" => {
            let name = node.child_by_field_name("name").unwrap().utf8_text(source)?;
            out.push_str("function ");
            out.push_str(name);
            if let Some(params) = node.child_by_field_name("parameters") {
                transpile_node(params, source, out)?;
            }
            if let Some(body) = node.child_by_field_name("body") {
                transpile_node(body, source, out)?;
            }
        }
        "return_statement" => {
            out.push_str("return");
            if let Some(expr) = node.child(1) {
                if expr.kind() != ";" {
                    out.push(' ');
                    transpile_node(expr, source, out)?;
                }
            }
        }
        "expression_statement" => {
            let child = node.child(0).unwrap();
            transpile_node(child, source, out)?;
        }
        "number" => {
            let text = node.utf8_text(source)?;
            let num: String = text.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            out.push_str(&num);
        }
        "boolean" => {
            out.push_str(node.utf8_text(source)?);
        }
        "identifier" | "string" => {
            out.push_str(node.utf8_text(source)?);
        }
        "at_ref" => {
            let text = node.utf8_text(source)?;
            let tag = text.trim_start_matches('@');
            out.push_str(&format!("__ref({:?})", tag));
        }
        "hex_color" => {
            let text = node.utf8_text(source)?;
            out.push_str(&format!("{:?}", text));
        }
        "math_expression" => {
            let raw = node.utf8_text(source)?;
            out.push_str(&format!("typst({{__typst: {:?}}}, [])", raw));
        }
        "typst_macro" => {
            let content_node = node.child_by_field_name("content").unwrap();
            let raw = content_node.utf8_text(source)?;
            let inner = raw.trim().trim_start_matches('{').trim_end_matches('}').trim();
            out.push_str(&format!("typst({{__typst: {:?}}}, [])", inner));
        }
        "comment" => {}
        _ => {
            if node.child_count() > 0 {
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    transpile_node(child, source, out)?;
                }
            } else {
                out.push_str(node.utf8_text(source)?);
            }
        }
    }
    
    Ok(())
}

fn transpile_as_js(node: Node, source: &[u8], out: &mut String) -> Result<()> {
    match node.kind() {
        "binary_expression" => {
            let left = node.child_by_field_name("left").unwrap();
            let op = node.child_by_field_name("operator").unwrap().utf8_text(source)?.to_string();
            let right = node.child_by_field_name("right").unwrap();
            transpile_as_js(left, source, out)?;
            out.push(' ');
            out.push_str(&op);
            out.push(' ');
            transpile_as_js(right, source, out)?;
        }
        "unary_expression" => {
            let op = node.child_by_field_name("operator").unwrap().utf8_text(source)?;
            let arg = node.child_by_field_name("argument").unwrap();
            out.push_str(op);
            transpile_as_js(arg, source, out)?;
        }
        "parenthesized_expression" => {
            out.push('(');
            if let Some(child) = node.child(0) {
                transpile_as_js(child, source, out)?;
            }
            out.push(')');
        }
        _ => transpile_node(node, source, out)?,
    }
    Ok(())
}

fn strip_export_keywords(source: &str) -> String {
    source
        .replace("export default function", "function")
        .replace("export default class", "class")
        .replace("export function", "function")
        .replace("export const", "const")
        .replace("export let", "let")
        .replace("export var", "var")
        .replace("export interface", "interface")
        .replace("export type", "type")
        .replace("export class", "class")
        .replace("export enum", "enum")
        .replace("export abstract", "abstract")
        .replace("export async function", "async function")
}
