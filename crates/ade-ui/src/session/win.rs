use std::time::Instant;

use ade_core::{AgentKind, AgentStatus, EventId, TaskSession, time};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::sheet::Sheet;
use super::thinking::Finished;
use crate::berkut::{WING_LASTS, wing};
use crate::craft::clock;
use crate::ids;
use crate::motion::{entering, now, progress};
use crate::offscreen;
use crate::tokens::{Type, size, space, waits};
use crate::widgets::still_mark;

#[derive(Clone, Copy, Debug)]
pub(super) struct Win {
    id: EventId,
    since: Instant,
}

impl SessionView {
    pub(super) fn win_now(
        &mut self,
        session: &TaskSession,
        window: &Window,
        cx: &App,
    ) -> Option<Win> {
        let timeline = self.cockpit.read(cx).state().timeline(session.id)?;
        let green = timeline.recovered()?;
        let asked = self.asked_at(session.id, cx);
        if asked.is_some_and(|asked| green.started_at < asked) {
            return None;
        }
        let known = self.life.wins.get(&session.id);
        if let Some(known) = known.filter(|known| known.id == green.id) {
            return Some(*known);
        }
        let ended = green.finished_at.unwrap_or(green.started_at);
        let age = (time::now() - ended).to_std().unwrap_or_default();
        if age > waits::A_WIN_IS_NEWS || !offscreen::is_looked_at(window) {
            return None;
        }
        let win = Win {
            id: green.id,
            since: now(cx),
        };
        self.life.wins.insert(session.id, win);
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
    let flies = is_open && sheet.annotated() && session.agent == AgentKind::Claude;
    let sign = h_flex()
        .relative()
        .h(size::ROW)
        .w(size::MARK)
        .justify_center()
        .children(flies.then(|| wing(passed, theme.foreground, theme.background)))
        .child(still_mark(session.agent, status, proud, cx))
        .into_any_element();
    let (beside, inline) = sheet.placed(sign);
    let told = SharedString::from(match finished {
        Some(finished) => say::win::checks_again_in(clock(finished.took())),
        None => say::win::checks_again().to_owned(),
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
