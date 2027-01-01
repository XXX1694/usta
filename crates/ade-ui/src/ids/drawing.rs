use std::sync::Arc;

use ade_core::EventId;
use gpui_kit::{ElementId, SharedString};

use super::scoped;

pub const DRAWING: &str = "drawing";
pub const LARGE: &str = "large-drawing";
pub const LARGE_FIT: &str = "large-drawing-fit";
pub const LARGE_CLOSE: &str = "large-drawing-close";
pub const LARGE_MORE: &str = "large-drawing-more";
pub const NOT_DRAWN: &str = "not-drawn";
pub const NOT_DRAWN_DETAILS: &str = "not-drawn-details";
pub const NOT_DRAWN_WHY: &str = "not-drawn-why";

pub fn drawing(id: EventId) -> ElementId {
    scoped(DRAWING, id.to_string())
}

pub fn drawn_block(text: &ElementId, at: usize) -> ElementId {
    drawn(text, format!("block-{at}"))
}

pub fn drawn(drawing: &ElementId, part: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Arc::new(drawing.clone()), part.into())
}
