use std::collections::HashMap;
use std::sync::Mutex;

use tower_lsp::lsp_types::*;
use tower_lsp::jsonrpc::Result;
use tower_lsp::{Client, LanguageServer, LspService, Server};

use crate::spec::{all_component_names, find_spec, ComponentSpec};
use crate::ts_types::printer::print_type;

// ── Inline doc extraction for user-defined components ──

#[derive(Debug, Clone)]
struct UserParam {
    name: String,
    doc: String,
}

#[derive(Debug, Clone)]
struct UserComp {
    name: String,
    doc: String,
    params: Vec<UserParam>,
    line: u32,
}

#[derive(Debug, Clone)]
struct UserVar {
    name: String,
    kind: String,
    type_annotation: Option<String>,
    line: u32,
    col: u32,
}

#[derive(Debug, Clone)]
struct InterfaceMember {
    name: String,
    type_annotation: Option<String>,
}

#[derive(Debug, Clone)]
struct UserInterface {
    name: String,
    members: Vec<InterfaceMember>,
    line: u32,
    col: u32,
    end_line: u32,
}

#[derive(Debug, Clone)]
struct UserImport {
    name: String,
    source_path: String,
}

fn extract_imports(source: &str) -> Vec<UserImport> {
    let mut imports = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(body) = trimmed.strip_prefix("import ") {
            // Extract "from" path
            let from_path = if let Some(from_pos) = body.rfind("from ") {
                let after = &body[from_pos + 5..].trim().trim_matches('"').trim_matches('\'').trim_matches('`');
                let end = after.find(|c: char| c == '"' || c == '\'' || c == '`' || c == ';' || c == ' ')
                    .unwrap_or(after.len());
                after[..end].to_string()
            } else { String::new() };

            if let Some(brace_pos) = body.find('{') {
                if let Some(close_pos) = body[brace_pos..].find('}') {
                    let names = &body[brace_pos + 1..brace_pos + close_pos];
                    for name in names.split(',') {
                        let name = name.trim().to_string();
                        if !name.is_empty() {
                            imports.push(UserImport { name, source_path: from_path.clone() });
                        }
                    }
                }
            } else {
                let from_pos = body.rfind("from").unwrap_or(body.len());
                let name = body[..from_pos].trim().to_string();
                if !name.is_empty() && !name.starts_with('{') {
                    imports.push(UserImport { name, source_path: from_path });
                }
            }
        }
    }
    imports
}

fn extract_user_comps(source: &str) -> Vec<UserComp> {
    let mut comps = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();

        if trimmed.starts_with("svg ") || trimmed.starts_with("export svg ") || trimmed.starts_with("export default svg ") {
            let keyword_len = if trimmed.starts_with("export default svg ") { 19 }
                else if trimmed.starts_with("export svg ") { 11 }
                else { 4 };
            let after = &trimmed[keyword_len..];
            let name_end = after.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(after.len());
            let name = after[..name_end].to_string();

            let mut doc_lines = Vec::new();
            let mut j = (i as i32) - 1;
            while j >= 0 {
                let prev = lines[j as usize].trim();
                if prev.starts_with("//") {
                    doc_lines.push(prev.trim_start_matches("//").trim());
                } else if prev.starts_with('*') && prev.ends_with('/') {
                    doc_lines.push(prev.trim_start_matches('*').trim().trim_end_matches('/').trim());
                } else if prev == "* /" {
                    j -= 1;
                    while j >= 0 {
                        let bl = lines[j as usize].trim();
                        if bl.starts_with("/**") {
                            doc_lines.push(bl.trim_start_matches("/**").trim());
                            break;
                        }
                        if bl.starts_with('*') {
                            doc_lines.push(bl.trim_start_matches('*').trim());
                        }
                        j -= 1;
                    }
                    break;
                } else if prev.is_empty() {
                    break;
                } else {
                    break;
                }
                j -= 1;
            }
            doc_lines.reverse();
            let doc = doc_lines.join("\n");

            let mut params = Vec::new();
            for line in &doc_lines {
                if let Some(p) = line.strip_prefix("@param ") {
                    let pname_end = p.find(|c: char| c == ' ' || c == '-').unwrap_or(p.len());
                    let pname = p[..pname_end].trim().to_string();
                    let rest = &p[pname_end..].trim_start_matches('-').trim();
                    if !pname.is_empty() {
                        params.push(UserParam { name: pname, doc: rest.to_string() });
                    }
                }
            }

            comps.push(UserComp { name, doc, params, line: i as u32 });
        }

        i += 1;
    }

    comps
}

fn infer_type_from_value(val: &str) -> Option<String> {
    crate::ts_types::infer_type_from_value(val).as_ref().map(print_type)
}

fn extract_user_vars(source: &str) -> Vec<UserVar> {
    fn var_from_line(trimmed: &str, line: &str, line_idx: usize) -> Option<UserVar> {
        let (after_kw, kind) =
            if trimmed.starts_with("let ") { (&trimmed[4..], "let") }
            else if trimmed.starts_with("const ") { (&trimmed[6..], "const") }
            else if trimmed.starts_with("var ") { (&trimmed[4..], "var") }
            else if let Some(rest) = trimmed.strip_prefix("for(let ") { (rest, "let") }
            else if let Some(rest) = trimmed.strip_prefix("for(const ") { (rest, "const") }
            else if let Some(rest) = trimmed.strip_prefix("for(var ") { (rest, "var") }
            else { return None };

        let name_start = after_kw.find(|c: char| !c.is_whitespace()).unwrap_or(0);
        let after_name_start = &after_kw[name_start..];
        let name_end = after_name_start.find(|c: char| !c.is_alphanumeric() && c != '_' && c != '$')
            .unwrap_or(after_name_start.len());
        let var_name = after_name_start[..name_end].to_string();
        if var_name.is_empty() { return None; }

        let rest = &after_name_start[name_end..].trim();

        let type_annotation = rest.strip_prefix(':').map(|r| {
            let end = r.find(|c: char| c == '=' || c == ';').unwrap_or(r.len());
            r[..end].trim().to_string()
        });

        let inferred = rest.strip_prefix(':').and_then(|r| {
            let after_type = r.find('=').map(|p| {
                let v = &r[p+1..];
                let semi = v.find(';').unwrap_or(v.len());
                &v[..semi]
            }).unwrap_or("");
            if after_type.trim().is_empty() { None }
            else { infer_type_from_value(after_type) }
        }).or_else(|| {
            if let Some(eq) = rest.find('=') {
                let v = &rest[eq+1..];
                let semi = v.find(';').unwrap_or(v.len());
                infer_type_from_value(&v[..semi])
            } else { None }
        });

        let display_type = type_annotation.or_else(|| inferred);

        let col_in_line = line.find(&var_name).unwrap_or(0);
        Some(UserVar {
            name: var_name,
            kind: kind.to_string(),
            type_annotation: display_type,
            line: line_idx as u32,
            col: col_in_line as u32,
        })
    }

    let mut vars = Vec::new();
    for (i, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(v) = var_from_line(trimmed, line, i) {
            vars.push(v);
        }
    }
    vars
}

