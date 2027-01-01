use std::path::Path;

use ade_bridge::{BridgeError, Health, Installer, Step};
use ade_core::{
    Ability, AgentStatus, Cause, ProjectId, SessionChange, SessionId, TaskSession, time,
};
use ade_project::{Ground, has_its_own_status_line};
use ade_words::{self as say, Told};
use gpui_kit::{App, AppContext as _, Context, Window};

use super::{CenterView, Cockpit, Trouble, nothing_was_said};

pub(super) const SCRIPT_NAME: &str = "usta-hook";

pub(super) fn lines_stay(project: ProjectId) -> Trouble {
    Trouble::new(
        format!("hooks-{project}"),
        say::cockpit::ustas_lines_stay_in(),
        say::cockpit::they_do_nothing_without(),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Wanted {
    Look,
    Unasked,
    Asked,
}

struct Hooks {
    health: Health,
    has_its_own_line: bool,
    ground: Option<Ground>,
    failed: Option<String>,
    leaves_a_trace: bool,
    stays_out: bool,
    wrote: Vec<Step>,
}

impl Hooks {
    fn rest(health: Health, installer: &Installer, root: &Path) -> Self {
        Self {
            leaves_a_trace: installer.would_take_something(root),
            stays_out: installer.was_taken_out_of(root),
            health,
            has_its_own_line: has_its_own_status_line(root, SCRIPT_NAME),
            ground: None,
            failed: None,
            wrote: installer.still_to_tell(root),
        }
    }
}

impl Cockpit {
    pub fn use_hooks(&mut self, installer: Installer, cx: &mut Context<Self>) {
        let (lent, sweeps) = (installer.clone(), installer.clone());
        let swept = async move { sweeps.forgets_folders_long_gone(time::now().into()) };
        cx.background_spawn(swept).detach();
        self.terminals
            .update(cx, |terminals, _| terminals.lend_the_hooks(lent));
        self.hooks = Some(installer);
        self.review_hooks(cx);
        self.look_at_the_ground(cx);
        self.gives_the_outfit(cx);
    }

    pub fn hook_health(&self, project: ProjectId) -> Option<Health> {
        self.health.get(&project).copied()
    }

    pub fn install_hooks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.reviewed.insert(project);
        self.grounds.has_more_to_tell(project);
        self.look_at_hooks(project, Wanted::Asked, cx);
    }

    pub(super) fn keeps_hooks_up(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.reviewed.insert(project);
        self.look_at_hooks(project, Wanted::Unasked, cx);
    }

    pub(super) fn review_hooks(&mut self, cx: &mut Context<Self>) {
        if self.hooks.is_none() {
            return;
        }
        let known: Vec<ProjectId> = self
            .state
            .projects()
            .iter()
            .map(|project| project.id)
            .collect();
        self.health.retain(|project, _| known.contains(project));
        self.reviewed.retain(|project| known.contains(project));
        for project in known {
            if self.reviewed.insert(project) {
                self.look_at_hooks(project, Wanted::Look, cx);
            }
        }
    }

    pub(super) fn look_at_hooks(
        &mut self,
        project: ProjectId,
        wanted: Wanted,
        cx: &mut Context<Self>,
    ) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let Some(root) = self.state.project(project).map(|known| known.root.clone()) else {
            return;
        };
        let job = cx.background_spawn(async move {
            let found = installer.health(&root);
            if wanted == Wanted::Look && found != Health::Outdated {
                return Hooks::rest(found, &installer, &root);
            }
            let came = match wanted {
                Wanted::Asked => installer.install_told(&root),
                Wanted::Look | Wanted::Unasked => {
                    installer.installs_unasked(&root).map(|_| Vec::new())
                }
            };
            let (wrote, failed) = match came {
                Ok(wrote) => (wrote, None),
                Err(error) => {
                    tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not installed");
                    let said = match error {
                        BridgeError::Held { .. } => say::cockpit::changes_it_elsewhere().to_owned(),
                        other => other.to_string(),
                    };
                    (Vec::new(), Some(said))
                }
            };
            let ground = failed.as_ref().and_then(|_| ade_project::look(&root));
            let told_now = Hooks {
                ground,
                failed,
                ..Hooks::rest(installer.health(&root), &installer, &root)
            };
            match wrote.is_empty() {
                true => told_now,
                false => Hooks { wrote, ..told_now },
            }
        });
        cx.spawn(async move |this, cx| {
            let hooks = job.await;
            this.update(cx, |this, cx| this.hooks_seen(project, hooks, cx))
                .ok();
        })
        .detach();
    }

    fn hooks_seen(&mut self, project: ProjectId, hooks: Hooks, cx: &mut Context<Self>) {
        if self.state.project(project).is_none() {
            return;
        }
        self.health.insert(project, hooks.health);
        self.grounds.note_the_line(project, hooks.has_its_own_line);
        self.grounds.note_the_trace(project, hooks.leaves_a_trace);
        self.notes_the_leave(project, hooks.stays_out, cx);
        self.grounds.note_what_was_written(project, hooks.wrote);
        self.terminals.update(cx, |terminals, _| {
            terminals.note_the_status_line(project, hooks.has_its_own_line);
        });
        self.owe_hooks(project, hooks.health);
        if let Some(said) = hooks.failed {
            self.hooks_failed(project);
            match hooks.ground {
                Some(ground) => self.learn_ground(project, Some(ground), cx),
                None if hooks.health == Health::Installed => self.report(
                    Trouble::new(
                        format!("hooks-{project}"),
                        say::cockpit::ustas_lines_stay_in(),
                        said,
                    ),
                    cx,
                ),
                None => self.report(
                    Trouble::new(
                        format!("hooks-{project}"),
                        say::cockpit::usta_cannot_hear_claude(),
                        said,
                    ),
                    cx,
                ),
            }
        }
        cx.notify();
    }

    pub fn can_resume(&self, id: SessionId, cx: &App) -> bool {
        self.state.session(id).is_some_and(|session| {
            let runs = self.terminals.read(cx).running_agent(id, cx).is_some();
            session.can(Ability::GoesOnAfterItsEnd)
                && session.agent_session.is_some()
                && self.can_return_to_its_worktree(session)
                && (!runs || session.was_let_go())
        }) && !self.has_a_guest(id)
    }

    pub fn resume_session(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.can_resume(id, cx) {
            return false;
        }
        if self.is_a_guest(id) {
            self.open_session(id, cx);
            return self.guest_goes_on(id, cx);
        }
        let in_slot = self
            .state
            .session(id)
            .is_some_and(|session| session.slot.is_some());
        if in_slot {
            self.resume_in_slot(id, window, cx)
        } else {
            self.resume_now(id, true, window, cx)
        }
    }

    pub(super) fn resume_now(
        &mut self,
        id: SessionId,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if front {
            self.open_session(id, cx);
        } else {
            self.load_history(id, cx);
        }
        if !self.run_again(id, front, window, cx) {
            return false;
        }
        if front {
            self.view = CenterView::Session;
            self.links.begun = Some(id);
        }
        cx.notify();
        true
    }

    pub(super) fn run_again(
        &mut self,
        id: SessionId,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut session) = self
            .state
            .session(id)
            .map(|known| TaskSession::clone(known))
        else {
            return false;
        };
        let is_gone = session
            .trouble
            .as_ref()
            .is_some_and(|trouble| trouble.cause == Cause::ConversationGone);
        let starts_anew = is_gone || nothing_was_said(&session);
        let conversation = session.agent_session.clone().filter(|_| !starts_anew);
        if conversation.is_none() && !starts_anew {
            return false;
        }
        session.trouble = self.trouble_of_a_turn(id);
        let was_running = self.is_running(id, cx);
        let started = self.terminals.update(cx, |terminals, cx| {
            if session.slot.is_some() {
                terminals.share_caches(id);
            }
            terminals.run_agent(&session, conversation.as_deref(), front, window, cx)
        });
        if started.is_none() {
            return false;
        }
        if was_running {
            let note = Told::Resuming;
            self.settle_with(id, AgentStatus::Done, note, session.trouble.clone(), cx);
        }
        let resumed = SessionChange::Settled {
            status: AgentStatus::Idle,
            note: Told::Resuming.into(),
            trouble: session.trouble,
        };
        self.change(id, &resumed, cx);
        cx.notify();
        true
    }
}
