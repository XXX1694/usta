use ade_core::{ProjectId, SessionId};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, KeyDownEvent, Role, SharedString, Stateful, Window};

use super::{Group, Sidebar};
use crate::cockpit::GroupKey;
use crate::focus::Keyboard as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spot {
    Group(GroupKey),
    Session(SessionId),
    Earlier(ProjectId, bool),
    More(ProjectId, bool),
}

impl Spot {
    fn folds(self) -> bool {
        matches!(self, Spot::Group(_) | Spot::Earlier(..))
    }
}

impl Sidebar {
    pub(super) fn lay_stops(&mut self, groups: &[Group], query: &str, window: &Window, cx: &App) {
        let order = groups
            .iter()
            .flat_map(|group| self.spots_of(group, query, cx))
            .collect();
        let open = self.cockpit.read(cx).shown_session().map(Spot::Session);
        let held = self.walk.holds(window, cx);
        self.walk.lay(order, open, held);
    }

    pub(super) fn walkable(
        &self,
        row: Stateful<Div>,
        spot: Spot,
        name: SharedString,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        row.relative()
            .role(Role::Button)
            .aria_label(name)
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.walk.stand(spot);
                this.press(spot, cx);
            }))
            .when(self.walk.is_here(spot), |row| {
                row.child(self.walk.sight_in(&self.scroll))
            })
    }

    fn spots_of(&self, group: &Group, query: &str, cx: &App) -> Vec<Spot> {
        let mut spots = vec![Spot::Group(group.key)];
        if !self.is_collapsed(group.key) {
            let sessions = group.sessions.iter();
            spots.extend(sessions.map(|session| Spot::Session(session.id)));
        }
        if let Some(project) = self.with_earlier(group, query) {
            spots.extend(self.earlier_spots(project, cx));
        }
        spots
    }

    fn earlier_spots(&self, project: ProjectId, cx: &App) -> Vec<Spot> {
        let view = self.cockpit.read(cx);
        let counts = [false, true].map(|archived| view.earlier_count(project, archived));
        if counts == [0, 0] {
            return Vec::new();
        }
        let shelf = |archived: bool, count: usize| {
            let sessions = view.earlier_sessions(project, archived);
            let more = !sessions.is_empty() && sessions.len() < count;
            let rows: Vec<Spot> = sessions
                .iter()
                .map(|session| Spot::Session(session.id))
                .chain(more.then_some(Spot::More(project, archived)))
                .collect();
            rows
        };
        let mut spots = vec![Spot::Earlier(project, false)];
        if !view.earlier_unfolded(project, false) {
            return spots;
        }
        spots.extend(shelf(false, counts[0]));
        if counts[1] > 0 {
            spots.push(Spot::Earlier(project, true));
            if view.earlier_unfolded(project, true) {
                spots.extend(shelf(true, counts[1]));
            }
        }
        spots
    }

    fn is_unfolded(&self, spot: Spot, cx: &App) -> bool {
        match spot {
            Spot::Group(key) => !self.is_collapsed(key),
            Spot::Earlier(project, archived) => {
                self.cockpit.read(cx).earlier_unfolded(project, archived)
            }
            Spot::Session(_) | Spot::More(..) => false,
        }
    }

    pub(super) fn press(&mut self, spot: Spot, cx: &mut Context<Self>) {
        match spot {
            Spot::Group(GroupKey::Project(project)) if self.is_empty(project, cx) => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_project(project, cx));
            }
            Spot::Group(key) => self.toggle(key, cx),
            Spot::Session(id) => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.reach_session(id, cx)),
            Spot::Earlier(project, archived) => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.toggle_earlier(project, archived, cx);
            }),
            Spot::More(project, archived) => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.show_more_earlier(project, archived, cx);
            }),
        }
    }

    fn is_empty(&self, project: ProjectId, cx: &App) -> bool {
        self.groups(&self.query(cx), cx)
            .iter()
            .any(|group| group.key == GroupKey::Project(project) && group.sessions.is_empty())
    }

    pub(super) fn walked(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.walk.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let Some(here) = self.walk.here() else {
            return;
        };
        let key = event.keystroke.key.as_str();
        let unfolded = self.is_unfolded(here, cx);
        let moved = match key {
            "right" if here.folds() && !unfolded => {
                self.press(here, cx);
                true
            }
            "left" if unfolded => {
                self.press(here, cx);
                true
            }
            "left" => match self.walk.before(Spot::folds) {
                Some(above) => {
                    self.walk.go(above);
                    true
                }
                None => false,
            },
            _ => self.walk.step(key),
        };
        if moved {
            cx.stop_propagation();
            cx.notify();
        }
    }
}
