use crate::widgets::Idle as _;
use ade_core::TaskSession;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use super::slash::COMMANDS;
use crate::ids;
use crate::tokens::{Type, space};

const COMPACT_AT: u8 = 70;
const COMPACT: &str = "Compact";
const COMPACT_HINT: &str = "The context is filling up: /compact";

pub(super) fn usage_line(
    session: &TaskSession,
    enabled: bool,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let mut parts = Vec::new();
    let mut full = false;
    if let Some(context) = session.context {
        full = context.percent() >= COMPACT_AT;
        parts.push(format!("Context {}%", context.percent()));
    }
    if let Some(plan) = session.plan {
        parts.push(format!("5h {}%", plan.five_hour_percent));
        parts.push(format!("Week {}%", plan.weekly_percent));
    }
    (!parts.is_empty()).then(|| {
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
            .child(div().child(SharedString::from(parts.join(" · "))))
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