fn parse_interface_members(body: &str) -> Vec<InterfaceMember> {
    let mut members = Vec::new();
    let body = body.trim();
    // Strip outer braces
    let inner = if body.starts_with('{') && body.ends_with('}') {
        &body[1..body.len()-1]
    } else { body };

    for line in inner.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed == "}" || trimmed == "{" { continue; }
        // Match "name: type" or "name?: type"
        let colon = match trimmed.find(':') {
            Some(c) => c,
            None => continue,
        };
        let name = trimmed[..colon].trim().trim_end_matches('?').to_string();
        if name.is_empty() { continue; }
        let rest = trimmed[colon+1..].trim();
        let type_end = rest.find(|c: char| c == ';' || c == ',').unwrap_or(rest.len());
        let type_ann = rest[..type_end].trim().to_string();
        members.push(InterfaceMember {
            name,
            type_annotation: if type_ann.is_empty() { None } else { Some(type_ann) },
        });
    }
    members
}

fn extract_user_interfaces(source: &str) -> Vec<UserInterface> {
    let mut interfaces = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if let Some(rest) = trimmed.strip_prefix("interface ") {
            let after = rest.trim();
            let name_end = after.find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(after.len());
            let name = after[..name_end].to_string();
            if !name.is_empty() {
                let start_line = i as u32;
                let col_in_line = lines[i].find("interface").unwrap_or(0);

                // Collect body lines (handles multi-line interfaces)
                let mut body_lines = Vec::new();
                let opens = trimmed.matches('{').count();
                let closes = trimmed.matches('}').count();
                let mut depth = opens as isize - closes as isize;
                body_lines.push(lines[i]);
                while depth > 0 && i + 1 < lines.len() {
                    i += 1;
                    depth += lines[i].matches('{').count() as isize;
                    depth -= lines[i].matches('}').count() as isize;
                    body_lines.push(lines[i]);
                }
                let body_text = body_lines.join("\n");
                let body_start = body_text.find('{').unwrap_or(0);
                let body = &body_text[body_start..];

                interfaces.push(UserInterface {
                    name,
                    members: parse_interface_members(body),
                    line: start_line,
                    col: col_in_line as u32,
                    end_line: i as u32,
                });
            }
        }
        i += 1;
    }
    interfaces
}

fn user_vars_dedup<'a>(vars: &'a [UserVar], name: &str) -> Option<&'a UserVar> {
    vars.iter().rev().find(|v| v.name == name)
}

fn user_interfaces_dedup<'a>(interfaces: &'a [UserInterface], name: &str) -> Option<&'a UserInterface> {
    interfaces.iter().rev().find(|v| v.name == name)
}

fn extract_labels(source: &str) -> Vec<String> {
    let mut labels = Vec::new();
    for line in source.lines() {
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '<' {
                let mut label = String::new();
                let mut valid = true;
                while let Some(&next_c) = chars.peek() {
                    if next_c == '>' {
                        chars.next();
                        break;
                    } else if next_c.is_alphanumeric() || next_c == '_' || next_c == '-' {
                        label.push(next_c);
                        chars.next();
                    } else {
                        valid = false;
                        break;
                    }
                }
                if valid && !label.is_empty() {
                    labels.push(label);
                }
            }
        }
    }
    labels
}

// ── LSP Backend ──

struct Backend {
    client: Client,
    docs: Mutex<HashMap<Url, String>>,
    user_comps: Mutex<HashMap<Url, Vec<UserComp>>>,
    user_vars: Mutex<HashMap<Url, Vec<UserVar>>>,
    user_interfaces: Mutex<HashMap<Url, Vec<UserInterface>>>,
    labels: Mutex<HashMap<Url, Vec<String>>>,
}

fn safe_column(line: &str, col: u32) -> usize {
    (col as usize).min(line.len())
}

fn component_completions() -> Vec<CompletionItem> {
    all_component_names()
        .into_iter()
        .map(|name| {
            let spec = find_spec(name);
            CompletionItem {
                label: format!("#{}", name),
                detail: spec.map(|s| s.category.to_string()),
                documentation: spec.map(|s| {
                    Documentation::MarkupContent(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value: format_doc(s),
                    })
                }),
                kind: Some(CompletionItemKind::FUNCTION),
                ..Default::default()
            }
        })
        .collect()
}

fn format_doc(spec: &ComponentSpec) -> String {
    let mut md = String::new();
    md.push_str(&format!("**#{}** — {} ({})", spec.name, spec.category, spec.doc.lines().next().unwrap_or("")));
    md.push_str("\n\n");

    let body: Vec<&str> = spec.doc.lines().skip(1).collect();
    if !body.iter().all(|l| l.trim().is_empty()) {
        md.push_str(&body.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" "));
        md.push_str("\n\n");
    }

    md.push_str("**Properties:**\n");
    for p in spec.props {
        let default = p.default_expr.map(|d| format!(" (default {})", d)).unwrap_or_default();
        md.push_str(&format!("- `{}` ({:?}){} — {}", p.name, p.prop_type, default, p.doc));
        md.push('\n');
    }

    md
}

fn format_user_comp_doc(comp: &UserComp) -> String {
    let mut md = String::new();
    md.push_str(&format!("**{}** — user component\n\n", comp.name));
    if !comp.doc.is_empty() {
        md.push_str(&comp.doc);
        md.push_str("\n\n");
    }
    if !comp.params.is_empty() {
        md.push_str("**Parameters:**\n");
        for p in &comp.params {
            md.push_str(&format!("- `{}` — {}", p.name, if p.doc.is_empty() { "no description" } else { &p.doc }));
            md.push('\n');
        }
    }
    md
}

fn make_diagnostics(text: &str, user_comps: &[UserComp], import_names: &[String]) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut known_names: Vec<&str> = all_component_names();

    for (line_idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.is_empty() {
            continue;
        }

        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '/' && i + 1 < chars.len() && chars[i + 1] == '/' { break; }
            match chars[i] {
                '"' => { i += 1; while i < chars.len() && chars[i] != '"' { i += 1; } i += 1; }
                '\'' => { i += 1; while i < chars.len() && chars[i] != '\'' { i += 1; } i += 1; }
                '[' => { i += 1; while i < chars.len() && chars[i] != ']' { i += 1; } i += 1; }
                '#' => {
                    let col = i;
                    i += 1;
                    let start = i;
                    while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '$') { i += 1; }
                    let name: String = chars[start..i].iter().collect();
                    let in_content = line[..col.min(line.len())].contains('[')
                        && !line[..col.min(line.len())].contains(']');
                    let known = known_names.contains(&name.as_str())
                        || name == "set" || name == "scoped"
                        || user_comps.iter().any(|u| u.name == name)
                        || import_names.iter().any(|i| i == &name);
                    if !name.is_empty() && !in_content && !known {
                        diags.push(Diagnostic {
                            range: Range {
                                start: Position { line: line_idx as u32, character: col as u32 },
                                end: Position { line: line_idx as u32, character: (col + 1 + name.len()) as u32 },
                            },
                            severity: Some(DiagnosticSeverity::WARNING),
                            message: format!("Unknown component `{}`", name),
                            ..Default::default()
                        });
                    }
                }
                _ => { i += 1; }
            }
        }
    }

    diags
}

// ── Token helpers ──

