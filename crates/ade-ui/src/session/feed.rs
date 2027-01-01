use ade_core::{AgentStatus, EventId, SessionId, Timeline, TimelineChange};
use gpui_kit::{App, Context, FollowMode, Window};

use super::SessionView;
use crate::cockpit::{CenterView, Change};
use crate::motion;

impl SessionView {
    pub(super) fn timeline_extent(&self, cx: &App) -> (usize, u64) {
        self.shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .map_or((0, 0), |timeline| (timeline.len(), timeline.trimmed()))
    }

    pub(super) fn follow_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let selected = cockpit.selected();
        let in_sight = cockpit.view() == CenterView::Session;
        self.look_at_the_cards(in_sight);
        if selected != self.shown {
            self.keep_draft(cx);
            self.recall = None;
            self.find = None;
            self.calls = None;
            if !self.trades_places(selected, cx) {
                self.begins_with(selected, cx);
            }
            self.effort.close();
            self.slash.closed = None;
            self.restore_draft(window, cx);
            self.cockpit.update(cx, |cockpit, _| {
                cockpit.goes_elsewhere_than_found(selected);
            });
        }
        self.leads_the_one_behind(cx);
        self.go_where_it_was_found(window, cx);
        cx.notify();
    }

    pub(super) fn begins_with(&mut self, session: Option<SessionId>, cx: &App) {
        self.shown = session;
        self.expanded.clear();
        self.whole_calls.clear();
        self.told_calls = Default::default();
        self.crews = Default::default();
        self.leaving.clear();
        self.last_seen = None;
        self.settling = None;
        self.sought = None;
        self.choices.clear();
        self.replied.clear();
        self.readings.clear();
        self.pastes.clear();
        self.arrivals = Default::default();
        self.hold = Default::default();
        self.figures = Default::default();
        self.restart_list(cx);
    }

    fn restart_list(&mut self, cx: &App) {
        let (length, trimmed) = self.timeline_extent(cx);
        self.trimmed = trimmed;
        self.steady.forgets();
        self.texts.begin_anew();
        self.list.reset(length);
        self.list.set_follow_mode(FollowMode::Tail);
        self.list.scroll_to_end();
    }

    fn sync_list(&mut self, cx: &App) {
        let (target, trimmed) = self.timeline_extent(cx);
        let pinned = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .map_or(0, Timeline::pinned_at_front);
        let dropped = usize::try_from(trimmed.saturating_sub(self.trimmed))
            .unwrap_or(usize::MAX)
            .min(self.list.item_count());
        self.trimmed = trimmed;
        if dropped > 0 {
            self.steady
                .shifts(&self.list, |list| list.splice(0..dropped, 0));
            self.remeasure(0, pinned + 1);
        }
        let current = self.list.item_count();
        if target > current {
            self.list.splice(current..current, target - current);
        } else if target < current {
            self.steady
                .shifts(&self.list, |list| list.splice(target..current, 0));
            self.remeasure(0, target);
        }
    }

    fn take_out(
        &mut self,
        item: EventId,
        from: usize,
        trimmed_before: u64,
        cx: &mut Context<Self>,
    ) {
        let Some(row) = self.row_now(from, trimmed_before) else {
            return;
        };
        if self.list.item_count() > self.timeline_extent(cx).0 {
            self.hold_the_text();
            self.steady
                .shifts(&self.list, |list| list.splice(row..row + 1, 0));
        }
        self.leaves_after(item, row, cx);
        self.remeasure(row.saturating_sub(1), usize::MAX);
    }

    pub(super) fn row_now(&self, at: usize, trimmed_before: u64) -> Option<usize> {
        let absolute = trimmed_before.checked_add(u64::try_from(at).ok()?)?;
        let row = usize::try_from(absolute.checked_sub(self.trimmed)?).ok()?;
        (row < self.list.item_count()).then_some(row)
    }

    pub(super) fn apply(&mut self, change: Change, window: &mut Window, cx: &mut Context<Self>) {
        if let Change::Timeline { session, .. } = change {
            self.drop_answered(session, window, cx);
            self.first_is_told(session, cx);
            self.find_follows(session, cx);
            self.calls_follow(session, cx);
        }
        match change {
            Change::Timeline {
                session,
                change,
                trimmed_before,
            } if Some(session) == self.shown => {
                if let TimelineChange::Moved { item, from, .. } = change {
                    self.take_out(item, from, trimmed_before, cx);
                }
                self.sync_list(cx);
                if let Some(row) = self.row_now(change.at(), trimmed_before) {
                    self.remeasure(row.saturating_sub(1), row + 2);
                    if let Some(lead) = self.crew_lead(row, cx) {
                        self.remeasure(lead, lead + 1);
                    }
                }
                if let TimelineChange::Added { at } = change {
                    self.arrived(at, trimmed_before, cx);
                }
            }
            Change::Session(session) => self.clock_work(session, cx),
            Change::AnswerLost(card) => {
                self.replied.remove(&card);
                self.remeasure(0, usize::MAX);
            }
            Change::SessionRemoved(session) => {
                self.drafts.forget(session);
                self.changes.take(session);
                self.shelf.forget(session);
                self.working.remove(&session);
                self.cards.forget_session(session);
                self.goal.active.remove(&session);
                self.forget_queue(session);
            }
            Change::TimelineTrimmed(session) if Some(session) == self.shown => {
                self.steady.shifts(&self.list, |_| ());
                self.sync_list(cx);
            }
            Change::EarlierRead(session) if Some(session) == self.shown => {
                self.show_what_was_before(cx);
            }
            Change::RuleCard(key) => self.the_rule_changed(key, cx),
            Change::SubagentsLeft(session) if Some(session) == self.shown => {
                self.remeasure(0, usize::MAX);
            }
            _ => {}
        }
    }

    fn remeasure(&self, from: usize, to: usize) {
        self.list
            .remeasure_items(from..to.min(self.list.item_count()));
    }

    fn clock_work(&mut self, id: SessionId, cx: &App) {
        let status = self.cockpit.read(cx).state().session(id);
        if status.is_some_and(|session| session.agent_status == AgentStatus::Working) {
            self.working.entry(id).or_insert_with(|| motion::now(cx));
            self.finished.remove(&id);
        } else {
            if let Some(session) = status.cloned() {
                self.note_the_end(&session, cx);
            }
            self.working.remove(&id);
        }
    }
}
