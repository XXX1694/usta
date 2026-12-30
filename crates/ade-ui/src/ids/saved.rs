use ade_core::SavedPromptId;
use gpui_kit::{ElementId, SharedString};

pub const SAVED_PROMPTS: &str = "saved-prompts";
pub const SAVED_PROMPTS_CHOICE: &str = "saved-prompts-choice";

pub fn saved_prompt(id: SavedPromptId) -> ElementId {
    ElementId::Name(SharedString::from(format!("saved-prompt-{id}")))
}

pub fn saved_prompt_remove(id: SavedPromptId) -> ElementId {
    ElementId::Name(SharedString::from(format!("saved-prompt-remove-{id}")))
}
