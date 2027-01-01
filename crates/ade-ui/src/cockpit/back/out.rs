use ade_core::{ProjectId, SessionId, TraceEvent};
use ade_words as say;
use gpui_kit::Context;

use crate::cockpit::{Cockpit, NoPoint};

impl Cockpit {
    pub fn why_no_point_before(&self, event: &TraceEvent) -> Option<&'static str> {
        Some(match self.point_before(event).err()? {
            NoPoint::NoGit => say::back::no_git(),
            NoPoint::NotKept => say::back::not_kept_any_more(),
            NoPoint::TakenOut => say::back::taken_out(),
        })
    }

    pub fn keeps_no_points_for(&self, session: SessionId) -> bool {
        let known = self.state.session(session);
        let project = known.and_then(|known| known.project_id);
        project.is_some_and(|project| self.grounds.was_left(project))
    }

    pub(in crate::cockpit) fn notes_the_leave(
        &mut self,
        project: ProjectId,
        stays_out: bool,
        cx: &mut Context<Self>,
    ) {
        let was_out = self.grounds.was_left(project);
        self.grounds.note_the_leave(project, stays_out);
        if was_out == stays_out {
            return;
        }
        let sessions = self.state.sessions().iter();
        let of_it = sessions.filter(|session| session.project_id == Some(project));
        let known: Vec<SessionId> = of_it
            .map(|session| session.id)
            .filter(|session| self.backs.knows_of(*session))
            .collect();
        for session in known {
            self.backs.forget(session);
            if !stays_out {
                self.learn_the_points(session, cx);
            }
        }
        cx.notify();
    }
}
