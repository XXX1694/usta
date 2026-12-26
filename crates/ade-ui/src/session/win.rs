use std::time::{Duration, Instant};

use ade_core::forge::{PrId, PrState};
use ade_core::{AgentStatus, EventId, SessionId, TaskSession, time};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::sheet::Sheet;
use super::thinking::Finished;
use crate::berkut::{WING_LASTS, wing};
use crate::closed::Part;
use crate::craft::clock;
use crate::forge::name_of;
use crate::ids;
use crate::motion::{entering, now, progress};
use crate::offscreen;
use crate::tokens::{Type, size, space, waits};
use crate::widgets::still_mark;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Victory {
    Merged(PrId),
    Reached(DateTime<Utc>, Option<u64>),
    GreenAgain(EventId),
}

#[derive(Clone, Debug)]
pub(super) struct Win {
    of: Victory,
    since: Instant,
}

type Won = (Victory, DateTime<Utc>);

impl SessionView {
    fn merged_pr(&self, session: SessionId, cx: &App) -> Option<Won> {
        let known = self.cockpit.read(cx).pr_of(session)?;
        let seen = known.seen.as_ref()?;
        let is_merged = seen.state == PrState::Merged && Part::Links.is_open();
        is_merged.then(|| (Victory::Merged(seen.id.clone()), seen.changed_at))
    }

    fn reached(session: &TaskSession) -> Option<Won> {
        let end = session.goal_end.filter(|end| end.is_reached)?;
        Some((Victory::Reached(end.at, end.took_seconds), end.at))
    }

    fn green_again(
        &self,
        session: SessionId,
        asked: Option<DateTime<Utc>>,
        cx: &App,
    ) -> Option<Won> {
        let timeline = self.cockpit.read(cx).state().timeline(session)?;
        let green = timeline.recovered()?;
        if asked.is_some_and(|asked| green.started_at < asked) {
            return None;
        }
        let ended = green.finished_at.unwrap_or(green.started_at);
        Some((Victory::GreenAgain(green.id), ended))
    }

    pub(super) fn win_now(
        &mut self,
        session: &TaskSession,
        window: &Window,
        cx: &App,
    ) -> Option<Win> {
        let asked = self.asked_at(session.id, cx);
        let of_this_turn = |(_, at): &Won| asked.is_none_or(|asked| *at >= asked);
        let merged = self.merged_pr(session.id, cx).filter(of_this_turn);
        let won = merged.or_else(|| Self::reached(session).filter(of_this_turn));
        let (of, ended) = won.or_else(|| self.green_again(session.id, asked, cx))?;
        let known = self.life.wins.get(&session.id);
        if let Some(known) = known.filter(|known| known.of == of) {
            return Some(known.clone());
        }
        let age = (time::now() - ended).to_std().unwrap_or_default();
        if age > waits::A_WIN_IS_NEWS || !offscreen::is_looked_at(window) {
            return None;
        }
        let win = Win { of, since: now(cx) };
        self.life.wins.insert(session.id, win.clone());
        Some(win)
    }
}

pub(super) fn win_line(
    session: &TaskSession,
    (win, finished): (Win, Option<Finished>),
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let status = AgentStatus::ReadyForReview;
    let proud = progress(true, Some(win.since), WING_LASTS, window, cx);
    let passed = now(cx).saturating_duration_since(win.since);
    let theme = cx.theme();
    let is_open = passed < WING_LASTS && !cx.reduce_motion();
    let flies = is_open && sheet.annotated() && session.talks_in_the_chat();
    let sign = h_flex()
        .relative()
        .h(size::ROW)
        .w(size::MARK)
        .justify_center()
        .children(flies.then(|| wing(passed, theme.foreground, theme.background)))
        .child(still_mark(session.agent, status, proud, cx))
        .into_any_element();
    let (beside, inline) = sheet.placed(sign);
    let told = SharedString::from(match (&win.of, finished) {
        (Victory::Merged(pr), _) => say::pr::merged(name_of(pr)),
        (Victory::Reached(_, Some(took)), _) => {
            say::win::goal_reached_in(clock(Duration::from_secs(*took)))
        }
        (Victory::Reached(_, None), _) => say::win::goal_reached().to_owned(),
        (_, Some(finished)) => say::win::checks_again_in(clock(finished.took())),
        (_, None) => say::win::checks_again().to_owned(),
    });
    let line = h_flex()
        .id(ids::SESSION_WON)
        .w_full()
        .h(size::ROW)
        .gap(space::S3)
        .type_body()
        .text_color(theme.muted_foreground)
        .children(inline)
        .child(div().min_w_0().truncate().child(told.clone()))
        .aria_label(told)
        .test_support();
    let line = entering(line, ids::SESSION_WON.into(), cx);
    sheet.row(beside, line).into_any_element()
}
