use std::ops::Range;
use std::time::{Duration, Instant};

use ade_core::{AgentKind, AgentStatus, SessionId, TaskSession, TimelineItem, time};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::sheet::Sheet;
use crate::berkut::Shown;
use crate::craft::{clock, shimmer_of, verb};
use crate::fill;
use crate::ids;
use crate::motion::{entering, now, part_of, progress, said_anew};
use crate::pulse::in_time;
use crate::tokens::{Type, motion, size, space};
use crate::widgets::{living_mark, still_mark, waiting_mark};

const PLACE: &str = "chat";
const STEP: &str = "chat-step";

#[derive(Clone, Copy, Debug)]
pub(super) struct Finished {
    at: Instant,
    took: Duration,
}

impl Finished {
    pub(super) fn took(self) -> Duration {
        self.took
    }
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
        if !is_over(session.agent_status) {
            self.finished.remove(&id);
            return;
        }
        let was_seen = self.working.contains_key(&id) || self.finished.contains_key(&id);
        if let Some(took) = self.turn_took(id, cx).filter(|_| was_seen) {
            let at = now(cx);
            self.finished.entry(id).or_insert(Finished { at, took });
        }
    }

    pub(super) fn asked_at(&self, session: SessionId, cx: &App) -> Option<DateTime<Utc>> {
        let state = self.cockpit.read(cx).state();
        let mut items = state.timeline(session)?.items().iter().rev();
        items.find_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event.started_at),
            _ => None,
        })
    }

    pub(super) fn turn_took(&self, session: SessionId, cx: &App) -> Option<Duration> {
        let asked = self.asked_at(session, cx)?;
        let took = (time::now() - asked).to_std().ok()?;
        Some(Duration::from_secs(took.as_secs()))
    }

    pub(super) fn finished(&self, session: &TaskSession) -> Option<Finished> {
        let finished = self.finished.get(&session.id).copied();
        finished.filter(|_| is_over(session.agent_status))
    }

    pub(super) fn working_since(&mut self, session: &TaskSession, cx: &App) -> Option<Instant> {
        if session.agent_status != AgentStatus::Working {
            self.working.remove(&session.id);
            return None;
        }
        Some(*self.working.entry(session.id).or_insert_with(|| now(cx)))
    }
}

fn is_over(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::ReadyForReview | AgentStatus::Done)
}

fn does_now(session: &TaskSession) -> Option<String> {
    let doing = session.doing();
    match doing.filter(|_| session.agent == AgentKind::Claude) {
        Some(doing) => Some(doing.act.of_claude()),
        None => session.activity_said(),
    }
}

pub(super) fn thinking_bar(
    session: &TaskSession,
    elapsed: Duration,
    (counted, step): (Option<String>, Option<SharedString>),
    shown: Shown,
    sheet: Sheet,
    cx: &App,
) -> Option<AnyElement> {
    if session.agent_status != AgentStatus::Working {
        return None;
    }
    let theme = cx.theme();
    let calm = cx.reduce_motion();
    let word = counted.or_else(|| does_now(session));
    let word = SharedString::from(word.unwrap_or_else(|| match calm {
        true => say::status::working().to_owned(),
        false => say::status::verb(verb(elapsed)),
    }));
    let (quiet, bright) = (theme.muted_foreground, theme.foreground);
    let label = word.clone();
    let inks = (quiet, bright);
    let said = said_anew(
        ids::said_now(PLACE, session.id),
        word,
        move |word, shown, _| {
            let said = div().truncate();
            if calm {
                return said.child(part_of(word, &shown)).into_any_element();
            }
            in_time(motion::LIGHT, move |at| {
                let lit = motion::lit(at);
                said.child(shimmer_of(word, &shown, inks, lit))
                    .into_any_element()
            })
            .into_any_element()
        },
    )
    .on_the_beat()
    .min_w_0();
    let clock = SharedString::from(clock(elapsed));
    let (beside, inline) = sheet.placed(sign_of_life(session, shown, cx));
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
        .children(step.map(|step| {
            let truncated = |step, shown: Range<usize>, _| {
                let step = part_of(step, &shown);
                div().truncate().child(step).into_any_element()
            };
            said_anew(ids::said_now(STEP, session.id), step, truncated)
                .on_the_beat()
                .flex_1()
                .min_w_0()
                .text_color(fill::idle(cx))
        }))
        .aria_label(label)
        .test_support();
    Some(sheet.row(beside, line).into_any_element())
}

pub(super) fn waiting_line(
    session: &TaskSession,
    ((told, waited), lid): ((&'static str, Option<Duration>), f32),
    sheet: Sheet,
    cx: &App,
) -> AnyElement {
    let sign = h_flex()
        .h(size::ROW)
        .child(waiting_mark(session.agent, size::MARK.px(), lid, cx))
        .into_any_element();
    let (beside, inline) = sheet.placed(sign);
    let waited = waited.filter(|_| !cx.reduce_motion());
    let clock = waited.map(|waited| SharedString::from(clock(waited)));
    let line = h_flex()
        .id(ids::SESSION_WAITS)
        .w_full()
        .h(size::ROW)
        .gap(space::S3)
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .children(inline)
        .child(div().min_w_0().truncate().child(told))
        .when_some(clock, |line, clock| {
            line.child(
                div()
                    .flex_none()
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(clock),
            )
        })
        .aria_label(told)
        .test_support();
    sheet.row(beside, line).into_any_element()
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
    let told = SharedString::from(say::status::done_in(clock(finished.took)));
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

pub(super) fn sign_of_life(session: &TaskSession, shown: Shown, cx: &App) -> AnyElement {
    h_flex()
        .h(size::ROW)
        .child(living_mark(
            session.agent,
            shown,
            size::MARK.px(),
            ids::thinking(session.id),
            cx,
        ))
        .into_any_element()
}
