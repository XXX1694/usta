pub mod desk;
pub mod disk;
pub mod document;
pub mod langs;
mod lexed;
mod opens;
pub mod reasons;
mod typing;

use gpui_kit::component::input::EditorState;
use gpui_kit::{App, Context, SharedString, Window};

pub fn prepare(cx: &mut App) {
    langs::learn();
    typing::install(cx);
}

pub fn field(
    path: &str,
    text: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut Context<EditorState>,
) -> EditorState {
    let text: SharedString = text.into();
    let language = langs::of_path(path);
    let mut field = EditorState::new(window, cx)
        .language(language)
        .tab_size(typing::indent_of(&text, language))
        .soft_wrap(false)
        .searchable(false)
        .default_value(text);
    if langs::is_lexed(language) {
        field.set_highlighter_factory(lexed::factory(), cx);
    }
    field
}
