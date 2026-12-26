use ade_core::TaskSession;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, KeyDownEvent, SharedString, TestSupportExt, div};

use super::Panel;
use crate::cockpit::{OfRequest, Read, hour};
use crate::commits::changed;
use crate::ids;
use crate::tokens::{Type, press, size, space, workline as token};
use crate::widgets::quiet;
use crate::words::Words as _;

impl Panel {
    pub(super) fn edits_of_a_request(
        &self,
        session: &TaskSession,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let shown = self.cockpit.read(cx).edits_of_a_request(session)?.clone();
        let back = Button::new(ids::EDITS_OF_NOW)
            .label(say::line::to_the_present())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(cx.listener(|this, _, _, cx| this.goes_to_the_edits_of_now(cx)));
        let title = SharedString::from(say::line::edits_of_this(hour(shown.at)));
        let head = h_flex()
            .flex_none()
            .w_full()
            .h(size::ROW_XL)
            .px(space::S5)
            .gap(space::S3)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .font_medium()
                    .child(title),
            )
            .child(back);
        let body = v_flex()
            .id(ids::EDITS_OF_A_REQUEST)
            .size_full()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.goes_to_the_edits_of_now(cx);
                }
            }))
            .child(head)
            .child(
                div()
                    .id(ids::EDITS_OF_A_REQUEST_LIST)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(files(&shown, cx)),
            )
            .test_support();
        Some(body.into_any_element())
    }

    fn goes_to_the_edits_of_now(&self, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.shows_the_edits_of_now(cx));
    }
}

fn files(shown: &OfRequest, cx: &Context<Panel>) -> Vec<AnyElement> {
    let told = |words: &'static str| vec![quiet(words, cx).into_any_element()];
    match &shown.edits {
        Read::Goes => Vec::new(),
        Read::Failed => told(say::broke::edits_not_read()),
        Read::Done(files) if files.is_empty() => told(say::line::no_file_changed()),
        Read::Done(files) => {
            let left = files.len().saturating_sub(token::MOST_FILES);
            let more = (left > 0).then(|| {
                let told = say::commits::files_not_shown(left);
                div().p(space::S5).child(told).into_any_element()
            });
            let files = files.iter().take(token::MOST_FILES);
            files.map(|file| changed(file, cx)).chain(more).collect()
        }
    }
}
