mod doings;
mod face;
mod guests;
mod stands;
mod times;

pub(crate) use face::{Face, face};
pub(super) use stands::{Line, Stands, line, stands, waits_for_the_terminal};
pub(crate) use stands::{greeted, sign};

use ade_core::{Cause, EventId, SessionId, TimelineItem, TraceKind};
use chrono::{DateTime, Utc};
use gpui_kit::{AnyElement, App, Context, FocusHandle, Window};

use super::SessionView;
use super::hold::Foot;
use super::sheet::Sheet;

#[derive(Default)]
pub(super) struct NoticeState {
    turned: Option<DateTime<Utc>>,
    minutes: times::Minutes,
    hidden: Option<EventId>,
    types_there: bool,
    in_view: Option<SessionId>,
    first: Option<FocusHandle>,
}

impl NoticeState {
    pub(super) fn first_answer(&mut self, cx: &App) -> FocusHandle {
        let handle = || cx.focus_handle().tab_stop(true);
        self.first.get_or_insert_with(handle).clone()
    }
}

impl SessionView {
    pub(super) fn notice(
        &mut self,
        session: &ade_core::TaskSession,
        sheet: Sheet,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let stands = stands(self.cockpit.read(cx), session, cx)?;
        self.keep_the_minutes(session, cx);
        let trouble = session.trouble.as_ref();
        let opens_itself = trouble.is_some_and(|trouble| {
            matches!(
                trouble.cause,
                Cause::NotStarted | Cause::RanUnasked | Cause::RanAnother
            )
        });
        let is_turned = trouble.is_some_and(|trouble| self.notice.turned == Some(trouble.since));
        let is_open = opens_itself != is_turned;
        let written = !self.has_nothing_to_say(cx);
        Some(self.drawn(session, stands, is_open, written, sheet, cx))
    }

    fn note_the_keyboard(&mut self, window: &Window, cx: &Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        self.notice.types_there = cockpit.types_in_a_terminal(window, cx);
    }

    pub(super) fn types_in_a_terminal(&self) -> bool {
        self.notice.types_there
    }

    pub(super) fn foot_under(
        &mut self,
        session: &ade_core::TaskSession,
        folded: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> Foot {
        self.note_the_keyboard(window, cx);
        match stands(self.cockpit.read(cx), session, cx) {
            _ if folded => Foot::Folded,
            Some(_) => Foot::Noticed,
            None if self.cockpit.read(cx).along(session.id).is_some() => Foot::Noticed,
            None => Foot::Open,
        }
    }

    pub(super) fn is_told_below(&self, item: &TimelineItem, cx: &Context<Self>) -> bool {
        let TimelineItem::Error(event) = item else {
            return false;
        };
        let cockpit = self.cockpit.read(cx);
        let Some(session) = self.shown.and_then(|id| cockpit.state().session(id)) else {
            return false;
        };
        let is_last = cockpit
            .state()
            .timeline(session.id)
            .and_then(|timeline| timeline.items().last())
            .is_some_and(|last| last.key() == event.id);
        let is_the_trouble = session
            .trouble
            .as_ref()
            .is_some_and(|trouble| event.is_about(&trouble.cause.told()));
        event.kind == TraceKind::Error && is_last && is_the_trouble
    }

    fn hidden_row(&self, cx: &Context<Self>) -> Option<EventId> {
        let cockpit = self.cockpit.read(cx);
        let last = cockpit.state().timeline(self.shown?)?.items().last()?;
        self.is_told_below(last, cx).then(|| last.key())
    }

    pub(super) fn is_blank(&self) -> bool {
        self.list.item_count() <= usize::from(self.notice.hidden.is_some())
    }

    pub(super) fn hide_what_is_told_below(&mut self, cx: &Context<Self>) {
        let hidden = self.hidden_row(cx);
        if hidden != self.notice.hidden {
            if let Some(shown_again) = self.notice.hidden {
                self.expect_a_line(shown_again, cx);
            }
            self.notice.hidden = hidden;
            self.list.remeasure_items(0..self.list.item_count());
        }
    }

    pub(super) fn toggle_details(&mut self, since: DateTime<Utc>, cx: &mut Context<Self>) {
        self.notice.turned = match self.notice.turned {
            Some(turned) if turned == since => None,
            _ => Some(since),
        };
        cx.notify();
    }
}
