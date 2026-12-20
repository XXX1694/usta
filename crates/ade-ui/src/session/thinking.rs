use std::time::Instant;

use ade_core::{AgentStatus, TaskSession};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnimationExt, AnyElement, App, SharedString, TestSupportExt, div};

use crate::craft::{clock, shimmer, verb};
use crate::ids;
use crate::motion::{now, ticker};
use crate::tokens::{Type, mix, motion, space};
use crate::widgets::agent_mark;

const BRIGHT_TINT: f32 = 0.3;

pub(super) fn thinking_bar(
    session: &TaskSession,
    since: Option<Instant>,
    cx: &App,
) -> Option<AnyElement> {
    if session.agent_status != AgentStatus::Working {
        return None;
    }
    let theme = cx.theme();
    let calm = cx.reduce_motion();
    let elapsed = since
        .map(|since| now(cx).saturating_duration_since(since))
        .unwrap_or_default();
    let word = SharedString::from(format!("{}…", verb(elapsed)));
    let base = theme.muted_foreground;
    let bright = mix(theme.foreground, theme.ring, BRIGHT_TINT);
    let said = div().flex_none().font_medium();
    let said = if calm {
        said.child(word).into_any_element()
    } else {
        said.with_animation(
            ids::verb(session.id),
            ticker(motion::SHIMMER),
            move |said, at| said.child(shimmer(word.clone(), base, bright, at)),
        )
        .into_any_element()
    };
    Some(
        h_flex()
            .id(ids::SESSION_THINKING)
            .px(space::S2)
            .gap(space::S2)
            .type_meta()
            .text_color(base)
            .child(agent_mark(
                session.agent,
                AgentStatus::Working,
                true,
                ids::thinking(session.id),
                cx,
            ))
            .child(said)
            .when(!calm, |bar| {
                bar.child(div().flex_none().child(SharedString::from(clock(elapsed))))
            })
            .children(session.activity.clone().map(|activity| {
                div()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(format!("· {activity}")))
            }))
            .test_support()
            .into_any_element(),
    )
}
