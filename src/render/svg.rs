use crate::ir::{Scene, SceneNode};

fn compute_text_total_width(content: &str, font_size: f32, children: &[SceneNode]) -> f32 {
    let mut w = content.len() as f32 * font_size * 0.6;
    for child in children {
        match child {
            SceneNode::Text { content, font_size, children: sub_children, .. } => {
                w += compute_text_total_width(content, *font_size, sub_children);
            }
            SceneNode::RawSvg { width, .. } => {
                w += *width;
            }
            _ => {}
        }
    }
    w
}

fn format_font_family(family: &str) -> String {
    let lower = family.to_lowercase();
    if lower.contains("sans-serif") || lower.contains("serif") || lower.contains("monospace") || lower.contains("cursive") || lower.contains("fantasy") {
        family.to_string()
    } else if lower.contains("mono") || lower.contains("consolas") || lower.contains("courier") {
        format!("{}, monospace", family)
    } else if lower.contains("georgia") || lower.contains("times") || lower.contains("palatino") {
        format!("{}, serif", family)
    } else {
        format!("{}, sans-serif", family)
    }
}

fn find_canvas_props(node: &SceneNode) -> Option<(f32, f32, String)> {
    match node {
        SceneNode::Canvas { width, height, background, .. } => Some((*width, *height, background.clone())),
        SceneNode::Group { children, .. } | SceneNode::Row { children, .. } | SceneNode::Col { children, .. } => {
            for child in children {
                if let Some(c) = find_canvas_props(child) {
                    return Some(c);
                }
            }
            None
        }
        _ => None,
    }
}

