use ade_core::asked::revealed;
use ade_core::{CallFeed, Shown, deeds};
use ade_words as say;
use ade_words::figures;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Selectable as _, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, KeyDownEvent, Role, SharedString, TestSupportExt, div};

use super::super::controls::Room;
use super::super::{SessionView, composer};
use crate::choice::{Hang, Options, choice};
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::widgets::row_icon;
use crate::{fill, ids};

const EVERY_SERVER: usize = 0;

const BETWEEN: &str = " · ";
const BEFORE: &str = "· ";

fn summed(shown: &Shown) -> Vec<String> {
    let lasted = u64::try_from(shown.lasted.num_milliseconds()).unwrap_or_default();
    let failed = (shown.failed > 0).then(|| say::called::so_many_failed(shown.failed));
    let lasted = (lasted > 0).then(|| say::called::lasted_in_all(figures::moment(lasted)));
    let parts = [
        Some(say::called::so_many_calls(shown.calls.len())),
        failed,
        lasted,
    ];
    parts.into_iter().flatten().collect()
}

fn yielding(parts: Vec<String>) -> impl Iterator<Item = impl IntoElement> {
    parts.into_iter().enumerate().map(|(at, part)| {
        let part = SharedString::from(match at {
            0 => part,
            _ => format!("{BEFORE}{part}"),
        });
        div()
            .flex_none()
            .whitespace_nowrap()
            .child(part.clone())
            .test_text(part)
    })
}

fn servers(feed: &CallFeed, chosen: Option<&str>, cx: &Context<SessionView>) -> Option<AnyElement> {
    let names: Vec<String> = feed.servers().into_iter().map(str::to_owned).collect();
    if names.len() < 2 {
        return None;
    }
    let at = chosen.and_then(|chosen| names.iter().position(|name| name == chosen));
    let current = at.map_or(EVERY_SERVER, |at| at + 1);
    let all: Vec<usize> = (EVERY_SERVER..=names.len()).collect();
    let named = names.clone();
    let options = Options::named(current, &all, move |option| match option {
        EVERY_SERVER => say::called::all_servers().to_owned(),
        option => revealed(&deeds::server(&named[option - 1])).into_owned(),
    });
    let view = cx.entity();
    let picks = choice(
        ids::CHAT_CALLS_SERVER,
        Hang::End,
        options,
        move |option, cx| {
            let server = option.checked_sub(1).and_then(|at| names.get(at)).cloned();
            view.update(cx, |view, cx| view.choose_the_server_of_calls(server, cx));
        },
        cx,
    );
    Some(div().flex_none().child(picks).into_any_element())
}

impl SessionView {
    pub(in crate::session) fn calls_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let calls = self.calls.as_ref()?;
        let feed = calls.read.as_deref();
        let parts = match feed {
            Some(feed) => summed(&feed.shown(&calls.chosen)),
            None => vec![say::called::reading_the_chat().to_owned()],
        };
        let told = parts.join(BETWEEN);
        let only_failed = calls.chosen.only_failed;
        let is_tight = composer::room(self.room.get() - layout::HEAD_TAKES) <= Room::Tight;
        let chosen = calls.chosen.server.as_deref();
        let sign = h_flex()
            .flex_none()
            .h(size::ROW)
            .text_color(fill::idle(cx))
            .child(row_icon(IconName::Plug))
            .into_any_element();
        let (beside, inline) = self.sheet().placed(sign);
        let bar = h_flex()
            .id(ids::CHAT_CALLS)
            .w_full()
            .h(size::ROW)
            .gap(space::S2)
            .capture_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && view.calls_no_more(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .children(inline)
            .child(
                h_flex()
                    .id(ids::CHAT_CALLS_COUNT)
                    .flex_1()
                    .min_w_0()
                    .h(size::BODY_LINE)
                    .flex_wrap()
                    .overflow_hidden()
                    .gap_x(space::S1)
                    .type_body()
                    .tabular()
                    .role(Role::Status)
                    .aria_label(told.clone())
                    .children(yielding(parts))
                    .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
                    .test_support(),
            )
            .children(feed.and_then(|feed| servers(feed, chosen, cx)))
            .child(
                Button::new(ids::CHAT_CALLS_FAILED)
                    .ghost()
                    .xsmall()
                    .map(|button| match is_tight {
                        true => button
                            .icon(IconName::TriangleAlert)
                            .tooltip(say::called::only_errors()),
                        false => button.label(say::called::only_errors()),
                    })
                    .accessibility_label(say::called::only_errors())
                    .selected(only_failed)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.only_the_failed_calls(!only_failed, cx);
                    })),
            )
            .child(
                Button::new(ids::CHAT_CALLS_CLOSE)
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .tooltip(say::called::back_to_the_chat())
                    .accessibility_label(say::called::back_to_the_chat())
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.calls_no_more(window, cx);
                    })),
            )
            .test_support();
        Some(self.sheet().row(beside, bar).flex_none().into_any_element())
    }
}
