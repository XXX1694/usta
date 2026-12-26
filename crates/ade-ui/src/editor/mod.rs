mod bands;
mod beside;
pub mod desk;
pub mod disk;
pub mod document;
pub mod facts;
pub mod find;
pub mod follow;
mod glow;
mod gutter;
pub mod hunt;
mod indents;
pub mod langs;
mod lexed;
pub mod lines;
pub mod losing;
pub mod memory;
mod merge_bar;
mod nothing;
mod opens;
pub mod page;
pub mod parting;
mod path;
mod peek;
mod reason;
pub mod reasons;
mod remark;
mod same;
mod saying;
pub mod settle;
mod sides;
mod sites;
pub mod spot;
pub(crate) mod tabs;
mod three;
pub mod tongue;
mod trail;
mod typing;
pub mod vim;

use std::path::Path;

use gpui_kit::component::input::EditorState;
use gpui_kit::{App, Context, SharedString, Window};

pub(crate) const KEY_CONTEXT: &str = "CodePage";
pub(crate) const ON_THE_PAGE: &str = "CodePage || (CodePage > Input)";
pub(crate) const AT_A_PLACE: &str = "(CodePage && AtAPlace) || ((CodePage && AtAPlace) > Input)";
const STANDS_AT_A_PLACE: &str = "CodePage AtAPlace";

pub(crate) fn is_private(path: &Path) -> bool {
    path.to_str().is_none_or(ade_git::is_private)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_that_is_no_text_is_taken_for_a_private_one() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt as _;
        assert!(is_private(Path::new("/web/.env")));
        assert!(!is_private(Path::new("/web/page.ts")));
        assert!(is_private(Path::new(OsStr::from_bytes(b"/web/\xff"))));
    }
}
