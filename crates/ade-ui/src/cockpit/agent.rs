use std::path::Path;
use std::time::Duration;

use ade_bridge::{BridgeError, Health, Installer};
use ade_core::{
    Ability, AgentStatus, Cause, ProjectId, SessionChange, SessionId, TaskSession, enclosed, time,
};
use ade_project::{Ground, has_its_own_status_line};
use ade_words::{self as say, Told};
use gpui_kit::{App, AppContext as _, Context, Entity, Window};

use super::{CenterView, Cockpit, Trouble, nothing_was_said};
use crate::terminal::TerminalView;
use crate::trouble::GO_ON;

const SUBMIT_DELAY: Duration = Duration::from_millis(150);
const ESCAPE: &str = "\u{1b}";
const MENU_CLOSES: Duration = Duration::from_millis(250);

pub(super) const SCRIPT_NAME: &str = "usta-hook";

pub(super) fn lines_stay(project: ProjectId) -> Trouble {
    Trouble::new(
        format!("hooks-{project}"),
        say::cockpit::ustas_lines_stay_in(),
        say::cockpit::they_do_nothing_without(),
    )
}

struct Hooks {
    health: Health,
    has_its_own_line: bool,
    ground: Option<Ground>,
    failed: Option<String>,
    leaves_a_trace: bool,
}

impl Hooks {
    fn rest(health: Health, installer: &Installer, root: &Path) -> Self {
        Self {
            leaves_a_trace: installer.would_take_something(root),
            health,
            has_its_own_line: has_its_own_status_line(root, SCRIPT_NAME),
            ground: None,
            failed: None,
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
        self.look_at_hooks(project, true, cx);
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
                self.look_at_hooks(project, false, cx);
            }
        }
    }

    pub(super) fn look_at_hooks(
        &mut self,
        project: ProjectId,
        install: bool,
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
            if !install && found != Health::Outdated {
                return Hooks::rest(found, &installer, &root);
            }
            let failed = installer.install(&root).err().map(|error| {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not installed");
                match error {
                    BridgeError::Held { .. } => say::cockpit::changes_it_elsewhere().to_owned(),
                    other => other.to_string(),
                }
            });
            Hooks {
                leaves_a_trace: installer.would_take_something(&root),
                health: installer.health(&root),
                has_its_own_line: has_its_own_status_line(&root, SCRIPT_NAME),
                ground: failed.as_ref().and_then(|_| ade_project::look(&root)),
                failed,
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

    pub fn send_prompt(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        self.selected
            .is_some_and(|session| self.send_prompt_to(session, text, cx))
    }

    pub fn send_prompt_to(
        &mut self,
        session: SessionId,
        text: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let text = text.trim();
        let ready = !text.is_empty() && self.send_block_for(session, cx).is_none();
        if ready && self.stand_in_hears(session, text) {
            return true;
        }
        if ready && self.has_a_guest(session) {
            return self.says_to_the_guest(session, text);
        }
        let view = ready
            .then(|| self.terminals.read(cx).running_agent(session, cx))
            .flatten();
        let Some(view) = view else {
            return false;
        };
        let text = text.to_owned();
        if self.may_show_a_menu(session) {
            view.update(cx, |view, cx| view.type_text(ESCAPE, cx));
            let pause = cx.background_executor().timer(MENU_CLOSES);
            cx.spawn(async move |this, cx| {
                pause.await;
                this.update(cx, |this, cx| this.paste_if_free(session, view, text, cx))
                    .ok();
            })
            .detach();
            return true;
        }
        if self.finds_a_choice(session, cx) {
            return false;
        }
        self.paste(session, view, text, cx);
        true
    }

    fn paste_if_free(
        &mut self,
        session: SessionId,
        view: Entity<TerminalView>,
        text: String,
        cx: &mut Context<Self>,
    ) {
        if !self.finds_a_choice(session, cx) && self.send_block_for(session, cx).is_none() {
            return self.paste(session, view, text, cx);
        }
        self.report(
            Trouble::new(
                format!("unsent-{session}"),
                say::cockpit::message_was_not_sent(),
                say::cockpit::claude_code_asks_something(),
            ),
            cx,
        );
        if text != GO_ON {
            self.offer_draft(session, text, cx);
        }
    }

    fn may_show_a_menu(&self, id: SessionId) -> bool {
        self.state
            .session(id)
            .and_then(|session| session.trouble.as_ref())
            .is_some_and(|trouble| matches!(trouble.cause, Cause::Limit(_)))
    }

    fn paste(
        &mut self,
        session: SessionId,
        view: Entity<TerminalView>,
        text: String,
        cx: &mut Context<Self>,
    ) {
        let whole = match enclosed::ends_in_a_mention(&text) {
            true => format!("{text} "),
            false => text.clone(),
        };
        let clears = self.clears_what_was_given_back(session);
        view.update(cx, |view, cx| {
            if let Some(clears) = clears {
                view.type_text(&clears, cx);
            }
            view.paste_text(&whole, cx);
        });
        let pause = cx.background_executor().timer(SUBMIT_DELAY);
        cx.spawn(async move |this, cx| {
            pause.await;
            this.update(cx, |this, cx| this.submit_pasted(session, view, &text, cx))
                .ok();
        })
        .detach();
    }

    fn submit_pasted(
        &mut self,
        session: SessionId,
        view: Entity<TerminalView>,
        text: &str,
        cx: &mut Context<Self>,
    ) {
        let same_agent = self.terminals.read(cx).running_agent(session, cx).as_ref() == Some(&view);
        let is_free =
            self.send_block_for(session, cx).is_none() && !self.finds_a_choice(session, cx);
        if same_agent && is_free {
            view.update(cx, |view, cx| view.type_text("\r", cx));
            self.expect_an_answer(session, text, cx);
        } else {
            self.report(
                Trouble::new(
                    format!("unsent-{session}"),
                    say::cockpit::message_was_not_sent(),
                    say::cockpit::agent_started_asking_something(),
                ),
                cx,
            );
        }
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
