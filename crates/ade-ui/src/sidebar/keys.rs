use ade_core::{ProjectId, SessionId};
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Context, Div, KeyDownEvent, Role, SharedString, Stateful, Window};

use super::Sidebar;
use super::lines::Line;
use crate::cockpit::GroupKey;
use crate::focus::Keyboard as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Spot {
    Group(GroupKey),
    Session(SessionId),
    Earlier(ProjectId, bool),
    More(ProjectId, bool),
    Quiet,
}

impl Spot {
    fn folds(self) -> bool {
        matches!(self, Spot::Group(_) | Spot::Earlier(..) | Spot::Quiet)
    }
}

impl Sidebar {
    pub(super) fn walk_along(&mut self, lines: &[Line], window: &Window, cx: &App) {
        let order = lines.iter().filter_map(Line::spot).collect();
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
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.walk.stand(spot);
                match spot {
                    Spot::Session(id) if event.modifiers().alt => {
                        this.cockpit.update(cx, |cockpit, cx| {
                            cockpit.close_projects(cx);
                            cockpit.open_beside(id, cx);
                        });
                    }
                    _ => this.press(spot, cx),
                }
            }))
            .when(self.walk.is_here(spot), |row| {
                row.child(self.walk.sight_in(&self.scroll))
            })
    }

    fn is_unfolded(&self, spot: Spot, cx: &App) -> bool {
        match spot {
            Spot::Group(GroupKey::Project(project)) => {
                let live = self.live_in(project, cx);
                self.holds(project, live, cx).open
            }
            Spot::Group(key) => !self.is_collapsed(key),
            Spot::Earlier(project, archived) => {
                self.cockpit.read(cx).earlier_unfolded(project, archived)
            }
            Spot::Quiet => self.quiet_unfolded,
            Spot::Session(_) | Spot::More(..) => false,
        }
    }

    pub(super) fn press(&mut self, spot: Spot, cx: &mut Context<Self>) {
        match spot {
            Spot::Group(GroupKey::Project(project)) if self.live_in(project, cx) == 0 => {
                let holds = self.holds(project, 0, cx);
                self.cockpit.update(cx, |cockpit, cx| match holds.earlier {
                    0 => {
                        cockpit.close_projects(cx);
                        cockpit.open_project(project, cx);
                    }
                    _ => cockpit.toggle_earlier(project, false, cx),
                });
            }
            Spot::Group(key) => self.toggle(key, cx),
            Spot::Quiet => {
                self.quiet_unfolded = !self.quiet_unfolded;
                cx.notify();
            }
            Spot::Session(id) => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.close_projects(cx);
                cockpit.reach_session(id, cx);
            }),
            Spot::Earlier(project, archived) => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.toggle_earlier(project, archived, cx);
            }),
            Spot::More(project, archived) => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.show_more_earlier(project, archived, cx);
            }),
        }
    }

    fn turned(&self, key: &str, here: Spot, cx: &App) -> Option<Spot> {
        let project = match here {
            Spot::Group(GroupKey::Project(project)) => Some(project),
            _ => None,
        };
        let holds = project.map(|id| self.holds(id, self.live_in(id, cx), cx));
        let is_empty = holds.is_some_and(|holds| !holds.anything());
        let earlier = holds.filter(|holds| holds.live && !holds.all && holds.earlier > 0);
        match (key, self.is_unfolded(here, cx)) {
            _ if is_empty => None,
            ("right", false) if here.folds() => Some(here),
            ("right", true) => earlier
                .and(project)
                .map(|project| Spot::Earlier(project, false)),
            ("left", true) => Some(here),
            _ => None,
        }
    }

    pub(super) fn walked(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "escape" {
            cx.stop_propagation();
            return self.leaves(cx);
        }
        if !self.walk.is_focused(window) {
            return;
        }
        let Some(here) = self.walk.here() else {
            return;
        };
        let turned = self.turned(key, here, cx);
        let above = || self.walk.before(Spot::folds);
        let moved = match (turned, key) {
            (Some(spot), _) => {
                self.press(spot, cx);
                true
            }
            (None, "left") => {
                let above = above();
                above.inspect(|above| self.walk.go(*above)).is_some()
            }
            _ => self.walk.step(key),
        };
        if moved {
            cx.stop_propagation();
            cx.notify();
        }
    }
}
