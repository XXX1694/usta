use std::collections::HashMap;
use std::sync::Arc;

use ade_core::enclosed::opened;
use ade_core::{Changing, EventId, SessionId, TimelineItem, TraceEvent};
use gpui_kit::{App, Context, Window};

use super::SessionView;
use super::items::body_of;

#[derive(Default)]
pub(super) struct Changes(HashMap<SessionId, Changing>);

impl Changes {
    pub(super) fn of(&self, session: SessionId) -> Option<&Changing> {
        self.0.get(&session)
    }

    pub(super) fn put(&mut self, session: SessionId, changing: Changing) {
        self.0.insert(session, changing);
    }

    pub(super) fn take(&mut self, session: SessionId) -> Option<Changing> {
        self.0.remove(&session)
    }
}

impl SessionView {
    pub(super) fn changing(&self) -> Option<&Changing> {
        self.changes.of(self.shown?)
    }

    fn sent_message(&self, message: EventId, cx: &App) -> Option<Arc<TraceEvent>> {
        let timeline = self.cockpit.read(cx).state().timeline(self.shown?)?;
        timeline.event(message).cloned()
    }

    pub(super) fn is_the_last_message(&self, message: EventId, cx: &App) -> bool {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|session| state.timeline(session));
        let mut told = timeline
            .into_iter()
            .flat_map(|timeline| timeline.items().iter().rev());
        let last = told.find(|item| matches!(item, TimelineItem::Prompt(_)));
        last.is_some_and(|last| last.key() == message)
    }

    pub fn changes_a_message(
        &mut self,
        message: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((session, event)) = self.shown.zip(self.sent_message(message, cx)) else {
            return;
        };
        let (before, was_a_goal) = match self.changes.take(session) {
            Some(known) => (known.before, known.was_a_goal),
            None => (self.message(cx), self.goal.mode),
        };
        let changing = Changing {
            message,
            said_at: event.started_at,
            before,
            was_a_goal,
        };
        self.changes.put(session, changing);
        self.goal.mode = false;
        self.fills_the_field(body_of(&event).to_owned(), window, cx);
        self.focus_composer(window, cx);
    }

    pub(super) fn leaves_it_as_it_was(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let changing = self.shown.and_then(|session| self.changes.take(session));
        let Some(changing) = changing else {
            return false;
        };
        self.gives_back(changing, window, cx);
        true
    }

    pub(super) fn gives_the_draft_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let changing = self.shown.and_then(|session| self.changes.take(session));
        if let Some(changing) = changing {
            self.spend_enter_on_a_change(cx);
            self.gives_back(changing, window, cx);
        }
    }

    pub(super) fn gives_the_draft_back_to(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(changing) = self.changes.take(session) {
            let opened = opened(&changing.before);
            self.place_files(session, &opened.files, cx);
            let words = opened.words.to_owned();
            self.drafts.put(session, words, changing.was_a_goal);
            self.keep_unsent(session, cx);
        }
    }

    fn gives_back(&mut self, changing: Changing, window: &mut Window, cx: &mut Context<Self>) {
        self.goal.mode = changing.was_a_goal;
        self.fills_the_field(changing.before, window, cx);
    }

    fn fills_the_field(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.write(text, window, cx);
        self.recall = None;
        self.slash.closed = Some(self.composer.read(cx).value().to_string());
        if let Some(session) = self.shown {
            self.keep_unsent(session, cx);
        }
        cx.notify();
    }

    pub(super) fn stops_before_it_sends(&self, cx: &App) -> bool {
        let last = self
            .changing()
            .filter(|changing| self.is_the_last_message(changing.message, cx));
        let session = self.shown.filter(|_| last.is_some());
        session.is_some_and(|session| self.cockpit.read(cx).can_interrupt(session, cx))
    }

    pub(super) fn stops_and_sends(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let Some(session) = self.shown.filter(|_| !text.trim().is_empty()) else {
            return false;
        };
        let stopped = !self.is_being_asked(session, cx)
            && self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.interrupt(session, cx));
        match stopped {
            true => self.queue_first(session, text, cx),
            false => return self.queue_or_submit(text, false, cx),
        }
        true
    }
}
