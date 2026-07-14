use crate::ir::{
    ArrowArgs, ArrowStyle, LayoutArgs, LineArgs, SceneNode, StyleContext,
};
use crate::spec::SPECS;
use serde_json::Value;

pub type LowerFn = fn(&Value, Vec<SceneNode>, &StyleContext) -> SceneNode;

pub struct Builtin {
    pub name: &'static str,
    pub category: &'static str,
    pub lower: LowerFn,
}

fn get_str<'a>(args: &'a Value, key: &str, default: &'a str) -> &'a str {
    args.get(key).and_then(|v| v.as_str()).unwrap_or(default)
}

fn get_f64(args: &Value, key: &str, default: f64) -> f64 {
    args.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
}

fn get_opt_str(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(|v| v.as_str().map(|s| s.to_string()))
}

fn get_opt_f32(args: &Value, key: &str) -> Option<f32> {
    args.get(key).and_then(|v| v.as_f64().map(|f| f as f32))
}

fn extract_style_context(args: &Value) -> StyleContext {
    StyleContext {
        fill: get_opt_str(args, "fill"),
        stroke: get_opt_str(args, "stroke"),
        stroke_width: get_opt_f32(args, "strokeWidth").or_else(|| get_opt_f32(args, "stroke_width")),
        font_family: get_opt_str(args, "fontFamily").or_else(|| get_opt_str(args, "font_family")),
        font_size: get_opt_f32(args, "fontSize").or_else(|| get_opt_f32(args, "font_size")),
        font_weight: get_opt_str(args, "fontWeight").or_else(|| get_opt_str(args, "font_weight")),
        font_style: get_opt_str(args, "fontStyle").or_else(|| get_opt_str(args, "font_style")),
        text_anchor: get_opt_str(args, "textAnchor").or_else(|| get_opt_str(args, "text_anchor")),
        dominant_baseline: get_opt_str(args, "dominantBaseline").or_else(|| get_opt_str(args, "dominant_baseline")),
        dashed: get_opt_str(args, "dashed"),
        rx: get_opt_f32(args, "rx"),
        letter_spacing: get_opt_f32(args, "letterSpacing").or_else(|| get_opt_f32(args, "letter_spacing")),
    }
}

fn extract_layout_args(args: &Value) -> LayoutArgs {
    LayoutArgs {
        x: get_opt_f32(args, "x"),
        y: get_opt_f32(args, "y"),
        width: get_opt_f32(args, "width"),
        height: get_opt_f32(args, "height"),
        gap: get_opt_f32(args, "gap"),
        align: get_opt_str(args, "align"),
        mx: get_opt_f32(args, "mx"),
        my: get_opt_f32(args, "my"),
        right_of: get_opt_str(args, "rightOf").or_else(|| get_opt_str(args, "right_of")),
        left_of: get_opt_str(args, "leftOf").or_else(|| get_opt_str(args, "left_of")),
        y_align: None,
    }
}

fn pos_from_json(v: &Value) -> Option<(f32, f32)> {
    if let Some(arr) = v.as_array() {
        if arr.len() >= 2 {
            let x = arr[0].as_f64()? as f32;
            let y = arr[1].as_f64()? as f32;
            return Some((x, y));
        }
    }
    None
}

fn extract_line_args(args: &Value) -> LineArgs {
    let mut la = LineArgs {
        from: args.get("from").and_then(pos_from_json),
        to: args.get("to").and_then(pos_from_json),
        stroke: get_opt_str(args, "stroke"),
        stroke_width: get_opt_f32(args, "strokeWidth").or_else(|| get_opt_f32(args, "stroke_width")),
        dashed: get_opt_str(args, "dashed"),
        label: get_opt_str(args, "label"),
        raw_args: Some(args.clone()),
    };
    if la.from.is_none() || la.to.is_none() {
        if let Some(pos_arr) = args.get("__pos").and_then(|v| v.as_array()) {
            if pos_arr.len() >= 2 {
                if la.from.is_none() {
                    la.from = pos_from_json(&pos_arr[0]);
                }
                if la.to.is_none() {
                    la.to = pos_from_json(&pos_arr[1]);
                }
            }
        }
    }
    la
}