/// Extract the full `#name` token spanning the cursor position.
/// Returns `(hash_pos, name)` where `name` is the component name (without `#`).
fn find_token_at(line: &str, col: usize) -> Option<(usize, &str)> {
    let chars: Vec<char> = line.chars().collect();
    let col = col.min(chars.len());
    if col == 0 { return None; }

    let cursor = col;

    // Walk backward to find `#` — but only if the cursor is within or at the end
    // of an identifier token. If there are non-identifier chars between
    // hash_pos and cursor, the cursor is NOT on the `#name` token.
    let hash_pos = (0..cursor).rev().find(|&i| chars[i] == '#')?;

    // Find end of the identifier that starts after `#`
    let end = (hash_pos + 1..chars.len())
        .find(|&i| !chars[i].is_alphanumeric() && chars[i] != '_' && chars[i] != '$')
        .unwrap_or(chars.len());

    if end <= hash_pos + 1 { return None; }
    // Cursor must be within or at the end of the `#name` token
    if cursor > end { return None; }

    let name: &str = &line[hash_pos + 1..end];
    Some((hash_pos, name))
}

/// Extract a plain (non-`#`) identifier spanning the cursor position.
fn find_identifier_at(line: &str, col: usize) -> Option<(usize, &str)> {
    let chars: Vec<char> = line.chars().collect();
    let col = col.min(chars.len());
    if col == 0 { return None; }

    let cursor = col;
    if cursor >= chars.len() { return None; }

    // Don't match if the char under cursor is `#`
    if chars[cursor] == '#' { return None; }

    // Check the char under cursor is actually part of an identifier
    if !chars[cursor].is_alphanumeric() && chars[cursor] != '_' && chars[cursor] != '$' {
        return None;
    }

    // Walk backward to find start of identifier
    let start = (0..cursor).rev()
        .find(|&i| !chars[i].is_alphanumeric() && chars[i] != '_' && chars[i] != '$')
        .map(|i| i + 1)
        .unwrap_or(0);

    // Walk forward to find end
    let end = (start..chars.len())
        .find(|&i| !chars[i].is_alphanumeric() && chars[i] != '_' && chars[i] != '$')
        .unwrap_or(chars.len());

    if end <= start { return None; }
    let name = &line[start..end];
    if name.is_empty() { return None; }
    Some((start, name))
}

fn find_component_at(line: &str, col: usize) -> Option<(&'static ComponentSpec, usize, &str)> {
    let (hash_pos, name) = find_token_at(line, col)?;
    let spec = find_spec(name)?;
    Some((spec, hash_pos, name))
}

