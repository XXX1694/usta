use std::time::{Duration, Instant};

use ade_core::{AgentStatus, SessionId, TaskSession, TimelineItem, Toil, time};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::sheet::Sheet;
use crate::craft::{clock, shimmer, verb};
use crate::fill;
use crate::ids;
use crate::motion::{entering, now, progress};
use crate::pulse::in_time;
use crate::tokens::{Type, motion, size, space};
use crate::widgets::{still_mark, toiling_mark};

const STILL: &str = "Working";

#[derive(Clone, Copy, Debug)]
pub(super) struct Finished {
    at: Instant,
    took: Duration,
}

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

    pub(super) fn note_the_end(&mut self, session: &TaskSession, cx: &App) {
        let id = session.id;
        if session.agent_status != AgentStatus::ReadyForReview {
            self.finished.remove(&id);
            return;
        }
        let was_seen = self.working.contains_key(&id) || self.finished.contains_key(&id);
        let state = self.cockpit.read(cx).state();
        let items = state.timeline(id).map_or(&[][..], |told| told.items());
        let asked = items.iter().rev().find_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event.started_at),
            _ => None,
        });
        let took = asked.and_then(|asked| (time::now() - asked).to_std().ok());
        if let Some(took) = took.filter(|_| was_seen) {
            let took = Duration::from_secs(took.as_secs());
            let at = now(cx);
            self.finished.entry(id).or_insert(Finished { at, took });
        }
    }

    pub(super) fn finished(&self, session: &TaskSession) -> Option<Finished> {
        let is_over = session.agent_status == AgentStatus::ReadyForReview;
        self.finished.get(&session.id).copied().filter(|_| is_over)
    }

    pub(super) fn working_since(&mut self, session: &TaskSession, cx: &App) -> Option<Instant> {
        if session.agent_status != AgentStatus::Working {
            self.working.remove(&session.id);
            return None;
        }
        Some(*self.working.entry(session.id).or_insert_with(|| now(cx)))
    }
}

pub(super) fn thinking_bar(
    session: &TaskSession,
    since: Option<Instant>,
    counted: Option<String>,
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
    let doing = counted.or_else(|| session.activity.clone());
    let word = SharedString::from(doing.unwrap_or_else(|| match calm {
        true => STILL.to_owned(),
        false => format!("{}…", verb(elapsed)),
    }));
    let (quiet, bright) = (theme.muted_foreground, theme.foreground);
    let said = div().min_w_0().truncate();
    let label = word.clone();
    let said = if calm {
        said.child(word).into_any_element()
    } else {
        in_time(motion::LIGHT, move |at| {
            let lit = motion::lit(at);
            said.child(shimmer(word, quiet, bright, lit))
                .into_any_element()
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
        .text_color(quiet)
        .children(inline)
        .child(said)
        .when(!calm, |line| {
            line.child(
                div()
                    .flex_none()
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(clock),
            )
        })
        .aria_label(label)
        .test_support();
    Some(sheet.row(beside, line).into_any_element())
}

pub(super) fn done_line(
    session: &TaskSession,
    finished: Finished,
    sheet: Sheet,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let proud = progress(true, Some(finished.at), motion::PRIDE, window, cx);
    let mark = still_mark(session.agent, AgentStatus::ReadyForReview, proud, cx);
    let sign = h_flex()
        .h(size::ROW)
        .w(size::MARK)
        .justify_center()
        .child(mark)
        .into_any_element();
    let (beside, inline) = sheet.placed(sign);
    let told = SharedString::from(format!("Done in {}", clock(finished.took)));
    let line = h_flex()
        .id(ids::SESSION_DONE)
        .w_full()
        .h(size::ROW)
        .gap(space::S3)
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .children(inline)
        .child(div().flex_none().child(told.clone()))
        .aria_label(told)
        .test_support();
    let line = entering(line, ids::SESSION_DONE.into(), cx);
    sheet.row(beside, line).into_any_element()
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
