use ade_core::SessionId;
use ade_git::why::{Group, Reason};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div};

use crate::cockpit::hour;
use crate::commits::changed;
use crate::fill;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, space};
use crate::trouble::GO_ON;
use crate::widgets::empty_state;

const MOST_FILES: usize = 40;

fn named(note: &str) -> String {
    match note {
        GO_ON => say::session::went_on().to_owned(),
        note => note.to_owned(),
    }
}

fn told(reason: &Reason) -> (String, Option<String>) {
    match reason {
        Reason::Message(message) => (named(&message.note), Some(hour(message.taken_at))),
        Reason::Meanwhile(message) => (say::why::meanwhile(named(&message.note)), None),
        Reason::Person(Some(message)) => (say::why::by_you_after(named(&message.note)), None),
        Reason::Person(None) => (say::why::by_you().to_owned(), None),
        Reason::Before => (say::why::was_here().to_owned(), None),
        Reason::NotKnown => (say::why::others_not_known().to_owned(), None),
    }
}

fn group(at: usize, group: &Group, left: usize, cx: &App) -> AnyElement {
    let (title, time) = told(&group.reason);
    let ink = match group.reason {
        Reason::Message(_) => cx.theme().foreground,
        _ => cx.theme().muted_foreground,
    };
    v_flex()
        .id(ids::why_group(at))
        .w_full()
        .pt(space::S5)
        .child(
            h_flex()
                .w_full()
                .px(space::S5)
                .pb(space::S2)
                .gap(space::S3)
                .items_start()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .type_chapter()
                        .font_medium()
                        .text_color(ink)
                        .child(SharedString::from(title)),
                )
                .children(time.map(|time| {
                    div()
                        .flex_none()
                        .type_note()
                        .text_color(fill::idle(cx))
                        .child(SharedString::from(time))
                })),
        )
        .children(group.files.iter().take(left).map(|file| changed(file, cx)))
        .test_support()
        .into_any_element()
}

pub(super) fn groups(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> AnyElement {
    let known = panel.review.reasons.groups.as_ref();
    let known = known.filter(|(of, ..)| *of == session);
    let Some(groups) = known.and_then(|(_, _, groups)| groups.clone()) else {
        return empty_state(say::why::reading().to_owned(), None, cx).into_any_element();
    };
    let mut left = MOST_FILES;
    let rows = groups.iter().enumerate().map(|(at, one)| {
        let shown = left;
        left = left.saturating_sub(one.files.len());
        group(at, one, shown, cx)
    });
    let rows: Vec<AnyElement> = rows.collect();
    v_flex()
        .id(ids::WHY_GROUPS)
        .size_full()
        .overflow_y_scroll()
        .pb(space::S6)
        .children(rows)
        .test_support()
        .into_any_element()
}
