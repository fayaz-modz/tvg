use serde::{Serialize, Deserialize};
use serde_json::Value as JsonValue;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Value {
    Literal(f32),
    Expression(Expr),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Expr {
    Ref(String),
    BinOp {
        op: String,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Number(f32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Bounds {
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    pub fn north(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y)
    }

    pub fn south(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height)
    }

    pub fn east(&self) -> (f32, f32) {
        (self.x + self.width, self.y + self.height / 2.0)
    }

    pub fn west(&self) -> (f32, f32) {
        (self.x, self.y + self.height / 2.0)
    }

    pub fn anchor(&self, name: &str) -> (f32, f32) {
        match name {
            "north" => self.north(),
            "south" => self.south(),
            "east" => self.east(),
            "west" => self.west(),
            "center" => self.center(),
            "top" => (self.x + self.width / 2.0, self.y),
            "bottom" => (self.x + self.width / 2.0, self.y + self.height),
            "left" => self.west(),
            "right" => self.east(),
            "northEast" => (self.x + self.width, self.y),
            "northWest" => (self.x, self.y),
            "southEast" => (self.x + self.width, self.y + self.height),
            "southWest" => (self.x, self.y + self.height),
            _ => self.center(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleContext {
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f32>,
    pub font_family: Option<String>,
    pub font_size: Option<f32>,
    pub font_weight: Option<String>,
    pub font_style: Option<String>,
    pub text_anchor: Option<String>,
    pub dominant_baseline: Option<String>,
    pub dashed: Option<String>,
    pub rx: Option<f32>,
    pub letter_spacing: Option<f32>,
}

impl StyleContext {
    pub fn new() -> Self {
        Self {
            fill: None,
            stroke: None,
            stroke_width: None,
            font_family: None,
            font_size: None,
            font_weight: None,
            font_style: None,
            text_anchor: None,
            dominant_baseline: None,
            dashed: None,
            rx: None,
            letter_spacing: None,
        }
    }

    pub fn merge(&self, other: &StyleContext) -> StyleContext {
        StyleContext {
            fill: other.fill.clone().or_else(|| self.fill.clone()),
            stroke: other.stroke.clone().or_else(|| self.stroke.clone()),
            stroke_width: other.stroke_width.or(self.stroke_width),
            font_family: other.font_family.clone().or_else(|| self.font_family.clone()),
            font_size: other.font_size.or(self.font_size),
            font_weight: other.font_weight.clone().or_else(|| self.font_weight.clone()),
            font_style: other.font_style.clone().or_else(|| self.font_style.clone()),
            text_anchor: other.text_anchor.clone().or_else(|| self.text_anchor.clone()),
            dominant_baseline: other.dominant_baseline.clone().or_else(|| self.dominant_baseline.clone()),
            dashed: other.dashed.clone().or_else(|| self.dashed.clone()),
            rx: other.rx.or(self.rx),
            letter_spacing: other.letter_spacing.or(self.letter_spacing),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutArgs {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub gap: Option<f32>,
    pub align: Option<String>,
    pub mx: Option<f32>,
    pub my: Option<f32>,
    pub right_of: Option<String>,
    pub left_of: Option<String>,
    pub y_align: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineArgs {
    pub from: Option<(f32, f32)>,
    pub to: Option<(f32, f32)>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f32>,
    pub dashed: Option<String>,
    pub label: Option<String>,
    pub raw_args: Option<JsonValue>,
}

impl Default for LineArgs {
    fn default() -> Self {
        Self {
            from: None,
            to: None,
            stroke: Some("#161616".into()),
            stroke_width: Some(1.4),
            dashed: None,
            label: None,
            raw_args: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArrowStyle {
    Normal,
    Open,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrowArgs {
    pub from: Option<(f32, f32)>,
    pub to: Option<(f32, f32)>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f32>,
    pub dashed: Option<String>,
    pub route: Option<String>,
    pub label: Option<String>,
    pub style: ArrowStyle,
    pub raw_args: Option<JsonValue>,
}

impl Default for ArrowArgs {
    fn default() -> Self {
        Self {
            from: None,
            to: None,
            stroke: Some("#161616".into()),
            stroke_width: Some(1.4),
            dashed: None,
            route: None,
            label: None,
            style: ArrowStyle::Normal,
            raw_args: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SceneNode {
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        fill: String,
        stroke: String,
        stroke_width: f32,
        rx: f32,
        dashed: Option<String>,
        id: Option<String>,
        children: Vec<SceneNode>,
        raw_args: Option<JsonValue>,
    },
    Text {
        x: f32,
        y: f32,
        content: String,
        font_family: String,
        font_size: f32,
        fill: String,
        font_weight: Option<String>,
        font_style: Option<String>,
        text_anchor: Option<String>,
        dominant_baseline: Option<String>,
        letter_spacing: Option<f32>,
        rotate: Option<f32>,
        id: Option<String>,
        children: Vec<SceneNode>,
        raw_args: Option<JsonValue>,
    },
    Path {
        d: String,
        fill: String,
        stroke: String,
        stroke_width: f32,
        id: Option<String>,
    },
    Group {
        children: Vec<SceneNode>,
        transform: String,
        id: Option<String>,
        right_of: Option<String>,
        below: Option<String>,
    },
    Canvas {
        width: f32,
        height: f32,
        background: String,
        children: Vec<SceneNode>,
    },
    Row {
        x: f32,
        y: f32,
        args: LayoutArgs,
        children: Vec<SceneNode>,
        context: StyleContext,
        id: Option<String>,
    },
    Col {
        x: f32,
        y: f32,
        args: LayoutArgs,
        children: Vec<SceneNode>,
        context: StyleContext,
        id: Option<String>,
    },
    Line {
        x: f32,
        y: f32,
        args: LineArgs,
        children: Vec<SceneNode>,
        context: StyleContext,
        id: Option<String>,
    },
    Arrow {
        x: f32,
        y: f32,
        args: ArrowArgs,
        children: Vec<SceneNode>,
        context: StyleContext,
        id: Option<String>,
    },
    RawSvg {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        content: String,
    },
}

impl SceneNode {
    pub fn get_id(&self) -> Option<&str> {
        match self {
            SceneNode::Rect { id, .. } => id.as_deref(),
            SceneNode::Text { id, .. } => id.as_deref(),
            SceneNode::Path { id, .. } => id.as_deref(),
            SceneNode::Group { id, .. } => id.as_deref(),
            SceneNode::Row { id, .. } => id.as_deref(),
            SceneNode::Col { id, .. } => id.as_deref(),
            SceneNode::Line { id, .. } => id.as_deref(),
            SceneNode::Arrow { id, .. } => id.as_deref(),
            SceneNode::Canvas { .. } => None,
            SceneNode::RawSvg { .. } => None,
        }
    }

    pub fn children_mut(&mut self) -> Option<&mut Vec<SceneNode>> {
        match self {
            SceneNode::Group { children, .. }
            | SceneNode::Rect { children, .. }
            | SceneNode::Text { children, .. }
            | SceneNode::Canvas { children, .. }
            | SceneNode::Row { children, .. }
            | SceneNode::Col { children, .. }
            | SceneNode::Arrow { children, .. }
            | SceneNode::Line { children, .. } => Some(children),
            _ => None,
        }
    }

    pub fn children(&self) -> Option<&Vec<SceneNode>> {
        match self {
            SceneNode::Group { children, .. }
            | SceneNode::Rect { children, .. }
            | SceneNode::Text { children, .. }
            | SceneNode::Canvas { children, .. }
            | SceneNode::Row { children, .. }
            | SceneNode::Col { children, .. }
            | SceneNode::Arrow { children, .. }
            | SceneNode::Line { children, .. } => Some(children),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Animation {
    pub target: String,
    pub prop: String,
    pub from: String,
    pub to: String,
    pub dur_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub root: SceneNode,
    pub animations: Vec<Animation>,
}
