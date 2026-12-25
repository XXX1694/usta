use std::rc::Rc;
use std::sync::Arc;

use ade_core::{Project, ProjectId, TaskSession, time};
use gpui_kit::{App, Pixels, SharedString, Window};

use super::keys::Spot;
use super::room::Placed;
use super::{Sidebar, row};
use crate::cockpit::{CenterView, Cockpit, GroupKey};
use crate::tokens::{size, space, toc};
use crate::{home, signal};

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
    Session(Row),
    Earlier {
        project: ProjectId,
        archived: bool,
        count: usize,
    },
    More {
        project: ProjectId,
        archived: bool,
    },
    Queue(usize),
    Air(GroupKey),
}

#[derive(Clone)]
pub(crate) struct Row {
    pub(crate) session: Arc<TaskSession>,
    pub(crate) line: Rc<signal::Line>,
    pub(crate) name: SharedString,
}

impl Row {
    pub(crate) fn height(&self) -> Pixels {
        match self.line.text {
            Some(_) => size::ROW_TWO.px(),
            None => size::ROW.px(),
        }
    }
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
            Self::Session(row) => Place::Spot(Spot::Session(row.session.id)),
            Self::Earlier {
                project, archived, ..
            } => Place::Spot(Spot::Earlier(*project, *archived)),
            Self::More { project, archived } => Place::Spot(Spot::More(*project, *archived)),
            Self::Queue(_) => Place::Spot(Spot::Queue),
            Self::Air(key) => Place::Air(*key),
        }
    }

    fn room(&self) -> Pixels {
        self.height()
    }
}

impl Line {
    pub(super) fn is_selected(&self, view: &Cockpit) -> bool {
        match self {
            Self::Session(row) => match view.view() {
                CenterView::Variants(group) => {
                    let open = view.state().ways().open_one(row.session.id);
                    open.is_some_and(|open| open.id == group)
                }
                _ => view.shown_session() == Some(row.session.id),
            },
            Self::Project { project, .. } => view.view() == CenterView::Project(project.id),
            _ => false,
        }
    }

    pub(super) fn spot(&self) -> Option<Spot> {
        match self.place() {
            Place::Spot(spot) => Some(spot),
            Place::Projects | Place::Air(_) => None,
        }
    }

    pub(super) fn height(&self) -> Pixels {
        match self {
            Self::Label { .. } | Self::Projects => toc::OVER_A_CAPTION + size::ROW_SM,
            Self::Session(row) => row.height(),
            Self::Project { .. } | Self::Earlier { .. } | Self::More { .. } | Self::Queue(_) => {
                size::ROW_SM.px()
            }
            Self::Air(_) => space::S2,
        }
    }
}

impl Sidebar {
    fn session_line(&self, session: &Arc<TaskSession>, cx: &App) -> Line {
        let line = signal::of(session, self.cockpit.read(cx), time::now());
        Line::Session(Row {
            session: Arc::clone(session),
            line: Rc::new(line),
            name: SharedString::default(),
        })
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

    pub(super) fn lines(&self, cx: &App) -> Vec<Line> {
        let view = self.cockpit.read(cx);
        let (mut above, mut projects, mut other) = (Vec::new(), Vec::new(), Vec::new());
        for group in view.listed_groups() {
            let sessions: Vec<Arc<TaskSession>> = group.sessions.into_iter().cloned().collect();
            match group.key {
                GroupKey::Project(id) => {
                    let Some(project) = view.state().project(id).cloned() else {
                        continue;
                    };
                    let holds = self.holds(id, !sessions.is_empty(), cx);
                    let inside = self.inside(&project, &sessions, cx);
                    projects.push(Line::Project { project, holds });
                    projects.extend(inside);
                }
                key @ GroupKey::Other => other = self.labelled(key, group.title, &sessions, cx),
                key => above.extend(self.labelled(key, group.title, &sessions, cx)),
            }
        }
        let queued = home::in_the_queue(view);
        above.extend((queued > 0).then_some(Line::Queue(queued)));
        above.push(Line::Projects);
        above.extend(projects);
        above.extend(other);
        above
    }

    pub(super) fn name_them(&mut self, lines: &mut [Line], window: &Window, cx: &App) {
        let width = row::room_for_a_name(self.cockpit.read(cx).fit_widths().sidebar);
        let mut rows: Vec<&mut Row> = lines
            .iter_mut()
            .filter_map(|line| match line {
                Line::Session(row) => Some(row),
                _ => None,
            })
            .collect();
        let asked = rows.iter().map(|row| {
            let session = &row.session;
            (
                session.shown_title().to_owned(),
                session.given_title.is_some(),
            )
        });
        let asked = asked.collect();
        let names = self.names.of(asked, row::name_script(), width, window, cx);
        for (row, name) in rows.iter_mut().zip(names) {
            row.name = name.clone();
        }
    }

    pub(super) fn has_live(&self, project: ProjectId, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let groups = view.listed_groups();
        groups
            .iter()
            .any(|group| group.key == GroupKey::Project(project) && !group.sessions.is_empty())
    }
}
