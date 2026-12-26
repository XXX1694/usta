mod looks;
mod taking;

use std::time::Instant;

use ade_core::{TaskSession, TimelineItem, time};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, Window, div};

use super::notice::{Line, line};
use super::sheet::Sheet;
use super::win::win_line;
use super::{SessionView, jump, thinking};
use crate::craft::clock;
use crate::ids;
use crate::motion::now;
use crate::shortcuts::NewSession;
use crate::tokens::{Type, size, space};
use crate::trouble::Act;
use crate::words::Words as _;

fn words(line: &Line) -> &'static str {
    match line {
        Line::Starting => say::status::starting(),
        Line::AgentStarts => say::guests::agent_is_starting(),
        Line::StillStarting(_) => say::status::still_starting(),
        Line::Ended => say::status::ended(),
        Line::StaysToRead => say::guests::stays_to_read(),
        Line::NeverBegun => say::status::never_begun(),
        Line::Taken => say::status::worktree_taken(),
        Line::Gone => say::status::worktree_gone(),
    }
}

impl SessionView {
    pub(super) fn status(
        &mut self,
        session: &TaskSession,
        since: Option<Instant>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let sheet = self.sheet();
        let since = since.map(|since| now(cx).saturating_duration_since(since));
        let elapsed = self.turn_took(session.id, cx).or(since).unwrap_or_default();
        let awaited = self.cockpit.read(cx).awaited();
        let counted = awaited.map(|awaited| awaited.of_claude());
        let shown = self.sign_now(session, cx);
        let said = (counted, self.step_beside(session, cx));
        let at_work = thinking::thinking_bar(session, elapsed, said, shown, sheet, cx);
        let notice = self.notice(session, sheet, cx);
        let along = match &notice {
            None => self
                .after_the_return(session, sheet, cx)
                .or_else(|| self.along(session, sheet, cx)),
            Some(_) => None,
        };
        let quiet = match (&at_work, &notice) {
            (None, None) => line(self.cockpit.read(cx), session, cx),
            _ => None,
        };
        if matches!(quiet, Some(Line::StillStarting(_))) {
            self.keep_the_clock(cx);
        }
        if at_work.is_some() && notice.is_none() {
            self.wait_for_news(session, cx);
        }
        let waits = match (&at_work, &notice) {
            (None, None) => self.waiting(session, sheet, window, cx),
            _ => None,
        };
        if waits.is_none() {
            self.eye_rests(session.id);
        }
        let rests = at_work.is_none() && notice.is_none() && quiet.is_none() && waits.is_none();
        let done = rests
            .then(|| self.done(session, sheet, window, cx))
            .flatten();
        let looks = rests.then(|| self.looks_line(session, sheet, cx)).flatten();
        let taking = self.taking_line(session, sheet, cx).filter(|_| rests);
        let broke = self.when_it_broke(session, rests, sheet, window, cx);
        let starts = matches!(quiet, Some(Line::Starting | Line::StillStarting(_)));
        if at_work.is_none() && !starts {
            self.sign_rests(session.id);
        }
        let quiet = quiet.map(|line| {
            let alive = starts.then(|| thinking::sign_of_life(session, shown, cx));
            sheet.row(alive, self.quiet_line(session, &line, cx))
        });
        h_flex()
            .relative()
            .w_full()
            .min_h(size::ROW)
            .child(
                v_flex()
                    .w_full()
                    .gap(space::S2)
                    .children(at_work)
                    .children(notice)
                    .children(along)
                    .children(waits)
                    .children(quiet)
                    .children(done)
                    .children(looks)
                    .children(taking)
                    .children(broke),
            )
            .children(jump::jump(self, cx))
    }

    fn done(
        &mut self,
        session: &TaskSession,
        sheet: Sheet,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let finished = self.finished(session);
        match (self.win_now(session, window, cx), finished) {
            (Some(win), _) => Some(win_line(session, (win, finished), sheet, window, cx)),
            (None, Some(done)) => Some(thinking::done_line(session, done, sheet, window, cx)),
            (None, None) => None,
        }
    }

    fn waiting(
        &mut self,
        session: &TaskSession,
        sheet: Sheet,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let view = self.cockpit.read(cx);
        if view.asks_at_rest(session.id) {
            let lid = self.lid_now(session.id, window, cx);
            let told = (say::signal::asks_you(), None);
            return Some(thinking::waiting_line(session, (told, lid), sheet, cx));
        }
        let timeline = view.state().timeline(session.id)?;
        let asked = match timeline.awaiting_user()? {
            TimelineItem::Permission(asked) | TimelineItem::Question(asked) => asked.started_at,
            _ => return None,
        };
        let waited = (time::now() - asked).to_std().unwrap_or_default();
        if !cx.reduce_motion() {
            self.keep_the_clock(cx);
        }
        let lid = self.lid_now(session.id, window, cx);
        let told = (say::status::waits_for_you(), Some(waited));
        Some(thinking::waiting_line(session, (told, lid), sheet, cx))
    }

    fn quiet_line(&self, session: &TaskSession, line: &Line, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let id = session.id;
        let act = match line {
            Line::Ended => Some(Act::Resume),
            Line::NeverBegun => Some(Act::StartAgain),
            Line::StaysToRead => Some(Act::NewSession),
            _ => None,
        };
        let spent = match line {
            Line::StillStarting(spent) => Some(clock(*spent)),
            _ => None,
        };
        let element = match act {
            Some(_) => ids::SESSION_ENDED,
            None => ids::SESSION_STARTING,
        };
        h_flex()
            .id(element)
            .w_full()
            .min_h(size::ROW)
            .gap(space::S2)
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(div().min_w_0().child(words(line)))
            .children(spent.map(|spent| div().type_note().child(SharedString::from(spent))))
            .child(div().flex_1())
            .children(act.map(|act| {
                Button::new(ids::SESSION_RESUME)
                    .label(act.label())
                    .word(theme.foreground, cx)
                    .on_click(
                        cx.listener(move |view, _, window: &mut Window, cx| match act {
                            Act::NewSession => window.dispatch_action(Box::new(NewSession), cx),
                            _ => view.resume(id, window, cx),
                        }),
                    )
            }))
            .test_support()
            .into_any_element()
    }
}
