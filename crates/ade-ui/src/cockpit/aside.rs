use std::collections::HashSet;

use ade_core::{LastPage, PageMark, SessionId, StoreError, Timeline};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, CockpitState, Trouble};

const MOST_ROWS: usize = 1_500;
const MOST_EVENTS: usize = 3_000;
const MOST_ASIDE: usize = 600;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Extent {
    rows: usize,
    events: usize,
}

#[derive(Debug, Default)]
pub(super) struct Aside {
    in_columns: [Option<SessionId>; 2],
    is_stored: bool,
    shortened: HashSet<SessionId>,
}

fn most_of(limit: usize) -> usize {
    limit * 3 / 4
}

impl Extent {
    pub(super) fn of(timeline: &Timeline) -> Self {
        Self {
            rows: timeline.len(),
            events: timeline.held(),
        }
    }

    fn grown_since(self, before: Self) -> Self {
        Self {
            rows: self.rows.saturating_sub(before.rows),
            events: self.events.saturating_sub(before.events),
        }
    }

    fn cuts(self, timeline: &mut Timeline) -> bool {
        let is_long = timeline.len() > MOST_ROWS + self.rows;
        let is_heavy = timeline.holds_more_than(MOST_EVENTS + self.events);
        let shorter = is_long && timeline.keep_last(most_of(MOST_ROWS));
        let lighter = is_heavy && timeline.keep_events(most_of(MOST_EVENTS));
        shorter || lighter
    }
}

impl CockpitState {
    pub(super) fn looks_at(&mut self, in_columns: [Option<SessionId>; 2], is_stored: bool) {
        self.aside.in_columns = in_columns;
        self.aside.is_stored = is_stored;
    }

    pub(super) fn more_was_read(&mut self, id: SessionId, before: Extent) {
        let Some(timeline) = self.timelines.get(&id) else {
            return;
        };
        let more = Extent::of(timeline).grown_since(before);
        let read = self.read_back.entry(id).or_default();
        read.rows += more.rows;
        read.events += more.events;
    }

    pub(super) fn cut_the_beginning(&mut self, id: SessionId) -> bool {
        let is_aside = self.aside.is_stored && !self.aside.in_columns.contains(&Some(id));
        let read = self.read_back.get(&id).copied().unwrap_or_default();
        let Some(timeline) = self.timelines.get_mut(&id) else {
            return false;
        };
        let is_cut = match is_aside {
            true => {
                timeline.holds_more_than(MOST_ASIDE) && timeline.keep_events(most_of(MOST_ASIDE))
            }
            false => read.cuts(timeline),
        };
        if is_cut {
            self.read_back.remove(&id);
        }
        if is_cut && is_aside {
            timeline.forget_what_was_before();
            self.aside.shortened.insert(id);
        }
        is_cut
    }

    pub(super) fn forget_the_chat(&mut self, id: SessionId) {
        self.timelines.remove(&id);
        self.read_back.remove(&id);
        self.aside.shortened.remove(&id);
        self.teams.forget(id);
    }
}

impl Cockpit {
    pub(super) fn looks_at_the_front(&mut self) {
        let is_stored = self.store.is_some() && self.can_be_read_again();
        let in_columns = [self.selected, self.beside()];
        self.state.looks_at(in_columns, is_stored);
    }

    pub(super) fn read_what_was_before(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let is_wanted = self.state.aside.shortened.contains(&id);
        let mark = self.pages.begins_at(id).filter(|_| is_wanted);
        let Some((mark, store)) = mark.zip(self.store.clone()) else {
            return;
        };
        self.state.aside.shortened.remove(&id);
        let read = cx.background_spawn(async move { store.what_came_before(id, mark) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| this.tell_what_was_before(id, mark, read, cx))
                .ok();
        })
        .detach();
    }

    fn tell_what_was_before(
        &mut self,
        id: SessionId,
        mark: PageMark,
        read: Result<LastPage, StoreError>,
        cx: &mut Context<Self>,
    ) {
        if self.state.aside.shortened.contains(&id) {
            return;
        }
        match read {
            Ok(before) => {
                self.pages.learn_the_prompts(id, mark, &before);
                let (steps, outputs) = (before.steps, before.outputs);
                self.state
                    .know_what_was_before(id, Vec::new(), steps, outputs);
                cx.notify();
            }
            Err(error) => {
                self.state.aside.shortened.insert(id);
                self.store_failed(
                    &error,
                    Trouble::new(
                        "history",
                        say::cockpit::earlier_messages_could_not(),
                        say::cockpit::open_session_again_to(),
                    ),
                    cx,
                );
            }
        }
    }
}