fn find_component_context(text: &str, pos: Position) -> Option<(&'static ComponentSpec, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let current_line = pos.line as usize;
    if current_line >= lines.len() { return None; }

    let mut depth = 0;
    let mut line_idx = current_line;
    let mut col_idx = safe_column(lines[current_line], pos.character);

    loop {
        let line = lines[line_idx];
        let chars: Vec<char> = line.chars().collect();
        
        while col_idx > 0 {
            col_idx -= 1;
            match chars[col_idx] {
                ')' => depth += 1,
                '(' => {
                    if depth > 0 {
                        depth -= 1;
                    } else {
                        // Found unmatched open parenthesis!
                        let mut start_idx = col_idx;
                        while start_idx > 0 && (chars[start_idx - 1].is_alphanumeric() || chars[start_idx - 1] == '_' || chars[start_idx - 1] == '$') {
                            start_idx -= 1;
                        }
                        
                        let name: String = chars[start_idx..col_idx].iter().collect();
                        if let Some(spec) = find_spec(&name) {
                            let mut check_idx = start_idx;
                            while check_idx > 0 && chars[check_idx - 1].is_whitespace() { check_idx -= 1; }
                            
                            let valid = if check_idx > 0 && chars[check_idx - 1] == '#' {
                                true
                            } else {
                                let mut word_start = check_idx;
                                while word_start > 0 && chars[word_start - 1].is_alphabetic() { word_start -= 1; }
                                let prev_word: String = chars[word_start..check_idx].iter().collect();
                                if prev_word == "set" || prev_word == "scoped" {
                                    word_start > 0 && chars[word_start - 1] == '#'
                                } else {
                                    false
                                }
                            };
                            
                            if valid {
                                return Some((spec, name));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        
        if line_idx == 0 {
            break;
        }
        line_idx -= 1;
        col_idx = lines[line_idx].chars().count();
    }
    None
}

/// Look backwards from the cursor to find the nearest variable declaration
/// whose type annotation matches an interface name. Strips `[]` suffix for array types.
/// Returns the interface name if found.
fn find_interface_context(text: &str, pos: Position, user_interfaces: &[UserInterface]) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let current_line = pos.line as usize;

    let iface_names: Vec<&str> = user_interfaces.iter().map(|i| i.name.as_str()).collect();

    let start = if current_line > 10 { current_line - 10 } else { 0 };
    for i in (start..=current_line).rev() {
        let trimmed = lines[i].trim();
        if let Some(after_let) = trimmed.strip_prefix("let ") {
            if let Some(colon_pos) = after_let.find(':') {
                let type_part = after_let[colon_pos + 1..].trim();
                let type_only = type_part.split(|c| c == '=' || c == ';').next().unwrap_or("").trim();
                let base_type = type_only.strip_suffix("[]").unwrap_or(type_only).trim();
                if iface_names.contains(&base_type) {
                    return Some(base_type.to_string());
                }
            }
        }
    }
    None
}

fn builtin_dot_completions(obj_ident: &str) -> Vec<CompletionItem> {
    let props: Vec<(&str, &str, CompletionItemKind)> = match obj_ident {
        "JSON" => vec![
            ("stringify", "(value: any, replacer?: any, space?: number): string", CompletionItemKind::METHOD),
            ("parse", "(text: string, reviver?: (key: any, value: any) => any): any", CompletionItemKind::METHOD),
        ],
        "Math" => vec![
            ("abs", "(x: number): number", CompletionItemKind::METHOD),
            ("ceil", "(x: number): number", CompletionItemKind::METHOD),
            ("floor", "(x: number): number", CompletionItemKind::METHOD),
            ("round", "(x: number): number", CompletionItemKind::METHOD),
            ("max", "(...values: number[]): number", CompletionItemKind::METHOD),
            ("min", "(...values: number[]): number", CompletionItemKind::METHOD),
            ("pow", "(base: number, exponent: number): number", CompletionItemKind::METHOD),
            ("sqrt", "(x: number): number", CompletionItemKind::METHOD),
            ("random", "(): number", CompletionItemKind::METHOD),
            ("sin", "(x: number): number", CompletionItemKind::METHOD),
            ("cos", "(x: number): number", CompletionItemKind::METHOD),
            ("tan", "(x: number): number", CompletionItemKind::METHOD),
            ("PI", "3.14159...", CompletionItemKind::CONSTANT),
            ("E", "2.71828...", CompletionItemKind::CONSTANT),
            ("LN2", "0.693...", CompletionItemKind::CONSTANT),
            ("LN10", "2.302...", CompletionItemKind::CONSTANT),
            ("LOG2E", "1.442...", CompletionItemKind::CONSTANT),
            ("LOG10E", "0.434...", CompletionItemKind::CONSTANT),
            ("SQRT1_2", "0.707...", CompletionItemKind::CONSTANT),
            ("SQRT2", "1.414...", CompletionItemKind::CONSTANT),
            ("exp", "(x: number): number", CompletionItemKind::METHOD),
            ("log", "(x: number): number", CompletionItemKind::METHOD),
            ("sign", "(x: number): -1 | 0 | 1", CompletionItemKind::METHOD),
            ("trunc", "(x: number): number", CompletionItemKind::METHOD),
            ("clz32", "(x: number): number", CompletionItemKind::METHOD),
            ("imul", "(a: number, b: number): number", CompletionItemKind::METHOD),
            ("fround", "(x: number): number", CompletionItemKind::METHOD),
            ("hypot", "(...values: number[]): number", CompletionItemKind::METHOD),
            ("atan2", "(y: number, x: number): number", CompletionItemKind::METHOD),
            ("asin", "(x: number): number", CompletionItemKind::METHOD),
            ("acos", "(x: number): number", CompletionItemKind::METHOD),
            ("asinh", "(x: number): number", CompletionItemKind::METHOD),
            ("acosh", "(x: number): number", CompletionItemKind::METHOD),
            ("atanh", "(x: number): number", CompletionItemKind::METHOD),
            ("sinh", "(x: number): number", CompletionItemKind::METHOD),
            ("cosh", "(x: number): number", CompletionItemKind::METHOD),
            ("tanh", "(x: number): number", CompletionItemKind::METHOD),
            ("cbrt", "(x: number): number", CompletionItemKind::METHOD),
            ("expm1", "(x: number): number", CompletionItemKind::METHOD),
            ("log1p", "(x: number): number", CompletionItemKind::METHOD),
            ("log10", "(x: number): number", CompletionItemKind::METHOD),
            ("log2", "(x: number): number", CompletionItemKind::METHOD),
        ],
        "console" => vec![
            ("log", "(message?: any, ...optionalParams: any[]): void", CompletionItemKind::METHOD),
            ("warn", "(message?: any, ...optionalParams: any[]): void", CompletionItemKind::METHOD),
            ("error", "(message?: any, ...optionalParams: any[]): void", CompletionItemKind::METHOD),
            ("info", "(message?: any, ...optionalParams: any[]): void", CompletionItemKind::METHOD),
            ("debug", "(message?: any, ...optionalParams: any[]): void", CompletionItemKind::METHOD),
            ("table", "(tabularData?: any, properties?: string[]): void", CompletionItemKind::METHOD),
            ("trace", "(message?: any, ...optionalParams: any[]): void", CompletionItemKind::METHOD),
            ("dir", "(item?: any, options?: any): void", CompletionItemKind::METHOD),
            ("time", "(label?: string): void", CompletionItemKind::METHOD),
            ("timeEnd", "(label?: string): void", CompletionItemKind::METHOD),
            ("group", "(...label: any[]): void", CompletionItemKind::METHOD),
            ("groupEnd", "(): void", CompletionItemKind::METHOD),
            ("assert", "(condition: boolean, ...data: any[]): void", CompletionItemKind::METHOD),
            ("clear", "(): void", CompletionItemKind::METHOD),
            ("count", "(label?: string): void", CompletionItemKind::METHOD),
        ],
        "Array" => vec![
            ("from", "<T>(iterable: Iterable<T> | ArrayLike<T>): T[]", CompletionItemKind::METHOD),
            ("of", "<T>(...items: T[]): T[]", CompletionItemKind::METHOD),
            ("isArray", "(arg: any): boolean", CompletionItemKind::METHOD),
        ],
        "Object" => vec![
            ("keys", "(o: any): string[]", CompletionItemKind::METHOD),
            ("values", "<T>(o: { [s: string]: T } | ArrayLike<T>): T[]", CompletionItemKind::METHOD),
            ("entries", "<T>(o: { [s: string]: T } | ArrayLike<T>): [string, T][]", CompletionItemKind::METHOD),
            ("assign", "<T, U>(target: T, source: U): T & U", CompletionItemKind::METHOD),
            ("freeze", "<T>(o: T): Readonly<T>", CompletionItemKind::METHOD),
            ("seal", "<T>(o: T): T", CompletionItemKind::METHOD),
            ("create", "<T>(o: T | null, properties?: any): any", CompletionItemKind::METHOD),
            ("fromEntries", "<T>(entries: Iterable<readonly [PropertyKey, T]>): { [k: string]: T }", CompletionItemKind::METHOD),
            ("hasOwn", "(o: any, key: PropertyKey): boolean", CompletionItemKind::METHOD),
            ("getPrototypeOf", "(o: any): any", CompletionItemKind::METHOD),
            ("setPrototypeOf", "(o: any, proto: any): any", CompletionItemKind::METHOD),
            ("defineProperty", "(o: any, p: PropertyKey, attributes: PropertyDescriptor): any", CompletionItemKind::METHOD),
            ("defineProperties", "(o: any, properties: PropertyDescriptorMap): any", CompletionItemKind::METHOD),
        ],
        "String" => vec![
            ("fromCharCode", "(...codes: number[]): string", CompletionItemKind::METHOD),
            ("fromCodePoint", "(...codePoints: number[]): string", CompletionItemKind::METHOD),
            ("raw", "(template: TemplateStringsArray, ...substitutions: any[]): string", CompletionItemKind::METHOD),
        ],
        "Number" => vec![
            ("isNaN", "(value: any): boolean", CompletionItemKind::METHOD),
            ("isFinite", "(value: any): boolean", CompletionItemKind::METHOD),
            ("isInteger", "(value: any): boolean", CompletionItemKind::METHOD),
            ("isSafeInteger", "(value: any): boolean", CompletionItemKind::METHOD),
            ("parseInt", "(string: string, radix?: number): number", CompletionItemKind::METHOD),
            ("parseFloat", "(string: string): number", CompletionItemKind::METHOD),
            ("EPSILON", "2.220446049250313e-16", CompletionItemKind::CONSTANT),
            ("MAX_VALUE", "1.7976931348623157e+308", CompletionItemKind::CONSTANT),
            ("MIN_VALUE", "5e-324", CompletionItemKind::CONSTANT),
            ("MAX_SAFE_INTEGER", "9007199254740991", CompletionItemKind::CONSTANT),
            ("MIN_SAFE_INTEGER", "-9007199254740991", CompletionItemKind::CONSTANT),
            ("POSITIVE_INFINITY", "Infinity", CompletionItemKind::CONSTANT),
            ("NEGATIVE_INFINITY", "-Infinity", CompletionItemKind::CONSTANT),
            ("NaN", "NaN", CompletionItemKind::CONSTANT),
        ],
        "Boolean" => vec![],
        "Date" => vec![
            ("now", "(): number", CompletionItemKind::METHOD),
            ("parse", "(s: string): number", CompletionItemKind::METHOD),
            ("UTC", "(year: number, month: number, day?: number, hour?: number, min?: number, sec?: number, ms?: number): number", CompletionItemKind::METHOD),
        ],
        "RegExp" => vec![
            ("$1", "", CompletionItemKind::CONSTANT),
            ("$2", "", CompletionItemKind::CONSTANT),
            ("$3", "", CompletionItemKind::CONSTANT),
            ("$4", "", CompletionItemKind::CONSTANT),
            ("$5", "", CompletionItemKind::CONSTANT),
            ("$6", "", CompletionItemKind::CONSTANT),
            ("$7", "", CompletionItemKind::CONSTANT),
            ("$8", "", CompletionItemKind::CONSTANT),
            ("$9", "", CompletionItemKind::CONSTANT),
            ("lastMatch", "", CompletionItemKind::CONSTANT),
            ("lastParen", "", CompletionItemKind::CONSTANT),
            ("leftContext", "", CompletionItemKind::CONSTANT),
            ("rightContext", "", CompletionItemKind::CONSTANT),
        ],
        _ => return vec![],
    };
    props.iter().map(|(name, detail, kind)| CompletionItem {
        label: name.to_string(),
        detail: Some(detail.to_string()),
        kind: Some(*kind),
        ..Default::default()
    }).collect()
}

fn dot_completions(before: &str, user_vars: &[UserVar], user_interfaces: &[UserInterface]) -> Vec<CompletionItem> {
    let dot_pos = match before.rfind('.') {
        Some(p) => p,
        None => return vec![],
    };
    let obj_name = before[..dot_pos].trim();
    let obj_ident = obj_name.split(|c: char| c == ' ' || c == '\t' || c == '(' || c == ')')
        .last().unwrap_or("").trim();
    if obj_ident.is_empty() { return vec![]; }
    // Must be a valid JS identifier (starts with letter, _, or $)
    if !obj_ident.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '$') {
        return vec![];
    }

    let mut items: Vec<CompletionItem> = vec![];

    // Array method completions
    if let Some(v) = user_vars_dedup(user_vars, obj_ident) {
        if let Some(ref ann) = v.type_annotation {
            let is_array = ann.ends_with("[]");
            let is_number = ann == "number";
            let is_string = ann == "string";
            let is_boolean = ann == "boolean";

            if is_array {
                let methods = vec![
                    ("map", "<U>(callbackfn: (value: any, index: number, array: any[]) => U): U[]"),
                    ("filter", "(predicate: (value: any, index: number, array: any[]) => boolean): any[]"),
                    ("forEach", "(callbackfn: (value: any, index: number, array: any[]) => void): void"),
                    ("find", "(predicate: (value: any, index: number, obj: any[]) => boolean): any | undefined"),
                    ("findIndex", "(predicate: (value: any, index: number, obj: any[]) => boolean): number"),
                    ("some", "(predicate: (value: any, index: number, array: any[]) => boolean): boolean"),
                    ("every", "(predicate: (value: any, index: number, array: any[]) => boolean): boolean"),
                    ("includes", "(searchElement: any, fromIndex?: number): boolean"),
                    ("indexOf", "(searchElement: any, fromIndex?: number): number"),
                    ("push", "(...items: any[]): number"),
                    ("pop", "(): any | undefined"),
                    ("shift", "(): any | undefined"),
                    ("unshift", "(...items: any[]): number"),
                    ("slice", "(start?: number, end?: number): any[]"),
                    ("splice", "(start: number, deleteCount?: number, ...items: any[]): any[]"),
                    ("concat", "(...items: any[][]): any[]"),
                    ("join", "(separator?: string): string"),
                    ("reverse", "(): any[]"),
                    ("sort", "(compareFn?: (a: any, b: any) => number): any[]"),
                    ("reduce", "(callbackfn: (previousValue: any, currentValue: any, currentIndex: number, array: any[]) => any, initialValue?: any): any"),
                    ("reduceRight", "(callbackfn: (previousValue: any, currentValue: any, currentIndex: number, array: any[]) => any, initialValue?: any): any"),
                    ("flat", "(depth?: number): any[]"),
                    ("flatMap", "<U>(callback: (value: any, index: number, array: any[]) => U[] | U): U[]"),
                    ("fill", "(value: any, start?: number, end?: number): any[]"),
                    ("entries", "(): IterableIterator<[number, any]>"),
                    ("keys", "(): IterableIterator<number>"),
                    ("values", "(): IterableIterator<any>"),
                ];
                for (name, sig) in methods {
                    items.push(CompletionItem {
                        label: name.to_string(),
                        detail: Some(sig.to_string()),
                        kind: Some(CompletionItemKind::METHOD),
                        ..Default::default()
                    });
                }
            }

            if is_number {
                let methods = vec![
                    ("toFixed", "(digits?: number): string"),
                    ("toExponential", "(fractionDigits?: number): string"),
                    ("toPrecision", "(precision?: number): string"),
                    ("toString", "(radix?: number): string"),
                    ("toLocaleString", "(locales?: string, options?: any): string"),
                    ("valueOf", "(): number"),
                    ("toLocaleString", "(locales?: string, options?: any): string"),
                ];
                for (name, sig) in methods {
                    items.push(CompletionItem {
                        label: name.to_string(),
                        detail: Some(sig.to_string()),
                        kind: Some(CompletionItemKind::METHOD),
                        ..Default::default()
                    });
                }
            }

            if is_string {
                let methods = vec![
                    ("toString", "(): string"),
                    ("valueOf", "(): string"),
                    ("charAt", "(index: number): string"),
                    ("charCodeAt", "(index: number): number"),
                    ("concat", "(...strings: string[]): string"),
                    ("includes", "(searchString: string, position?: number): boolean"),
                    ("indexOf", "(searchString: string, position?: number): number"),
                    ("lastIndexOf", "(searchString: string, position?: number): number"),
                    ("match", "(regexp: RegExp): RegExpMatchArray | null"),
                    ("replace", "(searchValue: string | RegExp, replaceValue: string): string"),
                    ("search", "(regexp: RegExp): number"),
                    ("slice", "(start?: number, end?: number): string"),
                    ("split", "(separator: string | RegExp, limit?: number): string[]"),
                    ("substring", "(start: number, end?: number): string"),
                    ("toLowerCase", "(): string"),
                    ("toUpperCase", "(): string"),
                    ("trim", "(): string"),
                    ("trimStart", "(): string"),
                    ("trimEnd", "(): string"),
                    ("padStart", "(targetLength: number, padString?: string): string"),
                    ("padEnd", "(targetLength: number, padString?: string): string"),
                    ("startsWith", "(searchString: string, position?: number): boolean"),
                    ("endsWith", "(searchString: string, position?: number): boolean"),
                    ("repeat", "(count: number): string"),
                    ("replaceAll", "(searchValue: string | RegExp, replaceValue: string): string"),
                ];
                for (name, sig) in methods {
                    items.push(CompletionItem {
                        label: name.to_string(),
                        detail: Some(sig.to_string()),
                        kind: Some(CompletionItemKind::METHOD),
                        ..Default::default()
                    });
                }
            }
        }
    }

    // Interface member completions via dot
    if let Some(iface) = user_interfaces_dedup(user_interfaces, obj_ident) {
        for m in &iface.members {
            let ann = m.type_annotation.as_deref().unwrap_or("any");
            items.push(CompletionItem {
                label: m.name.clone(),
                detail: Some(format!("{}: {}", m.name, ann)),
                kind: Some(CompletionItemKind::PROPERTY),
                ..Default::default()
            });
        }
    }

    // Built-in global property completions
    if items.is_empty() {
        items = builtin_dot_completions(obj_ident);
    }

    items
}

/// Determine if the cursor is inside a math expression ($ ... $ or $$ ... $$)
fn is_in_math_expr(line: &str, col: usize) -> bool {
    let before = &line[..col.min(line.len())];
    let after = &line[col.min(line.len())..];
    // Check for $ ... $ pattern
    let dollar_before = before.rfind('$');
    let dollar_after = after.find('$');
    match (dollar_before, dollar_after) {
        (Some(_), Some(_)) => true,
        _ => false,
    }
}

fn math_symbol_completions() -> Vec<CompletionItem> {
    let symbols = vec![
        // Greek lowercase
        ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"),
        ("epsilon", "ε"), ("zeta", "ζ"), ("eta", "η"), ("theta", "θ"),
        ("iota", "ι"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"),
        ("nu", "ν"), ("xi", "ξ"), ("omicron", "ο"), ("pi", "π"),
        ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"), ("upsilon", "υ"),
        ("phi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"),
        // Greek uppercase
        ("Alpha", "Α"), ("Beta", "Β"), ("Gamma", "Γ"), ("Delta", "Δ"),
        ("Epsilon", "Ε"), ("Zeta", "Ζ"), ("Eta", "Η"), ("Theta", "Θ"),
        ("Iota", "Ι"), ("Kappa", "Κ"), ("Lambda", "Λ"), ("Mu", "Μ"),
        ("Nu", "Ν"), ("Xi", "Ξ"), ("Omicron", "Ο"), ("Pi", "Π"),
        ("Rho", "Ρ"), ("Sigma", "Σ"), ("Tau", "Τ"), ("Upsilon", "Υ"),
        ("Phi", "Φ"), ("Chi", "Χ"), ("Psi", "Ψ"), ("Omega", "Ω"),
        // Functions
        ("sqrt", "√()"), ("sum", "∑"), ("prod", "∏"), ("integral", "∫"),
        ("lim", "lim"), ("log", "log"), ("ln", "ln"),
        ("sin", "sin"), ("cos", "cos"), ("tan", "tan"),
        ("arcsin", "arcsin"), ("arccos", "arccos"), ("arctan", "arctan"),
        // Symbols
        ("infinity", "∞"), ("emptyset", "∅"), ("union", "∪"), ("intersect", "∩"),
        ("subset", "⊂"), ("supset", "⊃"), ("subseteq", "⊆"), ("supseteq", "⊇"),
        ("not", "¬"), ("and", "∧"), ("or", "∨"), ("forall", "∀"), ("exists", "∃"),
        ("nabla", "∇"), ("partial", "∂"), ("pi", "π"),
        // Relations
        ("->", "→"), ("=>", "⇒"), ("<->", "↔"), ("<=>", "⇔"),
        ("mapsto", "↦"), ("rightarrow", "→"), ("leftarrow", "←"),
        // Comparisons
        ("==", "="), ("!=", "≠"), ("<=", "≤"), (">=", "≥"),
        // Sub/superscript helpers
        ("_", "₍₎"), ("^", "⁽⁾"),
    ];

    symbols.into_iter().map(|(name, detail)| CompletionItem {
        label: name.to_string(),
        detail: Some(detail.to_string()),
        kind: Some(CompletionItemKind::SNIPPET),
        ..Default::default()
    }).collect()
}

fn make_completions(text: &str, pos: Position, user_comps: &[UserComp],
                    user_vars: &[UserVar], user_interfaces: &[UserInterface], labels: &[String]) -> Vec<CompletionItem> {
    let line = text.lines().nth(pos.line as usize).unwrap_or("");
    let col = safe_column(line, pos.character);
    let before = &line[..col];

    // Check for `@label.` completion
    if before.contains('.') {
        if let Some(dot_pos) = before.rfind('.') {
            let after_dot = &before[dot_pos + 1..];
            if after_dot.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                let obj_name = before[..dot_pos].trim();
                if let Some(at_pos) = obj_name.rfind('@') {
                    let label_ref = &obj_name[at_pos + 1..];
                    if label_ref.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                        let mut items = vec![];
                        let anchors = vec![
                            "north", "south", "east", "west", "center",
                            "northEast", "northWest", "southEast", "southWest",
                            "x", "y", "width", "height",
                        ];
                        for a in anchors {
                            items.push(CompletionItem {
                                label: a.to_string(),
                                detail: Some("Anchor property".to_string()),
                                kind: Some(CompletionItemKind::PROPERTY),
                                ..Default::default()
                            });
                        }
                        return items;
                    }
                }
            }
        }
    }

    // Check for `@` label completions
    if let Some(at_pos) = before.rfind('@') {
        let after_at = &before[at_pos + 1..];
        // Ensure no spaces or dots between @ and cursor
        if !after_at.contains(|c: char| c.is_whitespace() || c == '.') {
            let mut items = vec![];
            for label in labels {
                items.push(CompletionItem {
                    label: label.to_string(),
                    detail: Some("Reference label".to_string()),
                    kind: Some(CompletionItemKind::VARIABLE),
                    ..Default::default()
                });
            }
            return items;
        }
    }

    // Dot completions — return ONLY the filtered list (no global items)
    if before.contains('.') {
        if let Some(dot_pos) = before.rfind('.') {
            if dot_pos > 0 {
                let c = before.as_bytes()[dot_pos - 1];
                if c.is_ascii_alphanumeric() || c == b'_' || c == b'$' {
                    let dot_items = dot_completions(before, user_vars, user_interfaces);
                    if !dot_items.is_empty() {
                        return dot_items;
                    }
                }
            }
        }
    }

    // Interface member completions — when cursor is inside an object literal
    // typed with an interface type (e.g. `let bs: bankai[] = [{ }]`)
    // Return ONLY interface members, no global items
    if let Some(iface_name) = find_interface_context(text, pos, user_interfaces) {
        if let Some(iface) = user_interfaces_dedup(user_interfaces, &iface_name) {
            let mut members: Vec<CompletionItem> = iface.members.iter().map(|m| {
                let ann = m.type_annotation.as_deref().unwrap_or("any");
                CompletionItem {
                    label: m.name.clone(),
                    detail: Some(format!("{}: {}", m.name, ann)),
                    kind: Some(CompletionItemKind::PROPERTY),
                    ..Default::default()
                }
            }).collect();
            return members;
        }
    }

    // Math symbol completions — when cursor is inside $ ... $ or $$ ... $$
    if is_in_math_expr(line, col) {
        return math_symbol_completions();
    }

    let mut items = component_completions();

    // Standard JS/TS global objects
    let globals: Vec<(&str, &str, CompletionItemKind)> = vec![
        ("JSON", "JSON", CompletionItemKind::VARIABLE),
        ("Math", "Math", CompletionItemKind::VARIABLE),
        ("console", "console", CompletionItemKind::VARIABLE),
        ("Array", "ArrayConstructor", CompletionItemKind::CLASS),
        ("Object", "ObjectConstructor", CompletionItemKind::CLASS),
        ("String", "StringConstructor", CompletionItemKind::CLASS),
        ("Number", "NumberConstructor", CompletionItemKind::CLASS),
        ("Boolean", "BooleanConstructor", CompletionItemKind::CLASS),
        ("Date", "DateConstructor", CompletionItemKind::CLASS),
        ("RegExp", "RegExpConstructor", CompletionItemKind::CLASS),
        ("Map", "MapConstructor", CompletionItemKind::CLASS),
        ("Set", "SetConstructor", CompletionItemKind::CLASS),
        ("Promise", "PromiseConstructor", CompletionItemKind::CLASS),
        ("Error", "ErrorConstructor", CompletionItemKind::CLASS),
        ("parseInt", "(string: string, radix?: number): number", CompletionItemKind::FUNCTION),
        ("parseFloat", "(string: string): number", CompletionItemKind::FUNCTION),
        ("isNaN", "(value: number): boolean", CompletionItemKind::FUNCTION),
        ("isFinite", "(value: number): boolean", CompletionItemKind::FUNCTION),
        ("decodeURI", "(encodedURI: string): string", CompletionItemKind::FUNCTION),
        ("encodeURI", "(uri: string): string", CompletionItemKind::FUNCTION),
        ("decodeURIComponent", "(encodedURIComponent: string): string", CompletionItemKind::FUNCTION),
        ("encodeURIComponent", "(uriComponent: string): string", CompletionItemKind::FUNCTION),
    ];
    for (name, detail, kind) in globals {
        items.push(CompletionItem {
            label: name.to_string(),
            detail: Some(detail.to_string()),
            kind: Some(kind),
            ..Default::default()
        });
    }

    // Add user-defined components
    for uc in user_comps {
        items.push(CompletionItem {
            label: format!("#{}", uc.name),
            detail: Some("user component".into()),
            documentation: Some(Documentation::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: format_user_comp_doc(uc),
            })),
            kind: Some(CompletionItemKind::FUNCTION),
            ..Default::default()
        });
    }

    // Add variables and interfaces as expression completions
    for v in user_vars {
        let detail = v.type_annotation.as_ref()
            .map(|t| format!("{} {}: {}", v.kind, v.name, t))
            .unwrap_or_else(|| format!("{} {}", v.kind, v.name));
        items.push(CompletionItem {
            label: v.name.clone(),
            detail: Some(detail),
            kind: Some(CompletionItemKind::VARIABLE),
            ..Default::default()
        });
    }
    for iface in user_interfaces {
        items.push(CompletionItem {
            label: iface.name.clone(),
            detail: Some("interface".into()),
            kind: Some(CompletionItemKind::INTERFACE),
            ..Default::default()
        });
    }

    // Property completions within component calls
    if let Some((spec, _)) = find_component_context(text, pos) {
        let after_paren = before.split('(').last().unwrap_or("");
        
        let prop_partial = after_paren
            .split(|c: char| c == ' ' || c == '\t' || c == ',')
            .last()
            .unwrap_or("")
            .trim();

        let prop_items: Vec<CompletionItem> = spec.props
            .iter()
            .filter(|p| p.name.starts_with(prop_partial) || prop_partial.is_empty())
            .map(|p| CompletionItem {
                label: p.name.to_string(),
                detail: Some(format!("{:?}", p.prop_type)),
                documentation: Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: format!("**{}**\n\n{}", p.name, p.doc),
                })),
                kind: Some(CompletionItemKind::PROPERTY),
                ..Default::default()
            })
            .collect();

        if !prop_items.is_empty() { return prop_items; }
    }

    // Filter by partial name after #
    if before.contains('#') {
        let after_hash = &line[col.min(line.len())..];
        let partial = if after_hash.starts_with('#') {
            let rest = &after_hash[1..];
            let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_' && c != '$').unwrap_or(rest.len());
            &rest[..end]
        } else { "" };

        if !partial.is_empty() {
            // Also filter var/interface completions by prefix
            let partial_lower = partial.to_lowercase();
            let hash_label = format!("#{}", partial);
            items.retain(|i| {
                i.label.starts_with(&hash_label)
                    || (i.kind == Some(CompletionItemKind::VARIABLE)
                        || i.kind == Some(CompletionItemKind::INTERFACE))
                        && i.label.to_lowercase().starts_with(&partial_lower)
            });
        }
    }

    items
}