fn extract_arrow_args(args: &Value) -> ArrowArgs {
    let style = match get_str(args, "style", "normal") {
        "open" | "Open" => ArrowStyle::Open,
        _ => ArrowStyle::Normal,
    };
    let mut aa = ArrowArgs {
        from: args.get("from").and_then(pos_from_json),
        to: args.get("to").and_then(pos_from_json),
        stroke: get_opt_str(args, "stroke"),
        stroke_width: get_opt_f32(args, "strokeWidth").or_else(|| get_opt_f32(args, "stroke_width")),
        dashed: get_opt_str(args, "dashed"),
        route: get_opt_str(args, "route"),
        label: get_opt_str(args, "label"),
        style,
        raw_args: Some(args.clone()),
    };
    if aa.from.is_none() || aa.to.is_none() {
        if let Some(pos_arr) = args.get("__pos").and_then(|v| v.as_array()) {
            if pos_arr.len() >= 2 {
                if aa.from.is_none() {
                    aa.from = pos_from_json(&pos_arr[0]);
                }
                if aa.to.is_none() {
                    aa.to = pos_from_json(&pos_arr[1]);
                }
            }
        }
    }
    aa
}

fn render_typst_source(typst_src: &str) -> Result<String, String> {
    let tmp_dir = std::env::temp_dir().join("tvg_typst");
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("Failed to create temp dir: {}", e))?;

    let input_path = tmp_dir.join("input.typ");
    let output_path = tmp_dir.join("output.svg");

    let full_src = format!("#set page(width: auto, height: auto, margin: 0pt)\n{}", typst_src);
    std::fs::write(&input_path, &full_src).map_err(|e| format!("Failed to write .typ file: {}", e))?;

    let status = std::process::Command::new("typst")
        .arg("compile")
        .arg(&input_path)
        .arg(&output_path)
        .arg("--format")
        .arg("svg")
        .output()
        .map_err(|e| format!("Failed to run typst CLI: {}. Is `typst` installed?", e))?;

    if !status.status.success() {
        let stderr = String::from_utf8_lossy(&status.stderr);
        return Err(format!("typst compile error: {}", stderr));
    }

    let svg = std::fs::read_to_string(&output_path)
        .map_err(|e| format!("Failed to read typst output: {}", e))?;

    let _ = std::fs::remove_file(&input_path);
    let _ = std::fs::remove_file(&output_path);

    Ok(svg)
}

/// Extract the viewBox width/height from a Typst-generated SVG.
fn extract_viewbox(svg: &str) -> Option<(f32, f32)> {
    let marker = "viewBox=\"";
    let start = svg.find(marker)? + marker.len();
    let end = svg[start..].find('"')? + start;
    let values: Vec<f32> = svg[start..end]
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect();
    if values.len() >= 4 {
        Some((values[2], values[3]))
    } else {
        None
    }
}

