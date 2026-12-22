use crate::widgets::Idle as _;
use ade_core::{ContextUsage, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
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

const COMPACT_AT: u8 = 70;
const COMPACT: &str = "Compact";
const COMPACT_HINT: &str = "The context is filling up: /compact";

pub(super) fn context(
    session: &TaskSession,
    enabled: bool,
    room: Room,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let context = session.context?;
    let compact = fills_up(context).then(|| {
        compact_button(context, room, cx)
            .idle(cx, !enabled)
            .tooltip(COMPACT_HINT)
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
                line.child(context_figure(context, room, cx).test_support())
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
    let button = Button::new(ids::USAGE_COMPACT)
        .ghost()
        .icon(IconName::Layers);
    match room {
        Room::Roomy => button.label(COMPACT),
        Room::Snug => button,
        Room::Tight => button
            .label(format!("{}%", context.percent()))
            .text_color(cx.theme().warning),
    }
}

pub fn context_figure(context: ContextUsage, room: Room, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let percent = context.percent();
    let figure = if room == Room::Roomy {
        format!(
            "{} of {}",
            format::tokens(context.used_tokens),
            format::tokens(context.window_tokens)
        )
    } else {
        format!("{percent}%")
    };
    div()
        .id(ids::USAGE_CONTEXT)
        .flex_none()
        .px(space::S2)
        .type_meta()
        .tabular()
        .text_color(if fills_up(context) {
            theme.warning
        } else {
            fill::idle(cx)
        })
        .child(SharedString::from(figure))
        .tooltip(move |window, cx| {
            Tooltip::new(format!("Context {percent}% full")).build(window, cx)
        })
}
