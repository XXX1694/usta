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

use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, TestSupportExt, div};

use super::sheet::{Sheet, note};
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
        .mx(-sheet::SLIP)
        .px(sheet::SLIP)
        .pt(space::S4)
        .pb(space::S3)
        .gap(space::S3)
        .slip(cx)
}

fn title_line(waiting: bool, title: impl Into<SharedString>, cx: &App) -> Div {
    let ink = if waiting {
        fill::waiting(cx)
    } else {
        cx.theme().input
    };
    div()
        .relative()
        .w_full()
        .child(
            div()
                .absolute()
                .top(space::S1)
                .bottom(space::S1)
                .left(-sheet::RULE_HANG)
                .w(sheet::RULE)
                .rounded_full()
                .bg(ink),
        )
        .child(div().w_full().type_title().child(title.into()))
}

pub(super) fn beside(asker: String, sheet: Sheet, cx: &App) -> Option<AnyElement> {
    let line = size::HEADLINE;
    sheet.annotated().then(|| {
        v_flex()
            .pt(space::S4)
            .pr(sheet::SLIP - sheet::GAP + space::S4)
            .items_end()
            .child(note(WAITS, letter::TITLE, line, fill::waiting(cx)))
            .child(note(
                asker,
                letter::NOTE,
                size::META_LINE,
                cx.theme().muted_foreground,
            ))
            .into_any_element()
    })
}
