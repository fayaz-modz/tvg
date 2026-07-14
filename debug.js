let __context_stack = [{}];
function __pushContext(ctx) { __context_stack.push(ctx); }
function __popContext() { return __context_stack.pop(); }
function __currentContext() { return __context_stack[__context_stack.length - 1]; }

function __ref(path) {
  return { __expr_type: 'ref', path: path };
}

function __expr(op, left, right) {
  return { __expr_type: 'binop', op: op, left: left, right: right };
}

const __refs = {};
const __finalRefs = {};

function rect(args, children, refId) {
  const result = { type: 'rect', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function text(args, children, refId) {
  const result = { type: 'text', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function path(args, children, refId) {
  const result = { type: 'path', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function canvas(args, children, refId) {
  const result = { type: 'canvas', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function group(args, children, refId) {
  const result = { type: 'group', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function boundingBox(args, children, refId) {
  const result = { type: 'boundingBox', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function section(args, children, refId) {
  const result = { type: 'section', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function row(args, children, refId) {
  const result = { type: 'row', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function col(args, children, refId) {
  const result = { type: 'col', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function arrow(args, children, refId) {
  const result = { type: 'arrow', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function flowArrow(args, children, refId) {
  const result = { type: 'flowArrow', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function typst(args, children, refId) {
  const result = { type: 'typst', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}
function line(args, children, refId) {
  const result = { type: 'line', args: args || {}, children: children || [] };
  if (refId) { result.args['id'] = refId; }
  return result;
}


function badge({x, y, label, }, __childrenArg, refId) {
  const __children = __childrenArg || [];
  let __context = {};
// tvg:2
  __children.push(group(Object.assign({}, __context["group"] || {}, {transform: __expr("+", __expr("+", __expr("+", __expr("+", "translate(", x), ", "), y), ")"), }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:3
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 26, height: 22, radius: 11, fill: "#161616", stroke: "none", }), [], null));
// tvg:4
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 13, y: 11, textAnchor: "middle", dominantBaseline: "central", fontSize: 10, fontWeight: "bold", fill: "#FFFFFF", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:4
  __children.push(text({content: "label"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));

  return group({}, __children, refId);
}

function artifact({title, subtitle, }, __childrenArg, refId) {
  const __children = __childrenArg || [];
  let __context = {};
// tvg:9
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 380, height: 64, fill: "#F4F4F4", stroke: "#161616", strokeWidth: 1.4, radius: 0, }), [], null));
// tvg:10
  __children.push(col(Object.assign({}, __context["col"] || {}, {align: "center", gap: 6, y: 18, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:11
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 12, fontWeight: "bold", fill: "#161616", });
// tvg:12
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:12
  __children.push(text({content: "title"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:13
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 10, fontStyle: "italic", fill: "#444444", });
// tvg:14
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:14
  __children.push(text({content: "subtitle"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));

  return group({}, __children, refId);
}



function __Main() {
  const __children = [];
  let __context = {};
// tvg:2
  __children.push(canvas(Object.assign({}, __context["canvas"] || {}, {background: "#FFFFFF", width: 1400, }), [], null));
// tvg:5
__context["text"] = Object.assign(__context["text"] || {}, {fontFamily: "Georgia", fill: "#1a1a1a", });
// tvg:6
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 700, y: 48, textAnchor: "middle", fontSize: 28, fontWeight: "bold", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:6
  __children.push(text({content: "tvg Feature Demo"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:7
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 700, y: 76, textAnchor: "middle", fontSize: 13, fontStyle: "italic", fill: "#666", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:7
  __children.push(text({content: "canvas · rect · text · path · arrows · refs · layout · components · directives"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:10
  __children.push(section(Object.assign({}, __context["section"] || {}, {y: 110, x: 40, width: 420, label: "Shapes & Colors", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:11
__context["rect"] = Object.assign(__context["rect"] || {}, {fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1.4, });
// tvg:12
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#333", });
// tvg:14
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 40, width: 80, height: 50, rx: 4, }), [], null));
// tvg:15
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 60, y: 112, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:15
  __children.push(text({content: "rounded rect"}));
// tvg:15
  __children.push(typst({__typst: "$ x^2 cos (20) = \"maiow\" $"}, []));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:17
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 120, y: 40, width: 80, height: 50, fill: "#FCE4EC", stroke: "#C2185B", strokeWidth: 2.5, rx: 0, }), [], null));
// tvg:18
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 160, y: 112, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:18
  __children.push(text({content: "square rect"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:20
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 220, y: 40, width: 80, height: 50, fill: "#E8F5E9", stroke: "#388E3C", strokeWidth: 1.4, dashed: "5,3", }), [], null));
// tvg:21
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 260, y: 112, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:21
  __children.push(text({content: "dashed rect"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:23
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 320, y: 40, width: 80, height: 50, fill: "#FFF3E0", stroke: "#F57C00", strokeWidth: 1.4, rx: 25, }), [], null));
// tvg:24
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 360, y: 112, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:24
  __children.push(text({content: "pill rect"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "shp"));
// tvg:28
  __children.push(section(Object.assign({}, __context["section"] || {}, {rightOf: "shp", width: 420, label: "Typography", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:29
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 20, y: 40, fontSize: 9, fill: "#999", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:29
  __children.push(text({content: "fontSize: 9"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:30
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 20, y: 58, fontSize: 14, fontWeight: "bold", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:30
  __children.push(text({content: "Bold Heading"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:31
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 20, y: 76, fontSize: 12, fontStyle: "italic", fill: "#555", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:31
  __children.push(text({content: "Italic subtitle"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:32
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 20, y: 94, fontSize: 11, fontFamily: "Consolas", fill: "#D63384", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:32
  __children.push(text({content: "monospace · colored · Consolas"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:33
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 20, y: 112, fontSize: 11, letterSpacing: 6, fill: "#666", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:33
  __children.push(text({content: "LETTER SPACING"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:34
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 340, y: 94, fontSize: 11, fill: "#0284C7", textAnchor: "end", rotate: -90, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:34
  __children.push(text({content: "rotated label"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "typo"));
// tvg:38
  __children.push(section(Object.assign({}, __context["section"] || {}, {rightOf: "typo", width: 420, label: "Layout (row / col)", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:39
  __children.push(col(Object.assign({}, __context["col"] || {}, {align: "center", gap: 8, y: 36, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:40
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#333", });
// tvg:41
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:41
  __children.push(text({content: "col · gap: 8 · center"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:42
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 12, align: "center", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:43
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 60, height: 36, fill: "#BBdefb", stroke: "#1976D2", strokeWidth: 1, rx: 3, }), [], null));
// tvg:44
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 60, height: 36, fill: "#BBdefb", stroke: "#1976D2", strokeWidth: 1, rx: 3, }), [], null));
// tvg:45
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 60, height: 36, fill: "#BBdefb", stroke: "#1976D2", strokeWidth: 1, rx: 3, }), [], null));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:47
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:47
  __children.push(text({content: "row · gap: 12 · center"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "lyo"));
// tvg:52
  __children.push(section(Object.assign({}, __context["section"] || {}, {below: "shp", width: 660, label: "Arrows & Routing", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:53
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#333", });
// tvg:56
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 36, width: 100, height: 44, fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1.4, rx: 4, }), [], "srcA"));
// tvg:57
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 70, y: 58, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:57
  __children.push(text({content: "Source A"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:59
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 180, y: 36, width: 100, height: 44, fill: "#FCE4EC", stroke: "#C2185B", strokeWidth: 1.4, rx: 4, }), [], "dstA"));
// tvg:60
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 230, y: 58, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:60
  __children.push(text({content: "Target A"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:62
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "direct", stroke: "#C2185B", strokeWidth: 1.4, label: "direct", __pos: [__ref("srcA.east"), __ref("dstA.west")], }), [], null));
// tvg:65
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 116, width: 100, height: 44, fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1.4, rx: 4, }), [], "srcB"));
// tvg:66
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 70, y: 138, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:66
  __children.push(text({content: "Source B"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:68
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 180, y: 116, width: 100, height: 44, fill: "#FCE4EC", stroke: "#C2185B", strokeWidth: 1.4, rx: 4, }), [], "dstB"));
// tvg:69
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 230, y: 138, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:69
  __children.push(text({content: "Target B"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:71
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", stroke: "#1976D2", strokeWidth: 1.4, label: "ortho", __pos: [__ref("srcB.east"), __ref("dstB.west")], }), [], null));
// tvg:74
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 196, width: 100, height: 44, fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1.4, rx: 4, }), [], "srcC"));
// tvg:75
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 70, y: 218, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:75
  __children.push(text({content: "Source C"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:77
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 180, y: 196, width: 100, height: 44, fill: "#FCE4EC", stroke: "#C2185B", strokeWidth: 1.4, rx: 4, }), [], "dstC"));
// tvg:78
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 230, y: 218, textAnchor: "middle", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:78
  __children.push(text({content: "Target C"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:80
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", stroke: "#388E3C", strokeWidth: 1.4, dashed: "6,4", label: "dashed", __pos: [__ref("srcC.east"), __ref("dstC.west")], }), [], null));
// tvg:83
  __children.push(line(Object.assign({}, __context["line"] || {}, {from: [20,290], to: [260,290], stroke: "#9E9E9E", strokeWidth: 1.4, }), [], null));
// tvg:84
  __children.push(line(Object.assign({}, __context["line"] || {}, {from: [20,310], to: [260,310], stroke: "#9E9E9E", strokeWidth: 1.4, dashed: "4,3", }), [], null));
// tvg:85
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 10, fill: "#888", });
// tvg:86
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 280, y: 294, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:86
  __children.push(text({content: "line (solid)"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:87
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 280, y: 314, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:87
  __children.push(text({content: "line (dashed)"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "arrows"));
// tvg:91
  __children.push(section(Object.assign({}, __context["section"] || {}, {rightOf: "arrows", width: 310, label: "Path", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:92
  __children.push(boundingBox(Object.assign({}, __context["boundingBox"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:93
  __children.push(path(Object.assign({}, __context["path"] || {}, {d: "M 20 40 Q 80 10 140 40 T 260 40", stroke: "#7B1FA2", strokeWidth: 2.5, fill: "none", }), [], null));
// tvg:94
  __children.push(path(Object.assign({}, __context["path"] || {}, {d: "M 20 80 L 80 120 L 140 80 L 200 120 L 260 80", stroke: "#388E3C", strokeWidth: 2, fill: "none", }), [], null));
// tvg:95
  __children.push(path(Object.assign({}, __context["path"] || {}, {d: "M 20 160 C 60 120 120 200 260 160", stroke: "#E65100", strokeWidth: 2, fill: "none", dashed: "5,3", }), [], null));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "path"));
// tvg:101
  __children.push(section(Object.assign({}, __context["section"] || {}, {rightOf: "path", width: 280, label: "Components", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:102
  __children.push(badge(Object.assign({}, __context["badge"] || {}, {x: 20, y: 30, label: "v2.0", }), [], null));
// tvg:103
  __children.push(badge(Object.assign({}, __context["badge"] || {}, {x: 74, y: 30, label: "beta", }), [], null));
// tvg:104
  __children.push(artifact(Object.assign({}, __context["artifact"] || {}, {title: "tvg Renderer", subtitle: "Rust · tree-sitter · SVG", x: 20, y: 60, }), [], null));
// tvg:105
  __children.push(artifact(Object.assign({}, __context["artifact"] || {}, {title: "Layout Engine", subtitle: "two-pass · lazy eval", x: 20, y: 140, fill: "#F3E5F5", stroke: "#7B1FA2", }), [], null));
  __context = __context_parent;
  return __children;
})(), "comps"));
// tvg:109
  __children.push(section(Object.assign({}, __context["section"] || {}, {below: "arrows", width: 420, label: "Directives (#set)", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:110
__context["rect"] = Object.assign(__context["rect"] || {}, {fill: "#E8F5E9", stroke: "#2E7D32", strokeWidth: 1.4, rx: 4, });
// tvg:111
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, });
// tvg:113
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 36, width: 80, height: 36, }), [], "bk"));
// tvg:114
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 120, y: 58, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:114
  __children.push(text({content: "inherits"}));
// tvg:114
  __children.push(text({content: "set"}));
// tvg:114
  __children.push(text({content: "rect"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:116
__context["rect"] = Object.assign(__context["rect"] || {}, {fill: "#FFF9C4", stroke: "#F57F17", strokeWidth: 2, });
// tvg:117
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 84, width: 80, height: 36, }), [], null));
// tvg:118
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 120, y: 106, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:118
  __children.push(text({content: "from"}));
// tvg:118
  __children.push(text({content: "set"}));
// tvg:118
  __children.push(text({content: "override"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:120
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 132, width: 80, height: 36, }), [], null));
// tvg:121
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 120, y: 154, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:121
  __children.push(text({content: "back to"}));
// tvg:121
  __children.push(text({content: "set"}));
// tvg:121
  __children.push(text({content: "defaults"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "dirc"));
// tvg:124
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", __pos: [__ref("bk.northEast"), __expr("-", __ref("refBox.west"), 6)], }), [], null));
// tvg:127
  __children.push(section(Object.assign({}, __context["section"] || {}, {rightOf: "dirc", width: 420, label: "Ref Expressions", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:128
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {x: 20, y: 36, width: 120, height: 50, fill: "#F3E5F5", stroke: "#7B1FA2", strokeWidth: 1.4, rx: 4, }), [], "refBox"));
// tvg:129
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 80, y: 61, textAnchor: "middle", fontSize: 11, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:129
  __children.push(text({content: "refBox"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:132
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "direct", stroke: "#7B1FA2", strokeWidth: 1.4, __pos: [__ref("refBox.east"), __expr("+", __ref("refBox.east"), 100)], }), [], null));
// tvg:133
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", stroke: "#7B1FA2", strokeWidth: 1.4, __pos: [__ref("refBox.south"), __expr("+", __ref("refBox.south"), [60,0])], }), [], null));
// tvg:136
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: __ref("refBox.west"), y: __expr("+", __ref("refBox.south"), 30), fontSize: 11, fill: "#555", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:136
  __children.push(text({content: "@refBox.west = ? (resolved post-layout)"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:137
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: __expr("+", __ref("refBox.east"), 120), y: __ref("refBox.north"), fontSize: 11, fill: "#555", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:137
  __children.push(text({content: "east + 100"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "refs"));
// tvg:141
  __children.push(section(Object.assign({}, __context["section"] || {}, {rightOf: "refs", width: 420, label: "Pipeline (refs + arrows + layout)", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:142
  __children.push(col(Object.assign({}, __context["col"] || {}, {align: "center", gap: 10, y: 36, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:143
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#333", });
// tvg:144
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 10, align: "center", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:145
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 90, height: 40, fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1.4, rx: 4, }), [], "p1"));
// tvg:146
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 10, });
// tvg:147
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:147
  __children.push(text({content: "A"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:148
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 90, height: 40, fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1.4, rx: 4, }), [], "p2"));
// tvg:149
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:149
  __children.push(text({content: "B"}));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:150
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 90, height: 40, fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1.4, rx: 4, }), [], "p3"));
// tvg:151
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:151
  __children.push(text({content: "C"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:153
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", stroke: "#1976D2", strokeWidth: 1, __pos: [__ref("p1.south"), [__ref("p1.south"),__expr("+", __ref("p1.south"), [0,14])]], }), [], null));
// tvg:154
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", stroke: "#1976D2", strokeWidth: 1, __pos: [__ref("p2.south"), [__ref("p2.south"),__expr("+", __ref("p2.south"), [0,14])]], }), [], null));
// tvg:155
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", stroke: "#1976D2", strokeWidth: 1, __pos: [__ref("p3.south"), [__ref("p3.south"),__expr("+", __ref("p3.south"), [0,14])]], }), [], null));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "pipe"));
// tvg:160
  __children.push(section(Object.assign({}, __context["section"] || {}, {below: "dirc", width: 1320, label: "Legend", stroke: "#1C4E80", fill: "none", radius: 6, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:161
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 40, align: "center", y: 32, }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:162
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 8, align: "center", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:163
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 24, height: 12, fill: "#E3F2FD", stroke: "#1976D2", strokeWidth: 1, }), [], null));
// tvg:164
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#555", });
// tvg:165
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:165
  __children.push(text({content: "shapes"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:167
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 8, align: "center", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:168
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {stroke: "#1976D2", strokeWidth: 1.4, __pos: [[0,0], [30,0]], }), [], null));
// tvg:169
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#555", });
// tvg:170
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:170
  __children.push(text({content: "arrows"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:172
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 8, align: "center", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:173
  __children.push(line(Object.assign({}, __context["line"] || {}, {from: [0,0], to: [24,0], stroke: "#9E9E9E", strokeWidth: 1.4, }), [], null));
// tvg:174
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#555", });
// tvg:175
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:175
  __children.push(text({content: "lines"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:177
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 8, align: "center", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:178
  __children.push(rect(Object.assign({}, __context["rect"] || {}, {width: 24, height: 12, fill: "#F3E5F5", stroke: "#7B1FA2", strokeWidth: 1, dashed: "3,2", }), [], null));
// tvg:179
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#555", });
// tvg:180
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:180
  __children.push(text({content: "dashed"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
// tvg:182
  __children.push(row(Object.assign({}, __context["row"] || {}, {gap: 8, align: "center", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:183
  __children.push(badge(Object.assign({}, __context["badge"] || {}, {x: 0, y: -6, label: "cmp", }), [], null));
// tvg:184
__context["text"] = Object.assign(__context["text"] || {}, {fontSize: 11, fill: "#555", });
// tvg:185
  __children.push(text(Object.assign({}, __context["text"] || {}, {}), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:185
  __children.push(text({content: "components"}));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), null));
  __context = __context_parent;
  return __children;
})(), "lend"));
// tvg:191
  __children.push(arrow(Object.assign({}, __context["arrow"] || {}, {route: "ortho", stroke: "#7B1FA2", strokeWidth: 1, dashed: "4,3", label: "cross-section ref", __pos: [__ref("p2.south"), __expr("+", __ref("refBox.north"), [0,320])], }), [], null));
// tvg:194
  __children.push(text(Object.assign({}, __context["text"] || {}, {x: 700, y: __expr("+", __ref("lend.south"), 20), textAnchor: "middle", fontSize: 10, fill: "#444", }), (function() {
  const __children = [];
  let __context_parent = __context;
  __context = { ...__context_parent };
// tvg:194
  __children.push(text({content: "Generated with tvg · Rust compiler · tree-sitter grammar · two-pass layout engine"}));
  __context = __context_parent;
  return __children;
})(), null));

  return group({}, __children);
}
__Main();
