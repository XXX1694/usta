mod answered;
mod answers;
mod asker;
mod below;
mod body;
mod decision;
mod face;
mod faded;
mod field;
mod held;
mod keys;
mod notes;
mod permission;
mod plan;
mod question;
mod rest;
mod several;
mod spent;
mod stated;
mod steps;
mod tall;
mod trust;
mod worded;

pub(crate) use answers::Answers;
pub(super) use below::Towards;
pub(super) use decision::told_of;
pub(crate) use face::{Asks, Face, actions, face};
pub(crate) use held::Held;
pub(super) use held::{HeldCards, LastSeen, room};
pub(super) use permission::{allowed_command, permission};
pub(super) use question::question;

pub(crate) use rest::{Rest, aimed, not_yet, watched};
pub(super) use spent::Spent;

use ade_core::TraceEvent;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, TestSupportExt, div};

use super::items::hour;
use super::sheet::{Sheet, rule};
use crate::surface::{Card as _, beneath_what_waits};
use crate::tokens::{Type, face as letter, radius, sheet, size, space};
use crate::{fill, ids};

fn moved(id: ElementId, is_shown_elsewhere: bool, cx: &App) -> AnyElement {
    let where_to = match is_shown_elsewhere {
        true => say::phone::answer_there(),
        false => say::cards::moved_to_the_terminal(),
    };
    quiet(id, where_to, cx)
}

fn quiet(id: ElementId, text: impl Into<SharedString>, cx: &App) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
        .test_support()
        .into_any_element()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Stands {
    InTheFeed,
    Below,
}

fn below() -> Div {
    v_flex()
        .relative()
        .pt(space::S4)
        .pb(space::S2)
        .gap(space::S3)
}

pub(crate) fn slip(waiting: bool, cx: &App) -> Div {
    let frame = v_flex()
        .relative()
        .ml(-sheet::SLIP)
        .pl(sheet::SLIP)
        .mr(-sheet::SLIP_END)
        .pr(sheet::SLIP_END)
        .pt(space::S4)
        .pb(space::S5)
        .gap(space::S3);
    match waiting {
        true => frame.child(beneath_what_waits(ids::WAITING_CARD, radius::LG, true, cx)),
        false => frame.slip(cx).child(waits(false, cx)),
    }
}

fn title_line(title: impl Into<SharedString>) -> Div {
    div().w_full().type_title().child(title.into())
}

pub(crate) fn waits(waiting: bool, cx: &App) -> Div {
    rule(if waiting {
        fill::waiting(cx)
    } else {
        cx.theme().input
    })
    .top(space::S5)
    .bottom(space::S5)
    .left(sheet::SLIP - sheet::RULE_HANG)
}

pub(super) fn beside(
    event: &TraceEvent,
    sign: impl Into<Option<AnyElement>>,
    sheet: Sheet,
    cx: &App,
) -> Option<AnyElement> {
    sheet.has_a_lane().then(|| {
        v_flex()
            .pt(space::S4)
            .pr(space::S3)
            .items_end()
            .children(sign.into())
            .when(sheet.annotated(), |lane| {
                lane.child(hour(event, size::META_LINE.px(), letter::NOTE.px(), cx))
            })
            .into_any_element()
    })
}
