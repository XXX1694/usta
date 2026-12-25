use std::sync::Arc;

use ade_core::{Project, ProjectId, TaskSession};
use gpui_kit::{App, Pixels};

use super::keys::Spot;
use super::room::Placed;
use super::{Sidebar, row};
use crate::cockpit::{GroupKey, sidebar_groups};
use crate::tokens::{size, space, toc};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    Spot(Spot),
    Projects,
    Air(GroupKey),
}

#[derive(Clone)]
pub(super) enum Line {
    Label {
        key: GroupKey,
        title: String,
    },
    Projects,
    Project {
        project: Arc<Project>,
        holds: Holds,
    },
    Session {
        session: Arc<TaskSession>,
        height: Pixels,
    },
    Earlier {
        project: ProjectId,
        archived: bool,
        count: usize,
    },
    More {
        project: ProjectId,
        archived: bool,
    },
    Air(GroupKey),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Holds {
    pub(super) live: bool,
    pub(super) earlier: usize,
    pub(super) open: bool,
    pub(super) all: bool,
}

impl Holds {
    pub(super) fn anything(self) -> bool {
        self.live || self.earlier > 0
    }
}

impl Placed for Line {
    type Place = Place;

    fn place(&self) -> Place {
        match self {
            Self::Label { key, .. } => Place::Spot(Spot::Group(*key)),
            Self::Projects => Place::Projects,
            Self::Project { project, .. } => {
                Place::Spot(Spot::Group(GroupKey::Project(project.id)))
            }
            Self::Session { session, .. } => Place::Spot(Spot::Session(session.id)),
            Self::Earlier {
                project, archived, ..
            } => Place::Spot(Spot::Earlier(*project, *archived)),
            Self::More { project, archived } => Place::Spot(Spot::More(*project, *archived)),
            Self::Air(key) => Place::Air(*key),
        }
    }
}

impl Line {
    pub(super) fn spot(&self) -> Option<Spot> {
        match self.place() {
            Place::Spot(spot) => Some(spot),
            Place::Projects | Place::Air(_) => None,
        }
    }

    pub(super) fn height(&self) -> Pixels {
        match self {
            Self::Label { .. } | Self::Projects => toc::OVER_A_CAPTION + size::ROW_SM,
            Self::Session { height, .. } => *height,
            Self::Project { .. } | Self::Earlier { .. } | Self::More { .. } => size::ROW_SM.px(),
            Self::Air(_) => space::S2,
        }
    }
}

impl Sidebar {
    fn session_line(&self, session: &Arc<TaskSession>, cx: &App) -> Line {
        Line::Session {
            session: Arc::clone(session),
            height: row::height(session, self.cockpit.read(cx).state()),
        }
    }

    pub(super) fn holds(&self, project: ProjectId, live: bool, cx: &App) -> Holds {
        let view = self.cockpit.read(cx);
        let counts = [false, true].map(|archived| view.earlier_count(project, archived));
        let all = view.earlier_unfolded(project, false);
        Holds {
            live,
            earlier: counts.iter().sum(),
            open: match live {
                true => !self.is_collapsed(GroupKey::Project(project)),
                false => all,
            },
            all,
        }
    }

    fn shelf(&self, project: ProjectId, archived: bool, cx: &App) -> Vec<Line> {
        let view = self.cockpit.read(cx);
        let sessions = view.earlier_sessions(project, archived);
        let count = view.earlier_count(project, archived);
        let more = !sessions.is_empty() && sessions.len() < count;
        let rows = sessions
            .iter()
            .map(|session| self.session_line(session, cx));
        rows.chain(more.then_some(Line::More { project, archived }))
            .collect()
    }

    fn inside(&self, project: &Project, live: &[Arc<TaskSession>], cx: &App) -> Vec<Line> {
        let id = project.id;
        let holds = self.holds(id, !live.is_empty(), cx);
        if !holds.open {
            return Vec::new();
        }
        let view = self.cockpit.read(cx);
        let mut lines: Vec<Line> = live
            .iter()
            .map(|session| self.session_line(session, cx))
            .collect();
        if holds.all {
            let ended = view.earlier_count(id, false);
            if holds.live && holds.earlier > 0 {
                lines.push(Line::Earlier {
                    project: id,
                    archived: false,
                    count: ended,
                });
            }
            lines.extend(self.shelf(id, false, cx));
            let archived = view.earlier_count(id, true);
            if archived > 0 {
                lines.push(Line::Earlier {
                    project: id,
                    archived: true,
                    count: archived,
                });
                lines.extend(self.shelf(id, true, cx));
            }
        }
        if !lines.is_empty() {
            lines.push(Line::Air(GroupKey::Project(id)));
        }
        lines
    }

    fn labelled(
        &self,
        key: GroupKey,
        title: String,
        sessions: &[Arc<TaskSession>],
        cx: &App,
    ) -> Vec<Line> {
        let rows = sessions
            .iter()
            .filter(|_| !self.is_collapsed(key))
            .map(|session| self.session_line(session, cx));
        std::iter::once(Line::Label { key, title })
            .chain(rows)
            .collect()
    }

    pub(super) fn lines(&self, query: &str, cx: &App) -> Vec<Line> {
        let view = self.cockpit.read(cx);
        let (mut above, mut projects, mut other) = (Vec::new(), Vec::new(), Vec::new());
        for group in sidebar_groups(view.state(), view.pinned(), query) {
            let sessions: Vec<Arc<TaskSession>> = group.sessions.into_iter().cloned().collect();
            match group.key {
                GroupKey::Project(id) => {
                    let Some(project) = view.state().project(id).cloned() else {
                        continue;
                    };
                    let (holds, inside) = if query.is_empty() {
                        let holds = self.holds(id, !sessions.is_empty(), cx);
                        (holds, self.inside(&project, &sessions, cx))
                    } else {
                        (FOUND, self.found(&sessions, cx))
                    };
                    projects.push(Line::Project { project, holds });
                    projects.extend(inside);
                }
                key @ GroupKey::Other => other = self.labelled(key, group.title, &sessions, cx),
                key => above.extend(self.labelled(key, group.title, &sessions, cx)),
            }
        }
        if query.is_empty() || !projects.is_empty() || !other.is_empty() {
            above.push(Line::Projects);
        }
        above.extend(projects);
        above.extend(other);
        above
    }

    fn found(&self, sessions: &[Arc<TaskSession>], cx: &App) -> Vec<Line> {
        sessions
            .iter()
            .map(|session| self.session_line(session, cx))
            .collect()
    }

    pub(super) fn has_live(&self, project: ProjectId, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let groups = sidebar_groups(view.state(), view.pinned(), &self.query(cx));
        groups
            .iter()
            .any(|group| group.key == GroupKey::Project(project) && !group.sessions.is_empty())
    }
}

const FOUND: Holds = Holds {
    live: true,
    earlier: 0,
    open: true,
    all: false,
};
