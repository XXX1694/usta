use std::collections::HashSet;

use ade_core::{ProjectId, SessionId};
use ade_git::{GitError, Holders, Passing};
use ade_host::copies::Yard;
use gpui_kit::Context;

use super::has_answered_and_rests;
use crate::cockpit::Cockpit;
use crate::fault::{FULL, Fault, about_spare_worktrees};
use crate::toasts::Toast;

pub(super) struct Refused {
    pub(super) fault: Box<Fault>,
    spare: Vec<SessionId>,
}

impl Refused {
    pub(super) fn by(error: &GitError, fault: Box<Fault>, yard: &Yard, in_use: &Holders) -> Self {
        let spare = match error {
            GitError::PoolFull => who_hold_nothing(yard, in_use),
            _ => Vec::new(),
        };
        Self { fault, spare }
    }
}

fn who_hold_nothing(yard: &Yard, in_use: &Holders) -> Vec<SessionId> {
    let pool = yard.pool().ok().flatten();
    let held = pool.and_then(|pool| pool.who_hold_nothing(in_use).ok());
    let held = held.unwrap_or_default();
    held.iter()
        .filter_map(|holder| holder.parse().ok())
        .collect()
}

pub(super) struct Problem {
    is_of_the_survey: bool,
    fault: Fault,
    said: String,
}

impl From<Fault> for Problem {
    fn from(fault: Fault) -> Self {
        let said = format!("{}. {}", fault.headline(), fault.advice());
        Self {
            is_of_the_survey: false,
            fault,
            said,
        }
    }
}

impl Problem {
    pub(super) fn of_the_survey(fault: Fault) -> Self {
        Self {
            is_of_the_survey: true,
            ..Self::from(fault)
        }
    }

    pub(super) fn passing(&self) -> Option<Passing> {
        self.fault.passing.clone()
    }

    pub(super) fn wants_room(&self) -> bool {
        self.fault.name == FULL
    }

    pub(super) fn is_over(&self, has_room: bool, has_passed: bool) -> bool {
        self.is_of_the_survey || has_passed || (self.wants_room() && has_room)
    }
}

impl Cockpit {
    pub fn slot_problem(&self, project: ProjectId) -> Option<&str> {
        let problem = self.slots.problems.get(&project)?;
        Some(problem.said.as_str())
    }

    pub fn slot_fault(&self, project: ProjectId) -> Option<&Fault> {
        let problem = self.slots.problems.get(&project)?;
        Some(&problem.fault)
    }

    pub(in crate::cockpit) fn forget_slot_problems(&mut self) {
        self.slots.problems.clear();
    }

    pub(super) fn names_who_only_answered(&self, refused: Refused) -> Box<Fault> {
        let Refused { fault, spare } = refused;
        let known = |id: &SessionId| self.state.session(*id).filter(|it| !it.archived);
        let held: Vec<SessionId> = spare.into_iter().filter(|id| known(id).is_some()).collect();
        let first = held.first().and_then(known);
        let root = first.and_then(|first| self.state.project(first.project_id?));
        match first.zip(root) {
            Some((first, project)) => {
                let (root, title) = (project.root.clone(), first.shown_title());
                Box::new(about_spare_worktrees(root, title, held))
            }
            None => fault,
        }
    }

    pub(crate) fn frees_the_worktrees_of(
        &mut self,
        sessions: &[SessionId],
        cx: &mut Context<Self>,
    ) {
        let known = sessions.iter().filter_map(|id| self.state.session(*id));
        let still_rest = known.filter(|session| has_answered_and_rests(session));
        let still_rest: Vec<(SessionId, Option<ProjectId>)> = still_rest
            .map(|session| (session.id, session.project_id))
            .collect();
        let projects: HashSet<ProjectId> = still_rest.iter().filter_map(|it| it.1).collect();
        for (id, _) in still_rest {
            self.end_session(id, cx);
        }
        for project in projects {
            self.slots.problems.remove(&project);
            self.review_worktrees(project, false, cx);
        }
        cx.notify();
    }
}

pub(super) fn told(fault: &Fault) -> Toast {
    Toast::error(fault.advice().to_owned()).title(fault.headline().to_owned())
}
