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

const FOLDS_FROM: usize = 2;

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
    Quiet(Quiet),
    Air(GroupKey),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Quiet {
    pub(super) count: usize,
    pub(super) are_all: bool,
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
    pub(super) folded: usize,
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
            Self::Quiet(_) => Place::Spot(Spot::Quiet),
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
            Self::Project { .. }
            | Self::Earlier { .. }
            | Self::More { .. }
            | Self::Queue(_)
            | Self::Quiet(_) => size::ROW_SM.px(),
            Self::Air(_) => space::S2,
        }
    }
}

impl Sidebar {
    fn session_line(&self, session: &Arc<TaskSession>, cx: &App) -> Line {
        Line::Session(Row {
            session: Arc::clone(session),
            line: signal::known(session, self.cockpit.read(cx), time::now()),
            name: SharedString::default(),
        })
    }

    pub(super) fn holds(&self, project: ProjectId, live: usize, cx: &App) -> Holds {
        let view = self.cockpit.read(cx);
        let counts = [false, true].map(|archived| view.earlier_count(project, archived));
        let all = view.earlier_unfolded(project, false);
        let earlier = counts.iter().sum();
        let (folded, open) = match live {
            0 => (earlier, all),
            live => (live, !self.is_collapsed(GroupKey::Project(project))),
        };
        Holds {
            live: live > 0,
            folded: if open { 0 } else { folded },
            earlier,
            open,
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
        let holds = self.holds(id, live.len(), cx);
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

    fn is_quiet(&self, project: ProjectId, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let waits = view.fault_of_project(project);
        let is_told = view.view() == CenterView::Project(project);
        self.quiet_unfolded || !(is_told || waits.is_some_and(|fault| fault.waits))
    }

    fn with_the_quiet_folded(&self, projects: Vec<(bool, Vec<Line>)>) -> Vec<Line> {
        let (quiet, told): (Vec<_>, Vec<_>) = projects.into_iter().partition(|it| it.0);
        let line = Line::Quiet(Quiet {
            count: quiet.len(),
            are_all: told.is_empty(),
        });
        let quiet = quiet.into_iter().filter(|_| self.quiet_unfolded);
        let quiet = quiet.flat_map(|(_, lines)| lines);
        let told = told.into_iter().flat_map(|(_, lines)| lines);
        told.chain([line]).chain(quiet).collect()
    }

    pub(super) fn lines(&self, cx: &App) -> Vec<Line> {
        let view = self.cockpit.read(cx);
        let (mut above, mut other) = (Vec::new(), Vec::new());
        let mut projects: Vec<(bool, Vec<Line>)> = Vec::new();
        for group in view.listed_groups() {
            let sessions: Vec<Arc<TaskSession>> = group.sessions.into_iter().cloned().collect();
            match group.key {
                GroupKey::Project(id) => {
                    let Some(project) = view.state().project(id).cloned() else {
                        continue;
                    };
                    let holds = self.holds(id, sessions.len(), cx);
                    let inside = self.inside(&project, &sessions, cx);
                    let lines = std::iter::once(Line::Project { project, holds }).chain(inside);
                    let is_quiet = !holds.live && self.is_quiet(id, cx);
                    projects.push((is_quiet, lines.collect()));
                }
                key @ GroupKey::Other => other = self.labelled(key, group.title, &sessions, cx),
                key => above.extend(self.labelled(key, group.title, &sessions, cx)),
            }
        }
        let has_sessions = !above.is_empty()
            || !other.is_empty()
            || projects.iter().any(|(_, lines)| lines.len() > 1);
        let quiet = projects.iter().filter(|(is_quiet, _)| *is_quiet).count();
        let projects = match has_sessions && quiet >= FOLDS_FROM {
            true => self.with_the_quiet_folded(projects),
            false => projects.into_iter().flat_map(|(_, lines)| lines).collect(),
        };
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

    pub(super) fn live_in(&self, project: ProjectId, cx: &App) -> usize {
        let groups = self.cockpit.read(cx).listed_groups();
        let mut groups = groups.iter();
        let own = groups.find(|group| group.key == GroupKey::Project(project));
        own.map_or(0, |group| group.sessions.len())
    }
}
