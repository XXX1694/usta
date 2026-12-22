mod asker;
mod body;
mod face;
mod held;
mod keys;
mod permission;
mod question;

pub(crate) use face::{Face, actions, face};
pub(crate) use held::Held;
pub(super) use held::{HeldCards, room};
pub(super) use permission::permission;
pub(super) use question::question;

use ade_core::TraceEvent;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, TestSupportExt, div};

use super::items::hour;
use super::sheet::{Sheet, note, rule};
use crate::fill;
use crate::surface::Card as _;
use crate::tokens::{Type, face as letter, sheet, size, space};

const WAITS: &str = "Needs you";
const IN_TERMINAL: &str = "The answer is now given in the terminal";

fn moved(id: ElementId, cx: &App) -> AnyElement {
    quiet(id, IN_TERMINAL, cx)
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

fn slip(cx: &App) -> Div {
    v_flex()
        .relative()
        .ml(-sheet::SLIP)
        .pl(sheet::SLIP)
        .mr(-sheet::SLIP_END)
        .pr(sheet::SLIP_END)
        .pt(space::S4)
        .pb(space::S5)
        .gap(space::S3)
        .slip(cx)
}

fn title_line(title: impl Into<SharedString>) -> Div {
    div().w_full().type_title().child(title.into())
}

fn waits(waiting: bool, cx: &App) -> Div {
    rule(if waiting {
        fill::waiting(cx)
    } else {
        cx.theme().input
    })
    .top(space::S5)
    .bottom(space::S5)
    .left(sheet::SLIP - sheet::RULE_HANG)
}

pub(super) fn beside(event: &TraceEvent, sheet: Sheet, cx: &App) -> Option<AnyElement> {
    let line = size::HEADLINE;
    sheet.annotated().then(|| {
        v_flex()
            .pt(space::S4)
            .pr(sheet::SLIP - sheet::GAP + space::S4)
            .items_end()
            .child(note(WAITS, letter::TITLE, line, fill::waiting(cx)))
            .child(hour(event, size::META_LINE, letter::NOTE, cx))
            .into_any_element()
    })
}
