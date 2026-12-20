use crate::widgets::Idle as _;
use ade_core::{ContextUsage, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, SharedString, Stateful, TestSupportExt, div, relative,
};

use super::SessionView;
use super::controls::Room;
use super::slash::COMMANDS;
use crate::format;
use crate::ids;
use crate::tokens::{TRACK_MIX, Type, mix, size, space, width};

const COMPACT_AT: u8 = 70;
const CONTEXT: &str = "Context";
const COMPACT: &str = "Compact";
const COMPACT_HINT: &str = "The context is filling up: /compact";

pub(super) fn usage_line(
    session: &TaskSession,
    enabled: bool,
    room: Room,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let mut parts = Vec::new();
    let full = session
        .context
        .is_some_and(|context| context.percent() >= COMPACT_AT);
    if let Some(plan) = session.plan {
        parts.push(format!("5h {}%", plan.five_hour_percent));
        parts.push(format!("Week {}%", plan.weekly_percent));
    }
    let plan = parts.join(" · ");
    let folded = room == Room::Tight && session.context.is_some();
    (session.context.is_some() || !parts.is_empty()).then(|| {
        h_flex()
            .id(ids::USAGE_LINE)
            .flex_none()
            .justify_end()
            .gap(space::S2)
            .px(space::S1)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .when(full, |line| {
                line.child(
                    Button::new(ids::USAGE_COMPACT)
                        .ghost()
                        .icon(IconName::Layers)
                        .label(COMPACT)
                        .idle(cx, !enabled)
                        .tooltip(COMPACT_HINT)
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.run_command(COMMANDS[0].text, cx);
                        })),
                )
            })
            .children(session.context.map(|context| {
                let tucked = (folded && !plan.is_empty()).then(|| plan.clone());
                context_bar(context, full, !folded, tucked, cx).test_support()
            }))
            .when(!parts.is_empty() && !folded, |line| {
                let lead = if session.context.is_some() { "· " } else { "" };
                line.child(div().child(SharedString::from(format!("{lead}{plan}"))))
            })
            .test_support()
            .into_any_element()
    })
}

pub(super) fn status_line(
    status: Option<AnyElement>,
    usage: Option<AnyElement>,
) -> Option<AnyElement> {
    if status.is_none() && usage.is_none() {
        return None;
    }
    Some(
        h_flex()
            .w_full()
            .gap(space::S2)
            .child(div().flex_1().min_w_0().overflow_hidden().children(status))
            .children(usage)
            .into_any_element(),
    )
}

pub fn context_bar(
    context: ContextUsage,
    full: bool,
    labelled: bool,
    plan: Option<String>,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let groove = mix(theme.background, theme.muted_foreground, TRACK_MIX);
    let share = f32::from(context.percent().min(100)) / 100.0;
    h_flex()
        .id(ids::USAGE_CONTEXT)
        .flex_none()
        .gap(space::S2)
        .when(labelled, |bar| bar.child(CONTEXT))
        .child(
            div()
                .w(width::CONTEXT_BAR)
                .h(size::TRACK)
                .rounded(size::TRACK)
                .bg(groove)
                .child(
                    div()
                        .h_full()
                        .w(relative(share))
                        .rounded(size::TRACK)
                        .bg(if full { theme.warning } else { theme.primary }),
                ),
        )
        .child(SharedString::from(format!(
            "{} / {}",
            format::tokens(context.used_tokens),
            format::tokens(context.window_tokens)
        )))
        .tooltip(move |window, cx| {
            let mut text = format!("Context {}% full", context.percent());
            if let Some(plan) = &plan {
                text.push_str(" · ");
                text.push_str(plan);
            }
            Tooltip::new(text).build(window, cx)
        })
}
