use std::collections::HashMap;

use crate::ir::*;

#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub root: SceneNode,
    pub bounds: HashMap<String, Bounds>,
}

impl LayoutResult {
    pub fn resolve_ref(&self, path: &str) -> Option<(f32, f32)> {
        let parts: Vec<&str> = path.splitn(2, '.').collect();
        if parts.len() < 2 {
            return self.bounds.get(path).map(|b| b.center());
        }
        let id = parts[0];
        let anchor = parts[1];
        self.bounds.get(id).map(|b| b.anchor(anchor))
    }

    pub fn resolve_value(&self, v: &serde_json::Value) -> f32 {
        match v {
            serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0) as f32,
            serde_json::Value::Object(obj) => {
                if let Some(typ) = obj.get("__expr_type").and_then(|t| t.as_str()) {
                    match typ {
                        "ref" => {
                            let path = obj.get("path").and_then(|p| p.as_str()).unwrap_or("");
                            let (_rx, _ry) = self.resolve_ref(path).unwrap_or((0.0, 0.0));
                            _rx
                        }
                        "binop" => {
                            let op = obj.get("op").and_then(|o| o.as_str()).unwrap_or("+");
                            let left = obj.get("left").map(|l| self.resolve_value(l)).unwrap_or(0.0);
                            let right = obj.get("right").map(|r| self.resolve_value(r)).unwrap_or(0.0);
                            match op {
                                "+" => left + right,
                                "-" => left - right,
                                "*" => left * right,
                                "/" => left / right,
                                "%" => left % right,
                                _ => left + right,
                            }
                        }
                        _ => 0.0,
                    }
                } else {
                    0.0
                }
            }
            serde_json::Value::Array(arr) => {
                arr.first().map(|v| self.resolve_value(v)).unwrap_or(0.0)
            }
            _ => 0.0,
        }
    }

    pub fn resolve_point(&self, v: &serde_json::Value) -> Option<(f32, f32)> {
        match v {
            serde_json::Value::Array(arr) if arr.len() >= 2 => {
                let x = self.resolve_value(&arr[0]);
                let y = self.resolve_value(&arr[1]);
                Some((x, y))
            }
            serde_json::Value::Object(obj) => {
                if let Some(typ) = obj.get("__expr_type").and_then(|t| t.as_str()) {
                    match typ {
                        "ref" => {
                            let path = obj.get("path").and_then(|p| p.as_str()).unwrap_or("");
                            self.resolve_ref(path)
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn resolve_pos_arg(&self, v: &serde_json::Value) -> Option<(f32, f32)> {
        self.resolve_point(v)
    }

    pub fn resolve_pos_from_args(&self, args: &serde_json::Value, key: &str) -> Option<(f32, f32)> {
        args.get(key).and_then(|v| self.resolve_pos_arg(v))
    }
}

/// Compute the intrinsic bounding box of a node (before layout positioning)
fn intrinsic_bounds(node: &SceneNode) -> (f32, f32) {
    match node {
        SceneNode::Rect { width, height, .. } => (*width, *height),
        SceneNode::Text { font_size, content, children, .. } => {
            let text_w = content.len() as f32 * font_size * 0.6;
            let mut extra_w = 0.0;
            let mut max_h = font_size * 1.4;
            for child in children {
                let (cw, ch) = intrinsic_bounds(child);
                extra_w += cw;
                if ch > max_h { max_h = ch; }
            }
            (text_w + extra_w, max_h)
        }
        SceneNode::Path { .. } => (0.0, 0.0),
        SceneNode::Group { children, .. } => {
            let (mut w, mut h) = (0.0, 0.0);
            for child in children {
                let (cw, ch) = intrinsic_bounds(child);
                if cw > w { w = cw; }
                if ch > h { h = ch; }
            }
            (w, h)
        }
        SceneNode::Canvas { width, height, .. } => (*width, *height),
        SceneNode::Row { children, args, .. } => {
            let gap = args.gap.unwrap_or(0.0);
            let (mut total_w, mut max_h) = (0.0, 0.0);
            for child in children {
                let (cw, ch) = intrinsic_bounds(child);
                total_w += cw + gap;
                if ch > max_h { max_h = ch; }
            }
            if !children.is_empty() { total_w -= gap; }
            (total_w, max_h)
        }
        SceneNode::Col { children, args, .. } => {
            let gap = args.gap.unwrap_or(0.0);
            let (mut max_w, mut total_h) = (0.0, 0.0);
            for child in children {
                let (cw, ch) = intrinsic_bounds(child);
                if cw > max_w { max_w = cw; }
                total_h += ch + gap;
            }
            if !children.is_empty() { total_h -= gap; }
            (max_w, total_h)
        }
        SceneNode::Line { args, .. } => {
            if let (Some(f), Some(t)) = (args.from, args.to) {
                ((f.0 - t.0).abs(), (f.1 - t.1).abs())
            } else {
                (0.0, 0.0)
            }
        }
        SceneNode::Arrow { args, .. } => {
            if let (Some(f), Some(t)) = (args.from, args.to) {
                ((f.0 - t.0).abs(), (f.1 - t.1).abs())
            } else {
                (0.0, 0.0)
            }
        }
        SceneNode::RawSvg { width, height, .. } => (*width, *height),
    }
}

/// Update a node's own x/y position fields (after layout computes its offset).
/// This is needed because layout_pass1 computes bounds but doesn't modify the node fields
/// that the renderer reads.
fn set_node_position(node: &mut SceneNode, x: f32, y: f32) {
    match node {
        SceneNode::Rect { x: rx, y: ry, .. }
        | SceneNode::Text { x: rx, y: ry, .. }
        | SceneNode::RawSvg { x: rx, y: ry, .. }
        | SceneNode::Row { x: rx, y: ry, .. }
        | SceneNode::Col { x: rx, y: ry, .. }
        | SceneNode::Line { x: rx, y: ry, .. }
        | SceneNode::Arrow { x: rx, y: ry, .. } => {
            *rx = x;
            *ry = y;
        }
        SceneNode::Group { transform, .. } => {
            *transform = format!("translate({}, {})", x, y);
        }
        _ => {}
    }
}

/// Resolve @ref expressions in Rect/Text x/y/w/h from raw_args, using the computed bounds map.
/// Also auto-fits width/height to children when not specified, and auto-aligns y when it
/// references another element.
fn resolve_ref_positions(node: &mut SceneNode, bounds: &HashMap<String, Bounds>, x_offset: f32, y_offset: f32) {
    match node {
        SceneNode::Rect { x, y, width, height, raw_args, children, .. } => {
            let ref_id = resolve_single_node_pos(x, y, raw_args, bounds, x_offset, y_offset);
            // Auto-fit width/height from children if not specified.
            if let Some(args) = raw_args {
                if args.get("width").is_none() && !children.is_empty() {
                    let total = children.iter()
                        .map(|c| intrinsic_extent_width(c))
                        .fold(0.0, f32::max);
                    *width = (total + 16.0).max(20.0);
                }
                if args.get("height").is_none() && !children.is_empty() {
                    let total = children.iter()
                        .map(|c| intrinsic_extent_height(c))
                        .fold(0.0, f32::max);
                    *height = (total + 16.0).max(20.0);
                }
            }
            if let Some(id) = ref_id {
                if raw_args.as_ref().and_then(|a| a.get("y")).is_none() {
                    if let Some(b) = bounds.get(&id) {
                        *y = b.y - y_offset;
                    }
                }
            }
            for child in children.iter_mut() {
                resolve_ref_positions(child, bounds, x_offset, y_offset);
            }
        }
        SceneNode::Text { x, y, raw_args, children, .. } => {
            let ref_id = resolve_single_node_pos(x, y, raw_args, bounds, x_offset, y_offset);
            if let Some(id) = ref_id {
                if raw_args.as_ref().and_then(|a| a.get("y")).is_none() {
                    if let Some(b) = bounds.get(&id) {
                        *y = b.y - y_offset;
                    }
                }
            }
            for child in children.iter_mut() {
                resolve_ref_positions(child, bounds, x_offset, y_offset);
            }
        }
        SceneNode::Group { children, transform, .. } => {
            let (tx, ty) = parse_translate(transform);
            for child in children.iter_mut() {
                resolve_ref_positions(child, bounds, x_offset + tx, y_offset + ty);
            }
        }
        SceneNode::Row { children, x, y, .. } | SceneNode::Col { children, x, y, .. } => {
            let (tx, ty) = (*x, *y);
            for child in children.iter_mut() {
                resolve_ref_positions(child, bounds, x_offset + tx, y_offset + ty);
            }
        }
        SceneNode::Canvas { children, .. }
        | SceneNode::Arrow { children, .. }
        | SceneNode::Line { children, .. } => {
            for child in children.iter_mut() {
                resolve_ref_positions(child, bounds, x_offset, y_offset);
            }
        }
        _ => {}
    }
}

/// Resolve x/y from raw_args for a single node. Returns the id of the referenced element if any.
fn resolve_single_node_pos(
    x: &mut f32,
    y: &mut f32,
    raw_args: &Option<serde_json::Value>,
    bounds: &HashMap<String, Bounds>,
    x_offset: f32,
    y_offset: f32,
) -> Option<String> {
    let mut ref_id: Option<String> = None;
    if let Some(args) = raw_args {
        if let Some(v) = args.get("x") {
            let resolved = resolve_json_num_coord(v, bounds, "x", x_offset);
            if resolved != 0.0 || v.is_number() {
                *x = resolved;
            } else if let Some(id) = extract_ref_id(v) {
                ref_id = Some(id.clone());
                if let Some(b) = bounds.get(&id) {
                    *x = b.east().0 + 8.0 - x_offset;
                }
            }
        }
        if let Some(v) = args.get("y") {
            let resolved = resolve_json_num_coord(v, bounds, "y", y_offset);
            if resolved != 0.0 || v.is_number() {
                *y = resolved;
            } else if let Some(id) = extract_ref_id(v) {
                ref_id = Some(id);
            }
        }
    }
    ref_id
}

fn extract_ref_id(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::Object(obj) => {
            match obj.get("__expr_type").and_then(|t| t.as_str()) {
                Some("ref") => {
                    obj.get("path").and_then(|p| p.as_str())
                        .and_then(|s| s.split('.').next())
                        .map(|s| s.to_string())
                }
                Some("binop") => {
                    // Recurse into left and right
                    obj.get("left").and_then(|l| extract_ref_id(l))
                        .or_else(|| obj.get("right").and_then(|r| extract_ref_id(r)))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Intrinsic width of a node, ignoring position.
fn intrinsic_extent_width(node: &SceneNode) -> f32 {
    match node {
        SceneNode::Rect { width, children, .. } => {
            if *width > 0.0 { *width } else {
                children.iter().map(|c| intrinsic_extent_width(c)).fold(0.0, f32::max)
            }
        }
        SceneNode::Text { content, font_size, children, .. } => {
            let mut w = content.len() as f32 * font_size * 0.6;
            for child in children {
                w += intrinsic_extent_width(child);
            }
            w
        }
        SceneNode::Path { .. } => 0.0,
        SceneNode::Group { children, .. }
        | SceneNode::Row { children, .. }
        | SceneNode::Col { children, .. } => {
            children.iter().map(|c| intrinsic_extent_width(c)).fold(0.0, f32::max)
        }
        SceneNode::Line { args, .. } => {
            if let (Some(f), Some(t)) = (args.from, args.to) {
                (f.0 - t.0).abs()
            } else {
                0.0
            }
        }
        SceneNode::Arrow { args, .. } => {
            if let (Some(f), Some(t)) = (args.from, args.to) {
                (f.0 - t.0).abs()
            } else {
                0.0
            }
        }
        SceneNode::RawSvg { width, .. } => *width,
        SceneNode::Canvas { width, .. } => *width,
        _ => 0.0,
    }
}

/// Intrinsic height of a node, ignoring position.
fn intrinsic_extent_height(node: &SceneNode) -> f32 {
    match node {
        SceneNode::Rect { height, children, .. } => {
            if *height > 0.0 { *height } else {
                children.iter().map(|c| intrinsic_extent_height(c)).fold(0.0, f32::max)
            }
        }
        SceneNode::Text { font_size, children, .. } => {
            let mut h = font_size * 1.4;
            for child in children {
                let ch = intrinsic_extent_height(child);
                if ch > h { h = ch; }
            }
            h
        }
        SceneNode::Path { .. } => 0.0,
        SceneNode::Group { children, .. }
        | SceneNode::Row { children, .. }
        | SceneNode::Col { children, .. } => {
            children.iter().map(|c| intrinsic_extent_height(c)).fold(0.0, f32::max)
        }
        SceneNode::Line { args, .. } => {
            if let (Some(f), Some(t)) = (args.from, args.to) {
                (f.1 - t.1).abs()
            } else {
                0.0
            }
        }
        SceneNode::Arrow { args, .. } => {
            if let (Some(f), Some(t)) = (args.from, args.to) {
                (f.1 - t.1).abs()
            } else {
                0.0
            }
        }
        SceneNode::RawSvg { height, .. } => *height,
        SceneNode::Canvas { height, .. } => *height,
        _ => 0.0,
    }
}

/// Immutable version of layout_pass1 for a single node — computes bounds without mutating
fn layout_pass1_imm(node: &SceneNode) -> Bounds {
    match node {
        SceneNode::Rect { x, y, width, height, .. } => Bounds {
            x: *x, y: *y, width: *width, height: *height,
        },
        SceneNode::Text { x, y, content, font_size, .. } => {
            let w = content.len() as f32 * font_size * 0.6;
            let h = font_size * 1.4;
            Bounds { x: *x, y: *y, width: w, height: h }
        }
        SceneNode::Group { children, transform, .. } => {
            let (tx, ty) = parse_translate(transform);
            let (mut mx, mut my, mut mw, mut mh) = (f32::MAX, f32::MAX, 0.0, 0.0);
            for child in children {
                let b = layout_pass1_imm(child);
                let bx = b.x + tx;
                let by = b.y + ty;
                if bx < mx { mx = bx; }
                if by < my { my = by; }
                if bx + b.width > mw { mw = bx + b.width; }
                if by + b.height > mh { mh = by + b.height; }
            }
            if children.is_empty() {
                Bounds { x: tx, y: ty, width: 0.0, height: 0.0 }
            } else {
                Bounds { x: mx, y: my, width: mw - mx, height: mh - my }
            }
        }
        SceneNode::Canvas { width, height, .. } => {
            Bounds { x: 0.0, y: 0.0, width: *width, height: *height }
        }
        _ => Bounds { x: 0.0, y: 0.0, width: 0.0, height: 0.0 },
    }
}



/// Pass 1: Compute layout positions bottom-up and store bounds
fn layout_pass1(
    node: &mut SceneNode,
    x_offset: f32,
    y_offset: f32,
    bounds: &mut HashMap<String, Bounds>,
) -> Bounds {
    match node {
        SceneNode::Rect { x, y, width, height, id, .. } => {
            let bx = x_offset + *x;
            let by = y_offset + *y;
            let b = Bounds {
                x: bx,
                y: by,
                width: *width,
                height: *height,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::Text { x, y, content, font_size, id, children, .. } => {
            let fs = *font_size;
            let text_w = content.len() as f32 * fs * 0.6;
            let mut current_x = x_offset + *x + text_w;
            let mut max_h = fs * 1.4;
            for child in children.iter_mut() {
                match child {
                    SceneNode::Text { x: cx, y: cy, .. } => {
                        *cx = current_x - (x_offset + *x);
                        *cy = 0.0;
                    }
                    SceneNode::RawSvg { x: cx, y: cy, height: ch, .. } => {
                        *cx = current_x - (x_offset + *x);
                        *cy = 0.8 * (fs - *ch); // align math baseline with text baseline
                    }
                    _ => {}
                }
                let cb = layout_pass1(child, x_offset + *x, y_offset + *y, bounds);
                current_x += cb.width;
                if cb.height > max_h { max_h = cb.height; }
            }
            let total_w = text_w + (current_x - (x_offset + *x + text_w));
            let bx = x_offset + *x;
            let by = y_offset + *y;
            let b = Bounds {
                x: bx,
                y: by,
                width: total_w,
                height: max_h,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::Path { id, .. } => {
            let b = Bounds {
                x: x_offset,
                y: y_offset,
                width: 0.0,
                height: 0.0,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::Group { children, transform, id, .. } => {
            let base_x = x_offset;
            let base_y = y_offset;

            // Apply translate from transform if present
            let (tx, ty) = if !transform.is_empty() && transform.contains("translate") {
                let parts: Vec<&str> = transform.split(|c| c == '(' || c == ')' || c == ',' || c == ' ')
                    .filter(|s| !s.is_empty())
                    .collect();
                if parts.len() >= 3 {
                    let x: f32 = parts[1].parse().unwrap_or(0.0);
                    let y: f32 = parts[2].parse().unwrap_or(0.0);
                    (base_x + x, base_y + y)
                } else {
                    (base_x, base_y)
                }
            } else {
                (base_x, base_y)
            };

            let (mut max_w, mut max_h) = (0.0, 0.0);
            for child in children.iter_mut() {
                let b = layout_pass1(child, tx, ty, bounds);
                if b.x + b.width - tx > max_w { max_w = b.x + b.width - tx; }
                if b.y + b.height - ty > max_h { max_h = b.y + b.height - ty; }
            }

            let b = Bounds {
                x: tx,
                y: ty,
                width: max_w,
                height: max_h,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::Canvas { children, width, height, .. } => {
            let b = Bounds {
                x: x_offset,
                y: y_offset,
                width: *width,
                height: *height,
            };
            for child in children.iter_mut() {
                layout_pass1(child, x_offset, y_offset, bounds);
            }
            b
        }
        SceneNode::Row { children, args, id, .. } => {
            let gap = args.gap.unwrap_or(0.0);
            let mx = args.mx.unwrap_or(0.0);
            let my = args.my.unwrap_or(0.0);
            let x = args.x.unwrap_or(0.0);
            let y = args.y.unwrap_or(0.0);
            let base_x = x_offset + mx + x;
            let base_y = y_offset + my + y;

            // Compute child bounds first
            let mut child_bounds: Vec<Bounds> = Vec::new();
            for child in children.iter_mut() {
                set_node_position(child, 0.0, 0.0);
                let b = layout_pass1(child, 0.0, 0.0, bounds);
                child_bounds.push(b);
            }

            let align = args.align.as_deref().unwrap_or("start");
            let max_h = child_bounds.iter().map(|b| b.height).fold(0.0, f32::max);

            // Position children horizontally
            let mut cx = base_x;
            for (i, child) in children.iter_mut().enumerate() {
                let cb = &child_bounds[i];
                let cy = match align {
                    "center" => base_y + (max_h - cb.height) / 2.0,
                    "end" | "bottom" => base_y + max_h - cb.height,
                    _ => base_y,
                };
                if std::env::var("TVG_DEBUG").is_ok() {
                    eprintln!("[layout] Row child #{} base_y={} y_offset={} cy={} -> set ({}, {})", i, base_y, y_offset, cy, cx, cy);
                }
                layout_pass1(child, cx, cy, bounds);
                set_node_position(child, cx - x_offset, cy - y_offset);
                cx += cb.width + gap;
            }

            let total_w = child_bounds.iter().map(|b| b.width).sum::<f32>() + gap * (children.len().saturating_sub(1) as f32);
            let b = Bounds {
                x: base_x,
                y: base_y,
                width: total_w,
                height: max_h,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::Col { children, args, id, .. } => {
            let gap = args.gap.unwrap_or(0.0);
            let mx = args.mx.unwrap_or(0.0);
            let my = args.my.unwrap_or(0.0);
            let x = args.x.unwrap_or(0.0);
            let y = args.y.unwrap_or(0.0);
            let base_x = x_offset + mx + x;
            let base_y = y_offset + my + y;

            // Compute child bounds first
            let mut child_bounds: Vec<Bounds> = Vec::new();
            for child in children.iter_mut() {
                set_node_position(child, 0.0, 0.0);
                let b = layout_pass1(child, 0.0, 0.0, bounds);
                child_bounds.push(b);
            }

            let align = args.align.as_deref().unwrap_or("start");
            let max_w = child_bounds.iter().map(|b| b.width).fold(0.0, f32::max);

            // Position children vertically
            let mut cy = base_y;
            for (i, child) in children.iter_mut().enumerate() {
                let cb = &child_bounds[i];
                let cx = match align {
                    "center" => base_x + (max_w - cb.width) / 2.0,
                    "end" | "right" => base_x + max_w - cb.width,
                    _ => base_x,
                };
                layout_pass1(child, cx, cy, bounds);
                set_node_position(child, cx - x_offset, cy - y_offset);
                cy += cb.height + gap;
            }

            let total_h = child_bounds.iter().map(|b| b.height).sum::<f32>() + gap * (children.len().saturating_sub(1) as f32);
            let b = Bounds {
                x: base_x,
                y: base_y,
                width: max_w,
                height: total_h,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::Line { id, args, .. } => {
            let (w, h) = if let (Some(f), Some(t)) = (args.from, args.to) {
                ((f.0 - t.0).abs(), (f.1 - t.1).abs())
            } else {
                (0.0, 0.0)
            };
            let b = Bounds {
                x: x_offset,
                y: y_offset,
                width: w,
                height: h,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::Arrow { id, args, .. } => {
            let (w, h) = if let (Some(f), Some(t)) = (args.from, args.to) {
                ((f.0 - t.0).abs(), (f.1 - t.1).abs())
            } else {
                (0.0, 0.0)
            };
            let b = Bounds {
                x: x_offset,
                y: y_offset,
                width: w,
                height: h,
            };
            if let Some(name) = id {
                bounds.insert(name.clone(), b.clone());
            }
            b
        }
        SceneNode::RawSvg { x, y, width, height, .. } => {
            let b = Bounds {
                x: x_offset + *x,
                y: y_offset + *y,
                width: *width,
                height: *height,
            };
            b
        }
    }
}

/// Pass 2: Resolve lazy expressions in Line/Arrow from/to positions
fn layout_pass2(node: &mut SceneNode, result: &LayoutResult) {
    match node {
        SceneNode::Line { args, children, .. } => {
            if args.from.is_none() {
                // Try resolving from serde_json args 
            }
            for child in children.iter_mut() {
                layout_pass2(child, result);
            }
        }
        SceneNode::Arrow { children, .. } => {
            for child in children.iter_mut() {
                layout_pass2(child, result);
            }
        }
        SceneNode::Group { children, .. }
        | SceneNode::Text { children, .. }
        | SceneNode::Canvas { children, .. }
        | SceneNode::Row { children, .. }
        | SceneNode::Col { children, .. } => {
            for child in children.iter_mut() {
                layout_pass2(child, result);
            }
        }
        _ => {}
    }
}

/// Resolve @ref positions for from/to after layout pass.
/// Uses raw_args JSON to extract and resolve __ref references.
pub fn resolve_line_arrow_positions(
    node: &mut SceneNode,
    bounds: &HashMap<String, Bounds>,
) {
    resolve_line_arrow_positions_from_bounds(node, bounds, 0.0, 0.0);
}

/// Resolve a serde_json::Value to an (x, y) position using bounds.
/// Handles __ref objects, numeric arrays, and binop expressions like
/// `@ref + [dx, dy]` or `@ref.east + 100`.
fn resolve_json_pos(v: &serde_json::Value, bounds: &HashMap<String, Bounds>, x_offset: f32, y_offset: f32) -> Option<(f32, f32)> {
    match v {
        serde_json::Value::Array(arr) if arr.len() >= 2 => {
            let x = resolve_json_num_coord(&arr[0], bounds, "x", x_offset);
            let y = resolve_json_num_coord(&arr[1], bounds, "y", y_offset);
            Some((x, y))
        }
        serde_json::Value::Object(obj) => {
            if let Some(typ) = obj.get("__expr_type").and_then(|t| t.as_str()) {
                match typ {
                    "ref" => {
                        if let Some(path) = obj.get("path").and_then(|p| p.as_str()) {
                            let parts: Vec<&str> = path.splitn(2, '.').collect();
                            if parts.len() == 2 {
                                if let Some(b) = bounds.get(parts[0]) {
                                    let (x, y) = b.anchor(parts[1]);
                                    return Some((x - x_offset, y - y_offset));
                                }
                            } else if parts.len() == 1 {
                                if let Some(b) = bounds.get(parts[0]) {
                                    let (x, y) = b.center();
                                    return Some((x - x_offset, y - y_offset));
                                }
                            }
                        }
                    }
                    "binop" => {
                        let op = obj.get("op").and_then(|o| o.as_str()).unwrap_or("+");
                        let left = obj.get("left").and_then(|l| resolve_json_pos(l, bounds, x_offset, y_offset)).unwrap_or((0.0, 0.0));
                        let right = obj.get("right").and_then(|r| resolve_json_pos(r, bounds, 0.0, 0.0)).unwrap_or((0.0, 0.0));
                        let res = match op {
                            "+" => (left.0 + right.0, left.1 + right.1),
                            "-" => (left.0 - right.0, left.1 - right.1),
                            "*" => (left.0 * right.0, left.1 * right.1),
                            "/" => (left.0 / right.0, left.1 / right.1),
                            _ => (left.0 + right.0, left.1 + right.1),
                        };
                        return Some(res);
                    }
                    _ => {}
                }
            }
            None
        }
        serde_json::Value::Number(n) => {
            let v = n.as_f64().unwrap_or(0.0) as f32;
            Some((v, v))
        }
        _ => None,
    }
}

fn resolve_json_num_coord(v: &serde_json::Value, bounds: &HashMap<String, Bounds>, coord: &str, offset: f32) -> f32 {
    match v {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0) as f32,
        serde_json::Value::Array(arr) if arr.len() >= 2 => {
            if coord == "y" {
                resolve_json_num_coord(&arr[1], bounds, coord, offset)
            } else {
                resolve_json_num_coord(&arr[0], bounds, coord, offset)
            }
        }
        serde_json::Value::Object(obj) => {
            if let Some(typ) = obj.get("__expr_type").and_then(|t| t.as_str()) {
                match typ {
                    "ref" => {
                        if let Some(path) = obj.get("path").and_then(|p| p.as_str()) {
                            let parts: Vec<&str> = path.splitn(2, '.').collect();
                            if parts.len() == 2 {
                                if let Some(b) = bounds.get(parts[0]) {
                                    let (px, py) = b.anchor(parts[1]);
                                    let val = if coord == "y" { py } else { px }; return val - offset;
                                }
                            }
                        }
                        0.0
                    }
                    "binop" => {
                        let op = obj.get("op").and_then(|o| o.as_str()).unwrap_or("+");
                        let left = obj.get("left").map(|l| resolve_json_num_coord(l, bounds, coord, offset)).unwrap_or(0.0);
                        let right = obj.get("right").map(|r| resolve_json_num_coord(r, bounds, coord, 0.0)).unwrap_or(0.0);
                        match op {
                            "+" => left + right,
                            "-" => left - right,
                            "*" => left * right,
                            "/" => left / right,
                            _ => left + right,
                        }
                    }
                    _ => 0.0,
                }
            } else {
                0.0
            }
        }
        _ => 0.0,
    }
}

/// Resolve all line/arrow from/to positions using the bounds map.
fn resolve_line_arrow_positions_from_bounds(
    node: &mut SceneNode,
    bounds: &HashMap<String, Bounds>,
    x_offset: f32,
    y_offset: f32,
) {
    match node {
        SceneNode::Line { x, y, args, children, .. } => {
            let offset_x = x_offset + *x;
            let offset_y = y_offset + *y;
            if args.from.is_none() || args.to.is_none() {
                if let Some(raw) = &args.raw_args {
                    if args.from.is_none() {
                        if let Some(pos) = raw.get("from").and_then(|v| resolve_json_pos(v, bounds, offset_x, offset_y)) {
                            args.from = Some(pos);
                        } else if let Some(pos_arr) = raw.get("__pos").and_then(|v| v.as_array()) {
                            if pos_arr.len() >= 2 {
                                args.from = resolve_json_pos(&pos_arr[0], bounds, offset_x, offset_y);
                            }
                        }
                    }
                    if args.to.is_none() {
                        if let Some(pos) = raw.get("to").and_then(|v| resolve_json_pos(v, bounds, offset_x, offset_y)) {
                            args.to = Some(pos);
                        } else if let Some(pos_arr) = raw.get("__pos").and_then(|v| v.as_array()) {
                            if pos_arr.len() >= 2 {
                                args.to = resolve_json_pos(&pos_arr[1], bounds, offset_x, offset_y);
                            }
                        }
                    }
                }
            }
            for child in children.iter_mut() {
                resolve_line_arrow_positions_from_bounds(child, bounds, offset_x, offset_y);
            }
        }
        SceneNode::Arrow { x, y, args, children, .. } => {
            let offset_x = x_offset + *x;
            let offset_y = y_offset + *y;
            if args.from.is_none() || args.to.is_none() {
                if let Some(raw) = &args.raw_args {
                    if args.from.is_none() {
                        if let Some(pos) = raw.get("from").and_then(|v| resolve_json_pos(v, bounds, offset_x, offset_y)) {
                            args.from = Some(pos);
                        } else if let Some(pos_arr) = raw.get("__pos").and_then(|v| v.as_array()) {
                            if pos_arr.len() >= 2 {
                                args.from = resolve_json_pos(&pos_arr[0], bounds, offset_x, offset_y);
                            }
                        }
                    }
                    if args.to.is_none() {
                        if let Some(pos) = raw.get("to").and_then(|v| resolve_json_pos(v, bounds, offset_x, offset_y)) {
                            args.to = Some(pos);
                        } else if let Some(pos_arr) = raw.get("__pos").and_then(|v| v.as_array()) {
                            if pos_arr.len() >= 2 {
                                args.to = resolve_json_pos(&pos_arr[1], bounds, offset_x, offset_y);
                            }
                        }
                        if raw.get("route").and_then(|r| r.as_str()) == Some("ortho") && raw.get("strokeDasharray").is_some() {
                            eprintln!("[DEBUG] CROSS SECTION ARROW TO: {:?} raw: {:?}", args.to, raw.get("to"));
                        }
                    }
                }
            }
            for child in children.iter_mut() {
                resolve_line_arrow_positions_from_bounds(child, bounds, x_offset, y_offset);
            }
        }
        SceneNode::Group { children, transform, .. } => {
            let (tx, ty) = parse_translate(transform);
            for child in children.iter_mut() {
                resolve_line_arrow_positions_from_bounds(child, bounds, x_offset + tx, y_offset + ty);
            }
        }
        SceneNode::Row { children, args, .. } => {
            let tx = args.mx.unwrap_or(0.0) + args.x.unwrap_or(0.0);
            let ty = args.my.unwrap_or(0.0) + args.y.unwrap_or(0.0);
            for child in children.iter_mut() {
                resolve_line_arrow_positions_from_bounds(child, bounds, x_offset + tx, y_offset + ty);
            }
        }
        SceneNode::Col { children, args, .. } => {
            let tx = args.mx.unwrap_or(0.0) + args.x.unwrap_or(0.0);
            let ty = args.my.unwrap_or(0.0) + args.y.unwrap_or(0.0);
            for child in children.iter_mut() {
                resolve_line_arrow_positions_from_bounds(child, bounds, x_offset + tx, y_offset + ty);
            }
        }
        SceneNode::Canvas { children, .. } | SceneNode::Rect { children, .. } | SceneNode::Text { children, .. } => {
            for child in children.iter_mut() {
                resolve_line_arrow_positions_from_bounds(child, bounds, x_offset, y_offset);
            }
        }
        _ => {}
    }
}

/// Parse a `translate(x, y)` string into its (x, y) offset. Returns (0,0) if absent.
fn parse_translate(transform: &str) -> (f32, f32) {
    if transform.is_empty() || !transform.contains("translate") {
        return (0.0, 0.0);
    }
    let parts: Vec<&str> = transform
        .split(|c| c == '(' || c == ')' || c == ',' || c == ' ')
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() >= 3 {
        let x: f32 = parts[1].parse().unwrap_or(0.0);
        let y: f32 = parts[2].parse().unwrap_or(0.0);
        (x, y)
    } else {
        (0.0, 0.0)
    }
}

/// Compute the bounding box extents of all content under a node.
/// Returns (max_x, max_y) — the furthest right and furthest down point.
fn path_extents(d: &str) -> (f32, f32) {
    let mut max_x = 0.0f32;
    let mut max_y = 0.0f32;
    let mut nums = Vec::new();
    let mut cur = String::new();
    let mut in_num = false;
    for c in d.chars() {
        if c.is_ascii_digit() || c == '-' || c == '.' {
            cur.push(c);
            in_num = true;
        } else if in_num {
            if let Ok(n) = cur.parse::<f32>() { nums.push(n); }
            cur.clear();
            in_num = false;
        }
    }
    if in_num {
        if let Ok(n) = cur.parse::<f32>() { nums.push(n); }
    }
    for chunk in nums.chunks(2) {
        if chunk.len() == 2 {
            if chunk[0] > max_x { max_x = chunk[0]; }
            if chunk[1] > max_y { max_y = chunk[1]; }
        }
    }
    (max_x, max_y)
}

fn content_extents(node: &SceneNode) -> (f32, f32) {
    match node {
        SceneNode::Rect { x, y, width, height, .. } => (x + width, y + height),
        SceneNode::Text { x, y, font_size, content, children, .. } => {
            let text_w = content.len() as f32 * font_size * 0.6;
            let line_h = font_size * 1.4;
            let mut mx = x + text_w;
            let mut my = y + line_h;
            for child in children {
                let (cx, cy) = content_extents(child);
                if cx > mx { mx = cx; }
                if cy > my { my = cy; }
            }
            (mx, my)
        }
        SceneNode::Path { d, .. } => path_extents(d),
        SceneNode::Group { children, transform, .. } => {
            let (mut mx, mut my) = (0.0, 0.0);
            for child in children {
                let (cx, cy) = content_extents(child);
                if cx > mx { mx = cx; }
                if cy > my { my = cy; }
            }
            let (tx, ty) = parse_translate(transform);
            (mx + tx, my + ty)
        }
        SceneNode::Row { children, x, y, .. }
        | SceneNode::Col { children, x, y, .. } => {
            let (mut mx, mut my) = (0.0, 0.0);
            for child in children {
                let (cx, cy) = content_extents(child);
                if cx > mx { mx = cx; }
                if cy > my { my = cy; }
            }
            (mx + x, my + y)
        }
        SceneNode::Canvas { children, .. } => {
            let (mut mx, mut my) = (0.0, 0.0);
            for child in children {
                let (cx, cy) = content_extents(child);
                if cx > mx { mx = cx; }
                if cy > my { my = cy; }
            }
            (mx, my)
        }
        SceneNode::Line { args, .. } => {
            let (x1, y1) = args.from.unwrap_or((0.0, 0.0));
            let (x2, y2) = args.to.unwrap_or((0.0, 0.0));
            (x1.max(x2), y1.max(y2))
        }
        SceneNode::Arrow { args, .. } => {
            let (x1, y1) = args.from.unwrap_or((0.0, 0.0));
            let (x2, y2) = args.to.unwrap_or((0.0, 0.0));
            (x1.max(x2), y1.max(y2))
        }
        SceneNode::RawSvg { width, height, .. } => (*width, *height),
    }
}

/// After layout, auto-size section background rects that have height=0 (unspecified).
fn auto_fit_sections(node: &mut SceneNode, padding: f32, bounds: &mut HashMap<String, Bounds>) {
    match node {
        SceneNode::Group { children, .. } => {
            let needs_resize = children.first().map_or(false, |c| {
                matches!(c, SceneNode::Rect { height, .. } if *height == 0.0)
            });
            if needs_resize {
                let mut max_y = 0.0f32;
                for child in children.iter().skip(1) {
                    let (_, cy) = content_extents(child);
                    if cy > max_y { max_y = cy; }
                }
                if let Some(SceneNode::Rect { height, id, .. }) = children.first_mut() {
                    *height = (max_y + padding).max(20.0);
                    if let Some(name) = id {
                        if let Some(b) = bounds.get_mut(name) {
                            b.height = *height;
                        }
                    }
                }
            }
            for child in children.iter_mut() {
                auto_fit_sections(child, padding, bounds);
            }
        }
        SceneNode::Canvas { children, .. } => {
            for child in children.iter_mut() {
                auto_fit_sections(child, padding, bounds);
            }
        }
        SceneNode::Row { children, .. } | SceneNode::Col { children, .. } => {
            for child in children.iter_mut() {
                auto_fit_sections(child, padding, bounds);
            }
        }
        _ => {}
    }
}

/// Find a Canvas node in the tree and return a mutable reference to its width/height/background/children.
fn find_canvas_mut<'a>(node: &'a mut SceneNode) -> Option<&'a mut SceneNode> {
    match node {
        SceneNode::Canvas { .. } => Some(node),
        SceneNode::Group { children, .. } | SceneNode::Row { children, .. } | SceneNode::Col { children, .. } => {
            for child in children.iter_mut() {
                if let Some(c) = find_canvas_mut(child) {
                    return Some(c);
                }
            }
            None
        }
        _ => None,
    }
}

/// Find a Canvas node (immutable).
fn find_canvas<'a>(node: &'a SceneNode) -> Option<&'a SceneNode> {
    match node {
        SceneNode::Canvas { .. } => Some(node),
        SceneNode::Group { children, .. } | SceneNode::Row { children, .. } | SceneNode::Col { children, .. } => {
            for child in children {
                if let Some(c) = find_canvas(child) {
                    return Some(c);
                }
            }
            None
        }
        _ => None,
    }
}

/// Main entry point: run layout on the scene
pub fn layout(scene: &mut Scene) -> LayoutResult {
    let mut bounds = HashMap::new();

    // Pass 1: Compute bounds bottom-up
    if let Some(canvas) = find_canvas(&scene.root) {
        if let SceneNode::Canvas { width, height, .. } = canvas {
            bounds.insert("__canvas".into(), Bounds {
                x: 0.0,
                y: 0.0,
                width: *width,
                height: *height,
            });
        }
    }

    layout_pass1(&mut scene.root, 0.0, 0.0, &mut bounds);

    // Compute "rightOf" and "leftOf" for groups positioned by reference
    resolve_relative_positions(&mut scene.root, &mut bounds);

    // Re-run layout after relative position resolution
    let mut bounds2 = HashMap::new();
    if let Some(canvas) = find_canvas(&scene.root) {
        if let SceneNode::Canvas { width, height, .. } = canvas {
            bounds2.insert("__canvas".into(), Bounds {
                x: 0.0,
                y: 0.0,
                width: *width,
                height: *height,
            });
        }
    }
layout_pass1(&mut scene.root, 0.0, 0.0, &mut bounds2);

    // Auto-fit section background rects whose height wasn't specified
    auto_fit_sections(&mut scene.root, 16.0, &mut bounds2);

    // Resolve @ref positions in Rect/Text x/y/w/h from raw_args
    resolve_ref_positions(&mut scene.root, &bounds2, 0.0, 0.0);

    // Auto-fit canvas to content – now that all refs and sections are resolved
    let auto_fit_dims = find_canvas(&scene.root).and_then(|canvas| {
        if let SceneNode::Canvas { width, height, .. } = canvas {
            if *width == 0.0 || *height == 0.0 {
                let (max_x, max_y) = content_extents(&scene.root);
                let new_w = if *width == 0.0 { max_x + 40.0 } else { *width };
                let new_h = if *height == 0.0 { max_y + 40.0 } else { *height };
                return Some((new_w, new_h));
            }
        }
        None
    });
    if let Some((new_w, new_h)) = auto_fit_dims {
        if let Some(canvas) = find_canvas_mut(&mut scene.root) {
            if let SceneNode::Canvas { width, height, .. } = canvas {
                *width = new_w;
                *height = new_h;
            }
        }
        bounds2.insert("__canvas".into(), Bounds {
            x: 0.0,
            y: 0.0,
            width: new_w,
            height: new_h,
        });
    }

    let result = LayoutResult {
        root: scene.root.clone(),
        bounds: bounds2,
    };

    // Pass 2: Resolve line/arrow positions
    resolve_line_arrow_positions(&mut scene.root, &result.bounds);

    result
}

/// Resolve `rightOf` (place to the right of another element's east edge + gap)
/// and `below` (place below another element's south edge + gap) on Groups.
/// Updates `bounds` in-place so chained references resolve correctly.
fn resolve_relative_positions(node: &mut SceneNode, bounds: &mut HashMap<String, Bounds>) {
    match node {
        SceneNode::Group { children, transform, id, right_of, below, .. } => {
            for child in children.iter_mut() {
                resolve_relative_positions(child, bounds);
            }
            let gap = 30.0;
            let vgap = 20.0;
            if let Some(target) = right_of {
                if let Some(b) = bounds.get(target.as_str()).cloned() {
                    let new_x = b.x + b.width + gap;
                    let new_y = b.y;
                    *transform = format!("translate({}, {})", new_x, new_y);
                    if let Some(name) = id {
                        if let Some(entry) = bounds.get_mut(name.as_str()) {
                            let w = entry.width;
                            let h = entry.height;
                            *entry = Bounds { x: new_x, y: new_y, width: w, height: h };
                        }
                    }
                }
            } else if let Some(target) = below {
                if let Some(b) = bounds.get(target.as_str()).cloned() {
                    let new_x = b.x;
                    let new_y = b.y + b.height + vgap;
                    *transform = format!("translate({}, {})", new_x, new_y);
                    if let Some(name) = id {
                        if let Some(entry) = bounds.get_mut(name.as_str()) {
                            let w = entry.width;
                            let h = entry.height;
                            *entry = Bounds { x: new_x, y: new_y, width: w, height: h };
                        }
                    }
                }
            }
        }
        SceneNode::Text { children, .. } => {
            for child in children.iter_mut() {
                resolve_relative_positions(child, bounds);
            }
        }
        SceneNode::Canvas { children, .. } => {
            for child in children.iter_mut() {
                resolve_relative_positions(child, bounds);
            }
        }
        SceneNode::Row { children, .. } => {
            for child in children.iter_mut() {
                resolve_relative_positions(child, bounds);
            }
        }
        SceneNode::Col { children, .. } => {
            for child in children.iter_mut() {
                resolve_relative_positions(child, bounds);
            }
        }
        SceneNode::Line { children, .. } => {
            for child in children.iter_mut() {
                resolve_relative_positions(child, bounds);
            }
        }
        SceneNode::Arrow { children, .. } => {
            for child in children.iter_mut() {
                resolve_relative_positions(child, bounds);
            }
        }
        _ => {}
    }
}