fn make_hover(text: &str, pos: Position, user_comps: &[UserComp],
              user_vars: &[UserVar], user_interfaces: &[UserInterface]) -> Option<Hover> {
    let line = text.lines().nth(pos.line as usize)?;
    let col = safe_column(line, pos.character);

    if let Some((start, name)) = find_identifier_at(line, col) {
        // 1. Component property key hover
        let after_word = &line[start + name.len()..];
        let is_key = after_word.trim_start().starts_with(':');
        if is_key {
            if let Some((spec, _)) = find_component_context(text, pos) {
                if let Some(prop) = spec.props.iter().find(|p| p.name == name) {
                    return Some(Hover {
                        contents: HoverContents::Markup(MarkupContent {
                            kind: MarkupKind::Markdown,
                            value: format!("**{}** (type: {:?})\n\n{}", prop.name, prop.prop_type, prop.doc),
                        }),
                        range: Some(Range {
                            start: Position { line: pos.line, character: start as u32 },
                            end: Position { line: pos.line, character: (start + name.len()) as u32 },
                        }),
                    });
                }
            }
        }

        // 2. Component name hover (preceded by #, #set, or #scoped)
        let before_word = line[..start].trim_end();
        let is_component_ref = before_word.ends_with('#') 
            || (before_word.ends_with("set") && before_word[..before_word.len()-3].trim_end().ends_with('#'))
            || (before_word.ends_with("scoped") && before_word[..before_word.len()-6].trim_end().ends_with('#'));
            
        if is_component_ref {
            if let Some(spec) = find_spec(name) {
                let hash_pos = (0..start).rev().find(|&i| line.chars().nth(i) == Some('#')).unwrap_or(start);
                return Some(Hover {
                    contents: HoverContents::Markup(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value: format_doc(spec),
                    }),
                    range: Some(Range {
                        start: Position { line: pos.line, character: hash_pos as u32 },
                        end: Position { line: pos.line, character: (start + name.len()) as u32 },
                    }),
                });
            }
            if let Some(uc) = user_comps.iter().find(|u| u.name == name) {
                let hash_pos = (0..start).rev().find(|&i| line.chars().nth(i) == Some('#')).unwrap_or(start);
                return Some(Hover {
                    contents: HoverContents::Markup(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value: format_user_comp_doc(uc),
                    }),
                    range: Some(Range {
                        start: Position { line: pos.line, character: hash_pos as u32 },
                        end: Position { line: pos.line, character: (start + name.len()) as u32 },
                    }),
                });
            }
        }
    }

    // Try component hover first
    if let Some((hash_pos, comp_name)) = find_token_at(line, col) {
        if let Some(spec) = find_spec(comp_name) {
            return Some(Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: format_doc(spec),
                }),
                range: Some(Range {
                    start: Position { line: pos.line, character: hash_pos as u32 },
                    end: Position { line: pos.line, character: (hash_pos + 1 + comp_name.len()) as u32 },
                }),
            });
        }

        if let Some(uc) = user_comps.iter().find(|u| u.name == comp_name) {
            return Some(Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: format_user_comp_doc(uc),
                }),
                range: Some(Range {
                    start: Position { line: pos.line, character: hash_pos as u32 },
                    end: Position { line: pos.line, character: (hash_pos + 1 + comp_name.len()) as u32 },
                }),
            });
        }
    }

    // Try variable/interface hover
    if let Some((start, name)) = find_identifier_at(line, col) {
        if let Some(v) = user_vars_dedup(user_vars, name) {
            let detail = v.type_annotation.as_ref()
                .map(|t| format!("{} {}: {}", v.kind, v.name, t))
                .unwrap_or_else(|| format!("{} {}", v.kind, v.name));
            return Some(Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: format!("```ts\n{}\n```", detail),
                }),
                range: Some(Range {
                    start: Position { line: pos.line, character: start as u32 },
                    end: Position { line: pos.line, character: (start + name.len()) as u32 },
                }),
            });
        }

        if let Some(iface) = user_interfaces_dedup(user_interfaces, name) {
            let mut md = String::new();
            if !iface.members.is_empty() {
                md.push_str("```ts\n");
                md.push_str(&format!("interface {} {{\n", iface.name));
                for m in &iface.members {
                    let ann = m.type_annotation.as_deref().unwrap_or("any");
                    md.push_str(&format!("  {}: {};\n", m.name, ann));
                }
                md.push_str("}\n```");
            }
            return Some(Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: md,
                }),
                range: Some(Range {
                    start: Position { line: pos.line, character: start as u32 },
                    end: Position { line: pos.line, character: (start + name.len()) as u32 },
                }),
            });
        }

        // Interface member hover — check if identifier is a member of an enclosing interface
        let cursor_line = pos.line as u32;
        for iface in user_interfaces {
            if cursor_line >= iface.line && cursor_line <= iface.end_line {
                if let Some(member) = iface.members.iter().find(|m| m.name == name) {
                    let ann = member.type_annotation.as_deref().unwrap_or("any");
                    return Some(Hover {
                        contents: HoverContents::Markup(MarkupContent {
                            kind: MarkupKind::Markdown,
                            value: format!("```ts\n{}: {}\n```", name, ann),
                        }),
                        range: Some(Range {
                            start: Position { line: pos.line, character: start as u32 },
                            end: Position { line: pos.line, character: (start + name.len()) as u32 },
                        }),
                    });
                }
            }
        }
    }

    None
}