pub fn get_registry() -> Vec<Builtin> {
    vec![
        Builtin {
            name: "rect",
            category: "Shape",
            lower: |args, children, ctx| {
                let fill = get_opt_str(args, "fill")
                    .or_else(|| ctx.fill.clone())
                    .unwrap_or_else(|| "none".into());
                let stroke = get_opt_str(args, "stroke")
                    .or_else(|| ctx.stroke.clone())
                    .unwrap_or_else(|| "black".into());
                let stroke_width = get_opt_f32(args, "strokeWidth")
                    .or_else(|| get_opt_f32(args, "stroke_width"))
                    .or(ctx.stroke_width)
                    .unwrap_or(1.0);
                let rx = get_opt_f32(args, "rx")
                    .or_else(|| get_opt_f32(args, "radius"))
                    .or(ctx.rx)
                    .unwrap_or(0.0);
                let dashed = get_opt_str(args, "dashed")
                    .or_else(|| ctx.dashed.clone());

                SceneNode::Rect {
                    x: get_f64(args, "x", 0.0) as f32,
                    y: get_f64(args, "y", 0.0) as f32,
                    width: get_f64(args, "width", 100.0) as f32,
                    height: get_f64(args, "height", 100.0) as f32,
                    fill,
                    stroke,
                    stroke_width,
                    rx,
                    dashed,
                    id: get_opt_str(args, "id"),
                    children,
                    raw_args: Some(args.clone()),
                }
            },
        },
        Builtin {
            name: "canvas",
            category: "Canvas",
            lower: |args, children, _ctx| {
                SceneNode::Canvas {
                    width: get_opt_f32(args, "width").unwrap_or(0.0),
                    height: get_opt_f32(args, "height").unwrap_or(0.0),
                    background: get_str(args, "background", "white").to_string(),
                    children,
                }
            },
        },
        Builtin {
            name: "text",
            category: "Shape",
            lower: |args, children, ctx| {
                let font_family = get_opt_str(args, "fontFamily")
                    .or_else(|| get_opt_str(args, "font_family"))
                    .or_else(|| ctx.font_family.clone())
                    .unwrap_or_else(|| "sans-serif".into());
                let font_size = get_opt_f32(args, "fontSize")
                    .or_else(|| get_opt_f32(args, "font_size"))
                    .or(ctx.font_size)
                    .unwrap_or(16.0);
                let fill = get_opt_str(args, "fill")
                    .or_else(|| ctx.fill.clone())
                    .unwrap_or_else(|| "black".into());
                let mut content = get_str(args, "content", "").to_string();
                let mut inline_children = children.clone();
                if content.is_empty() && !children.is_empty() {
                    let text_parts: Vec<String> = children.iter().filter_map(|child| {
                        match child {
                            SceneNode::Text { content: c, .. } => Some(c.clone()),
                            _ => None,
                        }
                    }).collect();
                    if !text_parts.is_empty() && text_parts.len() == children.len() {
                        // All children are text — join into single content
                        content = text_parts.join("");
                        inline_children = vec![];
                    }
                }

                SceneNode::Text {
                    x: get_f64(args, "x", 0.0) as f32,
                    y: get_f64(args, "y", 0.0) as f32,
                    content,
                    font_family,
                    font_size,
                    fill,
                    font_weight: get_opt_str(args, "fontWeight")
                        .or_else(|| get_opt_str(args, "font_weight"))
                        .or_else(|| ctx.font_weight.clone()),
                    font_style: get_opt_str(args, "fontStyle")
                        .or_else(|| get_opt_str(args, "font_style"))
                        .or_else(|| ctx.font_style.clone()),
                    text_anchor: get_opt_str(args, "textAnchor")
                        .or_else(|| get_opt_str(args, "text_anchor"))
                        .or_else(|| ctx.text_anchor.clone()),
                    dominant_baseline: get_opt_str(args, "dominantBaseline")
                        .or_else(|| get_opt_str(args, "dominant_baseline"))
                        .or_else(|| ctx.dominant_baseline.clone()),
                    letter_spacing: get_opt_f32(args, "letterSpacing")
                        .or_else(|| get_opt_f32(args, "letter_spacing"))
                        .or(ctx.letter_spacing),
                    rotate: get_opt_f32(args, "rotate"),
                    id: get_opt_str(args, "id"),
                    children: inline_children,
                    raw_args: Some(args.clone()),
                }
            },
        },
        Builtin {
            name: "path",
            category: "Shape",
            lower: |args, _children, ctx| {
                let d = get_str(args, "d", "").to_string();
                let fill = get_opt_str(args, "fill")
                    .or_else(|| ctx.fill.clone())
                    .unwrap_or_else(|| "none".into());
                let stroke = get_opt_str(args, "stroke")
                    .or_else(|| ctx.stroke.clone())
                    .unwrap_or_else(|| "black".into());
                let stroke_width = get_opt_f32(args, "strokeWidth")
                    .or_else(|| get_opt_f32(args, "stroke_width"))
                    .or(ctx.stroke_width)
                    .unwrap_or(1.0);
                SceneNode::Path { d, fill, stroke, stroke_width, id: get_opt_str(args, "id") }
            },
        },
        Builtin {
            name: "group",
            category: "Group",
            lower: |args, children, _ctx| {
                SceneNode::Group {
                    children,
                    transform: get_str(args, "transform", "").to_string(),
                    id: get_opt_str(args, "id"),
                    right_of: get_opt_str(args, "rightOf").or_else(|| get_opt_str(args, "right_of")),
                    below: get_opt_str(args, "below"),
                }
            },
        },
        Builtin {
            name: "boundingBox",
            category: "Group",
            lower: |args, children, _ctx| {
                SceneNode::Group {
                    children,
                    transform: String::new(),
                    id: get_opt_str(args, "id"),
                    right_of: None,
                    below: None,
                }
            },
        },
        Builtin {
            name: "section",
            category: "Group",
            lower: |args, children, _ctx| {
                let x = get_f64(args, "x", 0.0) as f32;
                let y = get_f64(args, "y", 0.0) as f32;
                let w = get_opt_f32(args, "width").unwrap_or(200.0);
                let h = get_opt_f32(args, "height").unwrap_or(0.0); // 0 = auto-size later in layout
                let fill = get_str(args, "fill", "none").to_string();
                let stroke = get_opt_str(args, "stroke");
                let sw = get_opt_f32(args, "strokeWidth").or_else(|| get_opt_f32(args, "stroke_width")).unwrap_or(1.4);
                let radius = get_opt_f32(args, "radius").or_else(|| get_opt_f32(args, "rx")).unwrap_or(0.0);
                let label = get_opt_str(args, "label");

                let mut section_children: Vec<SceneNode> = Vec::new();

                // Background rect
                section_children.push(SceneNode::Rect {
                    x: 0.0, y: 0.0, width: w, height: h,
                    fill: fill.clone(),
                    stroke: stroke.clone().unwrap_or_else(|| "none".into()),
                    stroke_width: sw, rx: radius,
                    dashed: None, id: None,
                    children: vec![], raw_args: None,
                });

                // Label text if provided
                if let Some(lbl) = label {
                    section_children.push(SceneNode::Text {
                        x: 6.0, y: 18.0,
                        content: lbl,
                        font_family: "sans-serif".into(),
                        font_size: 12.0,
                        fill: "#333".into(),
                        font_weight: Some("bold".into()),
                        font_style: None,
                        text_anchor: None,
                        dominant_baseline: None,
                        letter_spacing: None,
                        rotate: None,
                        id: None,
                        children: vec![],
                        raw_args: None,
                    });
                }

                // Original children at their section-relative positions
                section_children.extend(children);

                SceneNode::Group {
                    children: section_children,
                    transform: format!("translate({}, {})", x, y),
                    id: get_opt_str(args, "id"),
                    right_of: get_opt_str(args, "rightOf").or_else(|| get_opt_str(args, "right_of")),
                    below: get_opt_str(args, "below"),
                }
            },
        },
        Builtin {
            name: "row",
            category: "Layout",
            lower: |args, children, ctx| {
                SceneNode::Row {
                    x: 0.0, y: 0.0,
                    args: extract_layout_args(args),
                    children,
                    context: ctx.clone(),
                    id: get_opt_str(args, "id"),
                }
            },
        },
        Builtin {
            name: "col",
            category: "Layout",
            lower: |args, children, ctx| {
                SceneNode::Col {
                    x: 0.0, y: 0.0,
                    args: extract_layout_args(args),
                    children,
                    context: ctx.clone(),
                    id: get_opt_str(args, "id"),
                }
            },
        },
        Builtin {
            name: "arrow",
            category: "Shape",
            lower: |args, children, ctx| {
                let mut line_args = extract_arrow_args(args);
                if line_args.stroke.is_none() { line_args.stroke = ctx.stroke.clone(); }
                if line_args.stroke_width.is_none() { line_args.stroke_width = ctx.stroke_width; }
                if line_args.dashed.is_none() { line_args.dashed = ctx.dashed.clone(); }
                SceneNode::Arrow { x: 0.0, y: 0.0, args: line_args, children, context: ctx.clone(), id: get_opt_str(args, "id") }
            },
        },
        Builtin {
            name: "flowArrow",
            category: "Shape",
            lower: |args, children, ctx| {
                let mut line_args = extract_arrow_args(args);
                if line_args.stroke.is_none() { line_args.stroke = ctx.stroke.clone(); }
                if line_args.stroke_width.is_none() { line_args.stroke_width = ctx.stroke_width; }
                if line_args.dashed.is_none() { line_args.dashed = ctx.dashed.clone(); }
                SceneNode::Arrow { x: 0.0, y: 0.0, args: line_args, children, context: ctx.clone(), id: get_opt_str(args, "id") }
            },
        },
        Builtin {
            name: "line",
            category: "Shape",
            lower: |args, children, ctx| {
                let mut line_args = extract_line_args(args);
                if line_args.stroke.is_none() { line_args.stroke = ctx.stroke.clone(); }
                if line_args.stroke_width.is_none() { line_args.stroke_width = ctx.stroke_width; }
                if line_args.dashed.is_none() { line_args.dashed = ctx.dashed.clone(); }
                SceneNode::Line { x: 0.0, y: 0.0, args: line_args, children, context: ctx.clone(), id: get_opt_str(args, "id") }
            },
        },
        Builtin {
            name: "typst",
            category: "Utility",
            lower: |args, _children, ctx| {
                let content = get_str(args, "__typst", "");
                let svg = render_typst_source(content).unwrap_or_else(|e| {
                    format!("<text x=\"0\" y=\"12\" font-size=\"11\" fill=\"red\">Typst: {}</text>",
                            e.replace('&', "&amp;").replace('<', "&lt;"))
                });
                
                let text_color = ctx.fill.as_deref().unwrap_or("black");
                let mut processed_svg = svg;
                if let Some(pos) = processed_svg.find("fill=\"#ffffff\"") {
                    processed_svg.replace_range(pos..pos + "fill=\"#ffffff\"".len(), "fill=\"none\"");
                } else if let Some(pos) = processed_svg.find("fill=\"#fff\"") {
                    processed_svg.replace_range(pos..pos + "fill=\"#fff\"".len(), "fill=\"none\"");
                }
                
                processed_svg = processed_svg.replace("fill=\"#000000\"", &format!("fill=\"{}\"", text_color));
                processed_svg = processed_svg.replace("fill=\"black\"", &format!("fill=\"{}\"", text_color));

                let (w, h) = extract_viewbox(&processed_svg).unwrap_or((100.0, 20.0));
                SceneNode::RawSvg {
                    x: get_f64(args, "x", 0.0) as f32,
                    y: get_f64(args, "y", 0.0) as f32,
                    width: w,
                    height: h,
                    content: processed_svg,
                }
            },
        },
    ]
}

