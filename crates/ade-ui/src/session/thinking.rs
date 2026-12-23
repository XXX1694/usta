use std::time::{Duration, Instant};

use ade_core::{AgentStatus, SessionId, TaskSession, Toil};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use super::sheet::Sheet;
use crate::craft::{clock, shimmer, verb};
use crate::ids;
use crate::motion::now;
use crate::pulse::in_time;
use crate::tokens::{Type, mix, motion, size, space};
use crate::widgets::toiling_mark;

const BRIGHT_TINT: f32 = 0.3;
const STILL: &str = "Working";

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
            let worked = self.working.remove(&session.id).is_some();
            if worked && session.agent_status == AgentStatus::ReadyForReview {
                self.finished.insert(session.id, now(cx));
            }
            return None;
        }
        self.finished.remove(&session.id);
        Some(*self.working.entry(session.id).or_insert_with(|| now(cx)))
    }
}

pub(super) fn thinking_bar(
    session: &TaskSession,
    since: Option<Instant>,
    counted: Option<String>,
    way: Option<AnyElement>,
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
    let activity = session.activity.clone().map(|told| counted.unwrap_or(told));
    let crew = activity.clone().filter(|_| session.waits_for_subagents);
    let doing = activity.filter(|_| crew.is_none());
    let at_work = if calm { STILL } else { verb(elapsed) };
    let label = SharedString::from(crew.clone().or(doing.clone()).unwrap_or_default());
    let word = SharedString::from(crew.unwrap_or_else(|| format!("{at_work}…")));
    let base = theme.muted_foreground;
    let bright = mix(theme.foreground, theme.ring, BRIGHT_TINT);
    let said = div().flex_none().font_medium();
    let said = if calm {
        said.child(word).into_any_element()
    } else {
        in_time(motion::SHIMMER, move |at| {
            let said = said.child(shimmer(word, base, bright, at));
            said.into_any_element()
        })
        .into_any_element()
    };
    let clock = SharedString::from(clock(elapsed));
    let (beside, inline) = sheet.placed(sign_of_life(session, cx));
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
        .aria_label(label)
        .children(way)
        .test_support();
    Some(sheet.row(beside, line).into_any_element())
}

pub(super) fn sign_of_life(session: &TaskSession, cx: &App) -> AnyElement {
    h_flex()
        .h(size::ROW)
        .child(beside_mark(session, cx))
        .into_any_element()
}

fn beside_mark(session: &TaskSession, cx: &App) -> AnyElement {
    toiling_mark(
        session.agent,
        Toil::of(session.activity.as_deref()),
        size::MARK,
        ids::thinking(session.id),
        cx,
    )
}
