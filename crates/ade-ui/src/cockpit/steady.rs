use std::time::{Duration, Instant};

use ade_core::{ProjectId, SessionId, TaskSession};
use gpui_kit::{Context, Task};

use super::{Cockpit, CockpitState, GroupKey, SidebarGroup, sidebar_groups};
use crate::motion::now;
use crate::tokens::waits;

#[derive(Debug, PartialEq, Eq)]
struct Order {
    pinned: Vec<SessionId>,
    projects: Vec<ProjectId>,
    rows: Vec<(GroupKey, SessionId)>,
}

#[derive(Default)]
pub(super) struct Steady {
    order: Option<Order>,
    until: Option<Instant>,
    _lets_go: Option<Task<()>>,
}

fn projects_of(state: &CockpitState) -> Vec<ProjectId> {
    let projects = state.projects().iter();
    projects.map(|project| project.id).collect()
}

impl Order {
    fn of(state: &CockpitState, pinned: &[SessionId]) -> Self {
        let groups = sidebar_groups(state, pinned);
        let rows = groups.iter().flat_map(|group| {
            let sessions = group.sessions.iter();
            sessions.map(|session| (group.key, session.id))
        });
        Self {
            pinned: pinned.to_vec(),
            projects: projects_of(state),
            rows: rows.collect(),
        }
    }

    fn stands(&self, state: &CockpitState, pinned: &[SessionId]) -> bool {
        self.pinned == pinned && self.projects == projects_of(state)
    }

    fn has(&self, session: SessionId) -> bool {
        self.rows.iter().any(|(_, id)| *id == session)
    }

    fn laid<'a>(
        &self,
        state: &'a CockpitState,
        natural: Vec<SidebarGroup<'a>>,
        shown: Option<SessionId>,
    ) -> Vec<SidebarGroup<'a>> {
        let is_new = |session: &TaskSession| !self.has(session.id) && shown == Some(session.id);
        let within = |key: GroupKey| {
            let kept = self.rows.iter().filter(move |(of, _)| *of == key);
            let kept = kept.filter_map(|(_, id)| state.session(*id));
            kept.filter(move |session| !session.archived || key == GroupKey::Pinned)
        };
        let laid = GroupKey::in_order(state).filter_map(|key| {
            let same = natural.iter().find(|group| group.key == key);
            let newcomers = same
                .into_iter()
                .flat_map(|group| group.sessions.iter().copied());
            let newcomers = newcomers.filter(|session| is_new(session));
            SidebarGroup::of(state, key, within(key).chain(newcomers).collect())
        });
        laid.collect()
    }
}

impl Cockpit {
    pub fn listed_groups(&self) -> Vec<SidebarGroup<'_>> {
        let natural = sidebar_groups(&self.state, &self.pinned);
        let order = self.steady.order.as_ref();
        match order.filter(|order| order.stands(&self.state, &self.pinned)) {
            Some(order) => order.laid(&self.state, natural, self.shown_session()),
            None => natural,
        }
    }

    pub(super) fn is_held_in_the_list(&self, session: SessionId) -> bool {
        let order = self.steady.order.as_ref();
        order.is_some_and(|order| order.has(session))
    }

    pub fn hold_the_list(&mut self, cx: &mut Context<Self>) {
        let is_held = self.steady.order.as_ref();
        if !is_held.is_some_and(|order| order.stands(&self.state, &self.pinned)) {
            self.steady.order = Some(Order::of(&self.state, &self.pinned));
        }
        self.holds_for(waits::LIST_HOLDS, cx);
    }

    pub fn let_the_list_go(&mut self, cx: &mut Context<Self>) {
        if self.steady.order.is_some() {
            self.holds_for(waits::LIST_LETS_GO, cx);
        }
    }

    fn holds_for(&mut self, length: Duration, cx: &mut Context<Self>) {
        let until = now(cx) + length;
        let known = self.steady.until.replace(until);
        if known.is_some_and(|known| known <= until) {
            return;
        }
        self.steady._lets_go = Some(cx.spawn(async move |this, cx| {
            loop {
                let left = this.update(cx, |this, cx| this.steady_for(cx));
                match left {
                    Ok(Some(left)) => cx.background_executor().timer(left).await,
                    _ => return,
                }
            }
        }));
    }

    fn steady_for(&mut self, cx: &mut Context<Self>) -> Option<Duration> {
        let left = self.steady.until?.saturating_duration_since(now(cx));
        if !left.is_zero() {
            return Some(left);
        }
        let held = self.steady.order.take();
        self.steady.until = None;
        if held.is_some_and(|held| held != Order::of(&self.state, &self.pinned)) {
            cx.notify();
        }
        None
    }
}