pub fn get_builtin(name: &str) -> Option<&'static Builtin> {
    let reg = get_registry();
    reg.into_iter()
        .find(|b| b.name == name)
        .map(|b| Box::leak(Box::new(b)) as &'static Builtin)
}

pub fn generate_js_prologue() -> String {
    let mut out = String::new();

    out.push_str("let __context_stack = [{}];\n");
    out.push_str("function __pushContext(ctx) { __context_stack.push(ctx); }\n");
    out.push_str("function __popContext() { return __context_stack.pop(); }\n");
    out.push_str("function __currentContext() { return __context_stack[__context_stack.length - 1]; }\n");
    out.push('\n');

    out.push_str("function __ref(path) {\n");
    out.push_str("  return { __expr_type: 'ref', path: path };\n");
    out.push_str("}\n\n");

    out.push_str("function __expr(op, left, right) {\n");
    out.push_str("  return { __expr_type: 'binop', op: op, left: left, right: right };\n");
    out.push_str("}\n\n");

    out.push_str("const __refs = {};\n");
    out.push_str("const __finalRefs = {};\n");
    out.push('\n');

    for spec in SPECS {
        out.push_str(&format!(
            "function {name}(args, children, refId) {{\n",
            name = spec.name
        ));
        out.push_str("  const result = { type: '");
        out.push_str(spec.name);
        out.push_str("', args: args || {}, children: children || [] };\n");
        out.push_str("  if (refId) { result.args['id'] = refId; }\n");
        out.push_str("  return result;\n");
        out.push_str("}\n");
    }

    out
}

