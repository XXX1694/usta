use std::time::{Duration, Instant};

use ade_core::{AgentStatus, SessionId, TaskSession};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnimationExt, AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use super::sheet::Sheet;
use crate::craft::{clock, shimmer, verb};
use crate::ids;
use crate::motion::{now, ticker};
use crate::tokens::{Type, mix, motion, size, space};
use crate::widgets::agent_mark;

const BRIGHT_TINT: f32 = 0.3;

impl SessionView {
    pub fn worked_for(&self, session: SessionId, cx: &App) -> Option<Duration> {
        let since = self.working.get(&session)?;
        Some(now(cx).saturating_duration_since(*since))
    }

    pub fn clock_from(&mut self, session: SessionId, worked: Duration, cx: &mut Context<Self>) {
        if let Some(since) = now(cx).checked_sub(worked) {
            self.working.insert(session, since);
            cx.notify();
        }
    }

    pub(super) fn working_since(&mut self, session: &TaskSession, cx: &App) -> Option<Instant> {
        if session.agent_status != AgentStatus::Working {
            self.working.remove(&session.id);
            return None;
        }
        Some(*self.working.entry(session.id).or_insert_with(|| now(cx)))
    }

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
    let clock = SharedString::from(clock(elapsed));
    let mark = h_flex()
        .h(size::ROW)
        .child(beside_mark(session, cx))
        .into_any_element();
    let (beside, inline) = sheet.placed(mark);
    let line = h_flex()
        .id(ids::SESSION_THINKING)
        .w_full()
        .h(size::ROW)
        .gap(space::S3)
        .type_body()
        .text_color(base)
        .children(inline)
        .child(said)
        .when(!calm, |line| {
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
    Some(sheet.row(beside, line).into_any_element())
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
