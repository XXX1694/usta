use ade_words as say;

use crate::widgets::Idle as _;
use ade_core::{Ability, Cause, ContextUsage, TaskSession};
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, Stateful, TestSupportExt, div};

use super::SessionView;
use super::controls::Room;
use super::slash::COMMANDS;
use crate::fill;
use crate::format;
use crate::ids;
use crate::tokens::{Type, space};
use crate::words::Words as _;

const COMPACT_AT: u8 = 70;

pub(super) fn context(
    session: &TaskSession,
    enabled: bool,
    room: Room,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let context = session.context?;
    let is_told_above = session
        .trouble
        .as_ref()
        .is_some_and(|trouble| trouble.cause == Cause::ContextFull);
    let compacts = session.can(Ability::Compacts);
    let compact = (compacts && fills_up(context) && !is_told_above).then(|| {
        compact_button(context, room, cx)
            .idle(cx, !enabled)
            .tooltip(say::session::context_is_filling_up())
            .on_click(cx.listener(|view, _, _, cx| {
                view.run_command(COMMANDS[0].text, cx);
            }))
    });
    Some(
        h_flex()
            .id(ids::USAGE_LINE)
            .flex_none()
            .gap(space::S1)
            .children(compact)
            .when(room > Room::Tight || !fills_up(context), |line| {
                line.child(figure_in(room, context, cx).test_support())
            })
            .test_support()
            .into_any_element(),
    )
}

fn fills_up(context: ContextUsage) -> bool {
    context.percent() >= COMPACT_AT
}

pub(super) fn is_full(session: &TaskSession) -> bool {
    session.context.is_some_and(fills_up)
}

pub fn compact_button(context: ContextUsage, room: Room, cx: &App) -> Button {
    let label = match room {
        Room::Least => format!("{}%", context.percent()),
        Room::Tight => named(context),
        _ => say::session::compact().to_owned(),
    };
    Button::new(ids::USAGE_COMPACT)
        .label(label)
        .word(cx.theme().foreground, cx)
}

pub(super) fn named(context: ContextUsage) -> String {
    say::session::context_share(context.percent())
}

pub fn context_figure(context: ContextUsage, cx: &App) -> Stateful<Div> {
    figure_in(Room::Tight, context, cx)
}

fn figure_in(room: Room, context: ContextUsage, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let whole = SharedString::from(say::session::tokens_of(
        format::tokens(context.used_tokens),
        format::tokens(context.window_tokens),
    ));
    div()
        .id(ids::USAGE_CONTEXT)
        .flex_none()
        .px(space::S2)
        .type_meta()
        .tabular()
        .text_color(if fills_up(context) {
            theme.foreground
        } else {
            fill::idle(cx)
        })
        .aria_label(named(context))
        .child(SharedString::from(match room {
            Room::Least => format!("{}%", context.percent()),
            _ => named(context),
        }))
        .tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx))
}
