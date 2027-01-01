use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, KeyDownEvent, Role, SharedString, TestSupportExt, div};

use super::super::SessionView;
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::voice::{Spoken as _, Spot};
use crate::{fill, ids};

fn step(
    id: &'static str,
    icon: IconName,
    told: &'static str,
    by: isize,
    cx: &Context<SessionView>,
) -> Button {
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(icon)
        .tooltip(told)
        .accessibility_label(told)
        .on_click(cx.listener(move |view, _, _, cx| view.steps_through_the_found(by, cx)))
}

impl SessionView {
    pub(in crate::session) fn find_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let find = self.find.as_ref()?;
        let has_words = !find.words.read(cx).value().trim().is_empty();
        let is_known = has_words && find.search.is_some() && find.passages.is_some();
        let (at, all) = find.count();
        let found_nothing = is_known && all == 0;
        let told = match (is_known, found_nothing) {
            (false, _) => String::new(),
            (true, true) => say::composer::found_nothing().to_owned(),
            (true, false) => say::code::place_of(at, all),
        };
        let line = match found_nothing {
            true => cx.theme().danger,
            false => cx.theme().border,
        };
        let spot = Spot::line(ids::CHAT_FIND_WORDS, &find.words).sought();
        let words = Input::new(&find.words)
            .appearance(false)
            .small()
            .aria_label(say::composer::find_in_the_chat());
        let field = h_flex()
            .id(ids::CHAT_FIND_WORDS)
            .flex_1()
            .min_w_0()
            .border_b(layout::HAIRLINE)
            .border_color(line)
            .child(div().flex_1().min_w_0().child(words))
            .spoken_in_a_line(spot, cx)
            .test_support();
        let bar = h_flex()
            .id(ids::CHAT_FIND)
            .w_full()
            .h(size::ROW)
            .gap(space::S1)
            .capture_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && view.finds_no_more(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(field)
            .child(
                div()
                    .id(ids::CHAT_FIND_COUNT)
                    .flex_none()
                    .px(space::S2)
                    .type_note()
                    .tabular()
                    .role(Role::Status)
                    .aria_label(told.clone())
                    .text_color(fill::idle(cx))
                    .child(SharedString::from(told))
                    .test_support(),
            )
            .child(step(
                ids::CHAT_FIND_BEFORE,
                IconName::ChevronUp,
                say::code::place_before(),
                -1,
                cx,
            ))
            .child(step(
                ids::CHAT_FIND_AFTER,
                IconName::ChevronDown,
                say::code::next_place(),
                1,
                cx,
            ))
            .child(
                Button::new(ids::CHAT_FIND_CALLS)
                    .ghost()
                    .xsmall()
                    .icon(IconName::Plug)
                    .tooltip(say::called::only_the_calls())
                    .accessibility_label(say::called::only_the_calls())
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.shows_the_calls(window, cx);
                    })),
            )
            .child(
                Button::new(ids::CHAT_FIND_CLOSE)
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .tooltip(say::common::close())
                    .accessibility_label(say::common::close())
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.finds_no_more(window, cx);
                    })),
            )
            .test_support();
        Some(self.sheet().row(None, bar).flex_none().into_any_element())
    }
}
