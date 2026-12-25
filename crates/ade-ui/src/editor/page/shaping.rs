use gpui_kit::{Context, Focusable as _, Window};

use super::CodePage;
use crate::editor::document::Document;

impl CodePage {
    pub fn shapes(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        shape: impl FnOnce(&mut Document, &mut Window, &mut Context<Document>),
    ) {
        let Some(front) = self.front().cloned() else {
            return;
        };
        let has_the_keyboard = front
            .read(cx)
            .field()
            .is_some_and(|field| field.focus_handle(cx).is_focused(window));
        if has_the_keyboard {
            front.update(cx, |document, cx| shape(document, window, cx));
        }
    }
}