pub fn lower_tree(v: &Value) -> SceneNode {
    lower_tree_with_context(v, &StyleContext::new())
}

fn lower_tree_with_context(v: &Value, ctx: &StyleContext) -> SceneNode {
    if let Some(obj) = v.as_object() {
        if let Some(typ) = obj.get("type").and_then(|t| t.as_str()) {
            if let Some(builtin) = get_builtin(typ) {
                let args = obj.get("args").unwrap_or(&Value::Null);

                let mut child_ctx = ctx.clone();
                if let Some(fill) = get_opt_str(args, "fill") { child_ctx.fill = Some(fill); }
                if let Some(stroke) = get_opt_str(args, "stroke") { child_ctx.stroke = Some(stroke); }
                if let Some(sw) = get_opt_f32(args, "strokeWidth").or_else(|| get_opt_f32(args, "stroke_width")) { child_ctx.stroke_width = Some(sw); }
                if let Some(ff) = get_opt_str(args, "fontFamily").or_else(|| get_opt_str(args, "font_family")) { child_ctx.font_family = Some(ff); }
                if let Some(fs) = get_opt_f32(args, "fontSize").or_else(|| get_opt_f32(args, "font_size")) { child_ctx.font_size = Some(fs); }
                if let Some(fw) = get_opt_str(args, "fontWeight").or_else(|| get_opt_str(args, "font_weight")) { child_ctx.font_weight = Some(fw); }
                if let Some(fst) = get_opt_str(args, "fontStyle").or_else(|| get_opt_str(args, "font_style")) { child_ctx.font_style = Some(fst); }
                if let Some(ta) = get_opt_str(args, "textAnchor").or_else(|| get_opt_str(args, "text_anchor")) { child_ctx.text_anchor = Some(ta); }
                if let Some(db) = get_opt_str(args, "dominantBaseline").or_else(|| get_opt_str(args, "dominant_baseline")) { child_ctx.dominant_baseline = Some(db); }
                if let Some(dash) = get_opt_str(args, "dashed") { child_ctx.dashed = Some(dash); }
                if let Some(rx) = get_opt_f32(args, "rx") { child_ctx.rx = Some(rx); }
                if let Some(ls) = get_opt_f32(args, "letterSpacing").or_else(|| get_opt_f32(args, "letter_spacing")) { child_ctx.letter_spacing = Some(ls); }

                let mut children_nodes = Vec::new();
                if let Some(children) = obj.get("children").and_then(|c| c.as_array()) {
                    for child in children {
                        let child_node = lower_tree_with_context(child, &child_ctx);
                        children_nodes.push(child_node);
                    }
                }
                return (builtin.lower)(args, children_nodes, ctx);
            }
        }
    }

    SceneNode::Group {
        children: vec![],
        transform: "".to_string(),
        id: None,
        right_of: None,
        below: None,
    }
}
