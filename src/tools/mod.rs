use egui::Key;
use sideboard_core::{Element, Handle, SelectionFrame, Vec2};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Hand,
    Rectangle,
    Diamond,
    Ellipse,
    Arrow,
    Line,
    Freehand,
    Text,
    Image,
    Eraser,
    Frame,
    Library,
    Mermaid,
}

impl Tool {
    pub const ORDER: [Tool; 14] = [
        Tool::Select,
        Tool::Hand,
        Tool::Rectangle,
        Tool::Diamond,
        Tool::Ellipse,
        Tool::Arrow,
        Tool::Line,
        Tool::Freehand,
        Tool::Text,
        Tool::Image,
        Tool::Eraser,
        Tool::Frame,
        Tool::Library,
        Tool::Mermaid,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tool::Select => "Selection",
            Tool::Hand => "Hand / pan",
            Tool::Rectangle => "Rectangle",
            Tool::Diamond => "Diamond",
            Tool::Ellipse => "Ellipse",
            Tool::Arrow => "Arrow",
            Tool::Line => "Line",
            Tool::Freehand => "Freehand",
            Tool::Text => "Text",
            Tool::Image => "Image",
            Tool::Eraser => "Eraser",
            Tool::Frame => "Frame",
            Tool::Library => "Library",
            Tool::Mermaid => "Mermaid diagram",
        }
    }

    pub fn shortcut(self) -> Option<&'static str> {
        match self {
            Tool::Select => Some("V"),
            Tool::Hand => Some("H"),
            Tool::Rectangle => Some("R"),
            Tool::Diamond => Some("D"),
            Tool::Ellipse => Some("O"),
            Tool::Arrow => Some("A"),
            Tool::Line => Some("L"),
            Tool::Freehand => Some("P"),
            Tool::Text => Some("T"),
            Tool::Image => Some("I"),
            Tool::Eraser => Some("E"),
            Tool::Frame => Some("F"),
            Tool::Library | Tool::Mermaid => None,
        }
    }

    pub fn planned(self) -> bool {
        matches!(self, Tool::Library | Tool::Mermaid)
    }

    pub fn from_key(key: Key) -> Option<Self> {
        match key {
            Key::V => Some(Tool::Select),
            Key::H => Some(Tool::Hand),
            Key::R => Some(Tool::Rectangle),
            Key::D => Some(Tool::Diamond),
            Key::O => Some(Tool::Ellipse),
            Key::A => Some(Tool::Arrow),
            Key::L => Some(Tool::Line),
            Key::P => Some(Tool::Freehand),
            Key::T => Some(Tool::Text),
            Key::I => Some(Tool::Image),
            Key::E => Some(Tool::Eraser),
            Key::F => Some(Tool::Frame),
            _ => None,
        }
    }
}

#[derive(Default)]
pub enum Interaction {
    #[default]
    Idle,
    Pan,
    Create {
        tool: Tool,
        start: Vec2,
        current: Vec2,
        points: Vec<Vec2>,
    },
    Move {
        start: Vec2,
        originals: Vec<Element>,
    },
    Resize {
        handle: Handle,
        frame: SelectionFrame,
        originals: Vec<Element>,
    },
    Rotate {
        start_angle: f32,
        center: Vec2,
        originals: Vec<Element>,
    },
    Marquee {
        start: Vec2,
        current: Vec2,
        additive: bool,
    },
    Erase {
        pending: HashSet<Uuid>,
    },
}

impl Interaction {
    pub fn is_idle(&self) -> bool {
        matches!(self, Interaction::Idle)
    }

    pub fn is_creating(&self) -> bool {
        matches!(self, Interaction::Create { .. })
    }
}
