use std::path::PathBuf;

use ade_core::enclosed;
use ade_words as say;
use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{Context, Window};

use super::CodePage;
use crate::editor::is_private;
use crate::toasts::{self, Toast};

impl CodePage {
    pub fn gives_to_the_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let given = self.place_to_give(window, cx);
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.gives_to_the_chat(given, cx));
    }

    fn place_to_give(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<PathBuf> {
        let front = self.front()?.clone();
        let read = front.read(cx);
        let field = read.field()?.read(cx);
        let chosen = field.selected_range();
        if chosen.is_empty() {
            return None;
        }
        let path = read.path().to_owned();
        if is_private(&path) {
            let told = Toast::info(say::code::only_the_path());
            toasts::push(told, window, cx);
            return Some(path);
        }
        let line = |offset: usize| field.text().offset_to_point(offset).row + 1;
        let (first, last) = (line(chosen.start), line(chosen.end - 1));
        let given = enclosed::with_lines(path.to_str()?, first, last);
        if read.is_edited() {
            let told =
                Toast::info(say::code::the_old_text_will_be_seen()).on_click(move |window, cx| {
                    front.update(cx, |document, cx| document.save(window, cx));
                });
            toasts::push(told, window, cx);
        }
        Some(given.into())
    }
}