pub fn render_to_svg(scene: &Scene, style_block: &str) -> String {
    let mut out = String::new();

    let (width, height, bg) = find_canvas_props(&scene.root)
        .unwrap_or((800.0, 600.0, "white".to_string()));

    let vw = width.max(100.0);
    let vh = height.max(100.0);

    out.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{vw}" height="{vh}" viewBox="0 0 {vw} {vh}" style="background-color: {bg}">"#,
    ));

    // Inject font-face / Google Fonts CSS so browsers and resvg use the same fonts
    if !style_block.is_empty() {
        out.push_str("<style>");
        out.push_str(style_block);
        out.push_str("</style>");
    }

    // Background rect (for resvg/browser compatibility)
    out.push_str(&format!(r#"<rect width="100%" height="100%" fill="{}" />"#, bg));

    // Add arrowhead marker definitions
    out.push_str(r#"<defs>
        <marker id="arrowhead" markerWidth="9" markerHeight="9" refX="7" refY="4" orient="auto">
            <path d="M0,0 L8,4 L0,8 L2.5,4 Z" fill="context-stroke" />
        </marker>
        <marker id="arrowhead-open" markerWidth="10" markerHeight="10" refX="8" refY="4" orient="auto">
            <path d="M0,0 L8,4 L0,8" fill="none" stroke="context-stroke" stroke-width="1.3" />
        </marker>
    </defs>"#);

    render_node(&mut out, &scene.root, false);

    out.push_str("</svg>");
    out
}

/// Strip the outer <svg> tags from a Typst SVG and extract the viewBox.
fn embed_typst_svg(svg_content: &str, x: f32, y: f32, width: f32, height: f32) -> String {
    // Find viewBox in the Typst SVG
    let maybe_vb = if let Some(start) = svg_content.find("viewBox=\"") {
        let start = start + "viewBox=\"".len();
        let end = svg_content[start..].find('"').map(|e| start + e).unwrap_or(start);
        Some(&svg_content[start..end])
    } else {
        None
    };

    // Extract inner content between <svg...> and </svg>
    let inner = if let Some(start) = svg_content.find('>') {
        let end = svg_content.rfind("</svg>").unwrap_or(svg_content.len());
        &svg_content[start + 1..end]
    } else {
        svg_content
    };

    if let Some(vb) = maybe_vb {
        format!(
            r#"<svg x="{x}" y="{y}" width="{width}" height="{height}" viewBox="{vb}">{inner}</svg>"#
        )
    } else {
        format!(
            r#"<g transform="translate({x}, {y})">{inner}</g>"#
        )
    }
}

fn render_node(out: &mut String, node: &SceneNode, is_inline: bool) {
    match node {
        SceneNode::Rect { x, y, width, height, fill, stroke, stroke_width, rx, dashed, id, children, .. } => {
            let dash_attr = dashed.as_ref().map(|d| format!(" stroke-dasharray=\"{}\"", d)).unwrap_or_default();
            let id_attr = id.as_ref().map(|i| format!(" id=\"{}\"", i)).unwrap_or_default();
            out.push_str(&format!(
                r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="{fill}" stroke="{stroke}" stroke-width="{stroke_width}" rx="{rx}"{dash_attr}{id_attr} />"#
            ));
            for child in children {
                render_node(out, child, false);
            }
        }
        SceneNode::Text { x, y, content, font_family, font_size, fill, font_weight, font_style, text_anchor, dominant_baseline, letter_spacing, rotate, id, children, .. } => {
            let formatted_family = format_font_family(font_family);
            let fw = font_weight.as_ref().map(|v| format!(" font-weight=\"{}\"", v)).unwrap_or_default();
            let fs = font_style.as_ref().map(|v| format!(" font-style=\"{}\"", v)).unwrap_or_default();
            let ta = if is_inline {
                " text-anchor=\"start\"".to_string()
            } else {
                text_anchor.as_ref().map(|v| format!(" text-anchor=\"{}\"", v)).unwrap_or_default()
            };
            let db = dominant_baseline.as_ref().map(|v| format!(" dominant-baseline=\"{}\"", v)).unwrap_or_default();
            let ls = letter_spacing.map(|v| format!(" letter-spacing=\"{}\"", v)).unwrap_or_default();
            let id_attr = id.as_ref().map(|i| format!(" id=\"{}\"", i)).unwrap_or_default();
            let escaped = content.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            
            let mut render_y = *y;
            if dominant_baseline.is_none() {
                render_y += font_size * 0.8;
            }
            
            let has_children = !children.is_empty();
            if has_children {
                let total_w = compute_text_total_width(content, *font_size, children);
                let shift_x = match text_anchor.as_deref() {
                    Some("middle") => total_w / 2.0,
                    Some("end") => total_w,
                    _ => 0.0,
                };
                let rot_attr = rotate.map(|v| format!(" rotate({})", v)).unwrap_or_default();
                out.push_str(&format!(r#"<g transform="translate({}, {}){}">"#, x - shift_x, y, rot_attr));
                out.push_str(&format!(
                    r#"<text x="0" y="{}" font-family="{formatted_family}" font-size="{font_size}" fill="{fill}"{fw}{fs} text-anchor="start"{db}{ls}{id_attr}>"#,
                    render_y - y
                ));
            } else {
                let rot = rotate.map(|v| format!(" transform=\"rotate({v} {x} {y})\"")).unwrap_or_default();
                out.push_str(&format!(
                    r#"<text x="{x}" y="{render_y}" font-family="{formatted_family}" font-size="{font_size}" fill="{fill}"{fw}{fs}{ta}{db}{ls}{rot}{id_attr}>"#
                ));
            }
            if !escaped.is_empty() {
                out.push_str(&escaped);
            }
            out.push_str("</text>");
            if has_children {
                for child in children {
                    render_node(out, child, true);
                }
                out.push_str("</g>");
            }
        }
        SceneNode::Path { d, fill, stroke, stroke_width, id } => {
            let id_attr = id.as_ref().map(|i| format!(" id=\"{}\"", i)).unwrap_or_default();
            out.push_str(&format!(
                r#"<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{stroke_width}"{id_attr} />"#
            ));
        }
        SceneNode::Group { children, transform, id, .. } => {
            let id_attr = id.as_ref().map(|i| format!(" id=\"{}\"", i)).unwrap_or_default();
            if !transform.is_empty() || id.is_some() {
                out.push_str(&format!(r#"<g transform="{transform}"{id_attr}>"#));
            } else {
                out.push_str("<g>");
            }
            for child in children {
                render_node(out, child, false);
            }
            out.push_str("</g>");
        }
        SceneNode::Canvas { children, .. } => {
            for child in children {
                render_node(out, child, false);
            }
        }
        SceneNode::Row { children, x, y, .. } => {
            let has_transform = *x != 0.0 || *y != 0.0;
            if has_transform {
                out.push_str(&format!(r#"<g transform="translate({}, {})">"#, x, y));
            }
            for child in children {
                render_node(out, child, false);
            }
            if has_transform { out.push_str("</g>"); }
        }
        SceneNode::Col { children, x, y, .. } => {
            let has_transform = *x != 0.0 || *y != 0.0;
            if has_transform {
                out.push_str(&format!(r#"<g transform="translate({}, {})">"#, x, y));
            }
            for child in children {
                render_node(out, child, false);
            }
            if has_transform { out.push_str("</g>"); }
        }
        SceneNode::Line { x, y, args, .. } => {
            if let (Some((x1, y1)), Some((x2, y2))) = (args.from, args.to) {
                let has_transform = *x != 0.0 || *y != 0.0;
                if has_transform {
                    out.push_str(&format!(r#"<g transform="translate({}, {})">"#, x, y));
                }
                let stroke = args.stroke.as_deref().unwrap_or("#161616");
                let sw = args.stroke_width.unwrap_or(1.4);
                let dash = args.dashed.as_ref().map(|d| format!(" stroke-dasharray=\"{}\"", d)).unwrap_or_default();
                
                let mut ox1 = x1;
                let mut oy1 = y1;
                let mut ox2 = x2;
                let mut oy2 = y2;
                let dx = x2 - x1;
                let dy = y2 - y1;
                let len = (dx * dx + dy * dy).sqrt();
                if len > 4.0 {
                    let ux = dx / len;
                    let uy = dy / len;
                    ox1 += 2.0 * ux;
                    oy1 += 2.0 * uy;
                    ox2 -= 2.0 * ux;
                    oy2 -= 2.0 * uy;
                }
                
                out.push_str(&format!(
                    r#"<line x1="{ox1}" y1="{oy1}" x2="{ox2}" y2="{oy2}" stroke="{stroke}" stroke-width="{sw}"{dash} />"#
                ));
                if has_transform {
                    out.push_str("</g>");
                }
            }
        }
        SceneNode::Arrow { x, y, args, .. } => {
            if let (Some((x1, y1)), Some((x2, y2))) = (args.from, args.to) {
                let has_transform = *x != 0.0 || *y != 0.0;
                if has_transform {
                    out.push_str(&format!(r#"<g transform="translate({}, {})">"#, x, y));
                }
                let stroke = args.stroke.as_deref().unwrap_or("#161616");
                let sw = args.stroke_width.unwrap_or(1.4);
                let dash = args.dashed.as_ref().map(|d| format!(" stroke-dasharray=\"{}\"", d)).unwrap_or_default();
                
                let is_open = args.raw_args.as_ref().and_then(|r| r.get("openArrow").and_then(|v| v.as_bool())).unwrap_or(false);
                let marker_id = if is_open { "arrowhead-open" } else { "arrowhead" };
 
                // Draw route if ortho
                if args.route.as_deref() == Some("ortho") {
                    if (x1 - x2).abs() < 0.1 || (y1 - y2).abs() < 0.1 {
                        // Already perfectly straight horizontally or vertically
                        let mut ox1 = x1;
                        let mut oy1 = y1;
                        let mut ox2 = x2;
                        let mut oy2 = y2;
                        let dx = x2 - x1;
                        let dy = y2 - y1;
                        let len = (dx * dx + dy * dy).sqrt();
                        if len > 4.0 {
                            let ux = dx / len;
                            let uy = dy / len;
                            ox1 += 2.0 * ux;
                            oy1 += 2.0 * uy;
                            ox2 -= 2.0 * ux;
                            oy2 -= 2.0 * uy;
                        }
                        out.push_str(&format!(
                            r#"<line x1="{ox1}" y1="{oy1}" x2="{ox2}" y2="{oy2}" stroke="{stroke}" stroke-width="{sw}"{dash} marker-end="url(#{marker_id})" />"#
                        ));
                    } else {
                        // 3-segment ortho path based on dominant axis
                        if (x1 - x2).abs() >= (y1 - y2).abs() {
                            let mid_x = (x1 + x2) / 2.0;
                            // Offset start (x1, y1): shift x1 towards mid_x by 4px
                            let ux1 = if mid_x > x1 { 1.0 } else { -1.0 };
                            let ox1 = x1 + 2.0 * ux1;
                            
                            // Offset end (x2, y2): shift x2 away from mid_x (backwards) by 4px
                            let ux2 = if x2 > mid_x { 1.0 } else { -1.0 };
                            let ox2 = x2 - 2.0 * ux2;
                            
                            out.push_str(&format!(
                                r#"<path d="M {ox1} {y1} L {mid_x} {y1} L {mid_x} {y2} L {ox2} {y2}" fill="none" stroke="{stroke}" stroke-width="{sw}"{dash} marker-end="url(#{marker_id})" />"#
                            ));
                        } else {
                            let mid_y = (y1 + y2) / 2.0;
                            // Offset start (x1, y1): shift y1 towards mid_y by 4px
                            let uy1 = if mid_y > y1 { 1.0 } else { -1.0 };
                            let oy1 = y1 + 2.0 * uy1;
                            
                            // Offset end (x2, y2): shift y2 away from mid_y (backwards) by 4px
                            let uy2 = if y2 > mid_y { 1.0 } else { -1.0 };
                            let oy2 = y2 - 2.0 * uy2;
                            
                            out.push_str(&format!(
                                r#"<path d="M {x1} {oy1} L {x1} {mid_y} L {x2} {mid_y} L {x2} {oy2}" fill="none" stroke="{stroke}" stroke-width="{sw}"{dash} marker-end="url(#{marker_id})" />"#
                            ));
                        }
                    }
                } else {
                    let mut ox1 = x1;
                    let mut oy1 = y1;
                    let mut ox2 = x2;
                    let mut oy2 = y2;
                    let dx = x2 - x1;
                    let dy = y2 - y1;
                    let len = (dx * dx + dy * dy).sqrt();
                    if len > 4.0 {
                        let ux = dx / len;
                        let uy = dy / len;
                        ox1 += 2.0 * ux;
                        oy1 += 2.0 * uy;
                        ox2 -= 2.0 * ux;
                        oy2 -= 2.0 * uy;
                    }
                    out.push_str(&format!(
                        r#"<line x1="{ox1}" y1="{oy1}" x2="{ox2}" y2="{oy2}" stroke="{stroke}" stroke-width="{sw}"{dash} marker-end="url(#{marker_id})" />"#
                    ));
                }
                
                // Draw label if present
                if let Some(label) = &args.label {
                    let lx = (x1 + x2) / 2.0;
                    let ly = (y1 + y2) / 2.0 - 8.0;
                    out.push_str(&format!(
                        r#"<text x="{lx}" y="{ly}" text-anchor="middle" font-size="10" font-family="Consolas, monospace" fill="{stroke}">{label}</text>"#
                    ));
                }
                if has_transform {
                    out.push_str("</g>");
                }
            }
        }
        SceneNode::RawSvg { x, y, width, height, content } => {
            out.push_str(&embed_typst_svg(content, *x, *y, *width, *height));
        }
    }
}
