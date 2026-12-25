use ade_core::{ProjectId, SessionId};
use ade_git::{GitError, LeftOut};
use gpui_kit::{AppContext as _, Context, Window};

use super::problem::told;
use super::work::explain;
use crate::cockpit::Cockpit;
use crate::toasts;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Along {
    Asks(Vec<String>),
    Brings(Vec<String>),
    Here(Vec<LeftOut>),
    Stayed(Vec<LeftOut>),
}

impl Cockpit {
    pub fn along(&self, session: SessionId) -> Option<&Along> {
        self.slots.along.get(&session)
    }

    fn asks_about(&self, project: ProjectId) -> bool {
        self.slots.along.iter().any(|(session, along)| {
            let asks = matches!(along, Along::Asks(_) | Along::Brings(_));
            let session = self.state.session(*session);
            asks && session.is_some_and(|session| session.project_id == Some(project))
        })
    }

    pub(super) fn looks_what_stayed(
        &mut self,
        project: ProjectId,
        session: SessionId,
        left_out: Vec<LeftOut>,
        cx: &mut Context<Self>,
    ) {
        if !left_out.is_empty() {
            self.slots.along.insert(session, Along::Stayed(left_out));
            cx.notify();
            return;
        }
        let Some(place) = self.place(project).filter(|_| !self.asks_about(project)) else {
            return;
        };
        let looks = cx.background_spawn(async move {
            let is_answered = place
                .approvals()
                .is_ok_and(|approvals| approvals.leaves_files(project));
            match is_answered {
                true => Ok(Vec::new()),
                false => ade_git::stays_in_the_project(&place.root),
            }
        });
        cx.spawn(async move |this, cx| {
            let names = looks.await.unwrap_or_else(|error: GitError| {
                tracing::warn!(kind = %error.in_short(), "the files that stay in the project are not known");
                Vec::new()
            });
            this.update(cx, |this, cx| {
                let is_here = this.state.session(session).is_some();
                if !names.is_empty() && is_here && !this.asks_about(project) {
                    this.slots.along.insert(session, Along::Asks(names));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn brings_them_along(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Along::Asks(names)) = self.along(session).cloned() else {
            return;
        };
        let known = self.state.session(session);
        let place = known.and_then(|known| Some((known.project_id?, known.slot?)));
        let Some((project, index)) = place else {
            return;
        };
        let Some(yard) = self.yard(project) else {
            return;
        };
        let brings = Along::Brings(names.clone());
        self.slots.along.insert(session, brings);
        cx.notify();
        let listed = names.clone();
        let job = cx.background_spawn(async move {
            let brought = ade_git::begin_list(&yard.root, &listed).and_then(|()| {
                let pool = yard.pool()?.ok_or(GitError::NoSuchSlot(index))?;
                pool.brings_along(index)
            });
            brought.map_err(|error| explain(&error, &yard, Some(session)))
        });
        cx.spawn_in(window, async move |this, cx| {
            let brought = job.await;
            this.update_in(cx, |this, window, cx| {
                let along = match brought {
                    Ok(left_out) => Along::Here(left_out),
                    Err(fault) => {
                        toasts::push(told(&fault), window, cx);
                        Along::Asks(names)
                    }
                };
                this.slots.along.insert(session, along);
                this.review_worktrees(project, false, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn needs_no_files(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.closes_along(session, cx);
        let known = self.state.session(session);
        if let Some(project) = known.and_then(|known| known.project_id) {
            self.change_setup(
                project,
                move |place| place.approvals()?.leave_files(project),
                cx,
            );
        }
    }

    pub fn closes_along(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.slots.along.remove(&session);
        cx.notify();
    }

    pub fn lists_what_goes_along(
        &mut self,
        project: ProjectId,
        names: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(place) = self.place(project) else {
            return;
        };
        let job = cx.background_spawn(async move { ade_git::begin_list(&place.root, &names) });
        cx.spawn(async move |this, cx| {
            if let Err(error) = job.await {
                tracing::warn!(kind = %error.in_short(), "the list of files that go along was not written");
            }
            this.update(cx, |this, cx| this.review_worktrees(project, true, cx))
                .ok();
        })
        .detach();
    }
}
