use std::time::Instant;

use ade_core::{AgentStatus, TaskSession};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnimationExt, AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use super::sheet::{Sheet, note};
use crate::craft::{clock, shimmer, verb};
use crate::ids;
use crate::motion::{now, ticker};
use crate::tokens::{Type, face, mix, motion, size, space};
use crate::widgets::agent_mark;

const BRIGHT_TINT: f32 = 0.3;

impl SessionView {
    pub(super) fn keep_the_clock(&mut self, working: bool, cx: &mut Context<Self>) {
        if !working || !cx.reduce_motion() || self.clock.is_some() {
            return;
        }
        self.clock = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::SECOND).await;
            this.update(cx, |this, cx| {
                this.clock = None;
                cx.notify();
            })
            .ok();
        }));
    }
}

pub(super) fn thinking_bar(
    session: &TaskSession,
    since: Option<Instant>,
    sheet: Sheet,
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
    let crew = session
        .activity
        .clone()
        .filter(|_| session.waits_for_subagents);
    let doing = session.activity.clone().filter(|_| crew.is_none());
    let word = SharedString::from(crew.unwrap_or_else(|| format!("{}…", verb(elapsed))));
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
    let mark = beside_mark(session, cx);
    let clock = SharedString::from(clock(elapsed));
    let beside = h_flex()
        .h(size::ROW)
        .gap(space::S2)
        .when(!calm && sheet.annotated(), |beside| {
            beside.child(note(clock.clone(), face::BODY, size::ROW, base))
        })
        .child(mark);
    let line = h_flex()
        .id(ids::SESSION_THINKING)
        .w_full()
        .h(size::ROW)
        .gap(space::S3)
        .type_body()
        .text_color(base)
        .when(!sheet.annotated(), |line| {
            line.child(beside_mark(session, cx))
        })
        .child(said)
        .when(!calm && !sheet.annotated(), |line| {
            line.child(div().flex_none().type_note().child(clock))
        })
        .children(doing.map(|doing| {
            div()
                .min_w_0()
                .truncate()
                .type_meta()
                .child(SharedString::from(doing))
        }))
        .test_support();
    Some(
        sheet
            .row(Some(beside.into_any_element()), line)
            .into_any_element(),
    )
}

fn beside_mark(session: &TaskSession, cx: &App) -> AnyElement {
    agent_mark(
        session.agent,
        AgentStatus::Working,
        true,
        ids::thinking(session.id),
        cx,
    )
}