// ── LSP handlers ──

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec!["#".to_string(), "{".to_string(), ".".to_string()]),
                    ..Default::default()
                }),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                definition_provider: Some(OneOf::Left(true)),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "tvg-lsp".into(),
                version: Some("0.1.0".into()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "tvg LSP ready")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.text_document.text;
        self.docs.lock().unwrap().insert(uri.clone(), text.clone());
        let user_comps = extract_user_comps(&text);
        let user_vars = extract_user_vars(&text);
        let user_interfaces = extract_user_interfaces(&text);
        let import_names: Vec<String> = extract_imports(&text).into_iter().map(|i| i.name).collect();
        let labels = extract_labels(&text);
        self.user_comps.lock().unwrap().insert(uri.clone(), user_comps.clone());
        self.user_vars.lock().unwrap().insert(uri.clone(), user_vars);
        self.user_interfaces.lock().unwrap().insert(uri.clone(), user_interfaces);
        self.labels.lock().unwrap().insert(uri.clone(), labels);
        let diags = make_diagnostics(&text, &user_comps, &import_names);
        self.client.publish_diagnostics(uri, diags, None).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;
        if let Some(change) = params.content_changes.into_iter().last() {
            self.docs.lock().unwrap().insert(uri.clone(), change.text.clone());
            let text = self.docs.lock().unwrap().get(&uri).cloned().unwrap_or_default();
            let user_comps = extract_user_comps(&text);
            let user_vars = extract_user_vars(&text);
            let user_interfaces = extract_user_interfaces(&text);
            let import_names: Vec<String> = extract_imports(&text).into_iter().map(|i| i.name).collect();
            let labels = extract_labels(&text);
            self.user_comps.lock().unwrap().insert(uri.clone(), user_comps.clone());
            self.user_vars.lock().unwrap().insert(uri.clone(), user_vars);
            self.user_interfaces.lock().unwrap().insert(uri.clone(), user_interfaces);
            self.labels.lock().unwrap().insert(uri.clone(), labels);
            let diags = make_diagnostics(&text, &user_comps, &import_names);
            self.client.publish_diagnostics(uri, diags, None).await;
        }
    }

    async fn did_save(&self, params: DidSaveTextDocumentParams) {
        let text = self.docs.lock().unwrap().get(&params.text_document.uri).cloned().unwrap_or_default();
        let user_comps = self.user_comps.lock().unwrap().get(&params.text_document.uri).cloned().unwrap_or_default();
        let import_names: Vec<String> = extract_imports(&text).into_iter().map(|i| i.name).collect();
        let diags = make_diagnostics(&text, &user_comps, &import_names);
        self.client
            .publish_diagnostics(params.text_document.uri, diags, None)
            .await;
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri;
        let pos = params.text_document_position.position;
        let text = self.docs.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let user_comps = self.user_comps.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let user_vars = self.user_vars.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let user_interfaces = self.user_interfaces.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let labels = self.labels.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let items = make_completions(&text, pos, &user_comps, &user_vars, &user_interfaces, &labels);
        Ok(Some(CompletionResponse::Array(items)))
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let pos = params.text_document_position_params.position;
        let text = self.docs.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let user_comps = self.user_comps.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let user_vars = self.user_vars.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let user_interfaces = self.user_interfaces.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        Ok(make_hover(&text, pos, &user_comps, &user_vars, &user_interfaces))
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>> {
        let uri = params.text_document_position_params.text_document.uri;
        let pos = params.text_document_position_params.position;
        let text = self.docs.lock().unwrap().get(&uri).cloned().unwrap_or_default();
        let line = text.lines().nth(pos.line as usize).unwrap_or("");
        let col = safe_column(line, pos.character);

        // 1. Import path string in quotes
        if let Some(start) = line[..col].rfind('"') {
            if start + 1 <= line.len() {
                let after = &line[start + 1..];
                let end = after.find('"').unwrap_or(after.len());
                let import_path = &after[..end.min(after.len())];
                if !import_path.is_empty() && !import_path.starts_with('.') {
                    let root = std::path::Path::new(&uri.to_file_path().unwrap_or_default())
                        .parent()
                        .unwrap_or(std::path::Path::new("."))
                        .to_path_buf();
                    let resolved = root.join(import_path);
                    if resolved.exists() {
                        if let Ok(url) = Url::from_file_path(resolved) {
                            return Ok(Some(GotoDefinitionResponse::Scalar(Location {
                                uri: url,
                                range: Range {
                                    start: Position { line: 0, character: 0 },
                                    end: Position { line: 0, character: 0 },
                                },
                            })));
                        }
                    }
                }
            }
        }

        // 2. Component reference (#name)
        if let Some((hash_pos, comp_name)) = find_token_at(line, col) {
            // Builtin — jump to doc location in this file (or just stay)
            if find_spec(comp_name).is_some() {
                return Ok(Some(GotoDefinitionResponse::Scalar(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: Position { line: pos.line, character: hash_pos as u32 },
                        end: Position { line: pos.line, character: (hash_pos + 1 + comp_name.len()) as u32 },
                    },
                })));
            }

            // User-defined component
            let user_comps = self.user_comps.lock().unwrap().get(&uri).cloned().unwrap_or_default();
            if let Some(uc) = user_comps.iter().find(|u| u.name == comp_name) {
                return Ok(Some(GotoDefinitionResponse::Scalar(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: Position { line: uc.line, character: 0 },
                        end: Position { line: uc.line, character: 0 },
                    },
                })));
            }
        }

        // 3. Plain identifier — variable or interface
        if let Some((_start, name)) = find_identifier_at(line, col) {
            let user_vars = self.user_vars.lock().unwrap().get(&uri).cloned().unwrap_or_default();
            if let Some(v) = user_vars_dedup(&user_vars, name) {
                return Ok(Some(GotoDefinitionResponse::Scalar(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: Position { line: v.line, character: v.col },
                        end: Position { line: v.line, character: v.col + v.name.len() as u32 },
                    },
                })));
            }

            let user_interfaces = self.user_interfaces.lock().unwrap().get(&uri).cloned().unwrap_or_default();
            if let Some(iface) = user_interfaces_dedup(&user_interfaces, name) {
                return Ok(Some(GotoDefinitionResponse::Scalar(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: Position { line: iface.line, character: iface.col },
                        end: Position { line: iface.line, character: iface.col + iface.name.len() as u32 },
                    },
                })));
            }
        }

        Ok(None)
    }
}

pub async fn run() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, messages) = LspService::build(|client| Backend {
        client,
        docs: Mutex::new(HashMap::new()),
        user_comps: Mutex::new(HashMap::new()),
        user_vars: Mutex::new(HashMap::new()),
        user_interfaces: Mutex::new(HashMap::new()),
        labels: Mutex::new(HashMap::new()),
    })
    .finish();

    Server::new(stdin, stdout, messages).serve(service).await;
}
