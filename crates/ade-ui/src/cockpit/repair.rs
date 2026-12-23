use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::readiness::{Account, ClaudeCode, Method, Step};
use ade_core::{AgentKind, BusEvent, Cause, ModelChoice, SessionId, TaskSession, Trouble, time};
use chrono::{DateTime, Utc};
use gpui_kit::{App, AppContext as _, Context, Task, Window};

use super::gateways::Gateways;
use super::{Change, Cockpit, Link, PanelTab, Watching, nothing_was_said};
use crate::trouble::GO_ON;

const LOOKS_AFTER: [Duration; 4] = [
    Duration::from_secs(5),
    Duration::from_secs(5),
    Duration::from_secs(10),
    Duration::from_secs(20),
];
const LOOKS_EVERY: Duration = Duration::from_secs(30);
const JUST_AFTER: Duration = Duration::from_millis(50);
const LOOKS_AT_THE_CLOCK: Duration = Duration::from_secs(60);

pub type Probe = Arc<dyn Fn() -> bool + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Going {
    Sent,
    Returning,
    Nowhere,
}

#[derive(Default)]
pub(super) struct Repairs {
    probe: Option<Probe>,
    connection: Option<Task<()>>,
    reset: Option<(DateTime<Utc>, Task<()>)>,
    eyes: Option<Watching>,
    waits_for_a_step: bool,
    waits_for_claude: bool,
    was_out: bool,
    signed_in_here: bool,
    pub(super) gateways: Gateways,
    signed_out: HashSet<SessionId>,
    missing: HashSet<SessionId>,
    to_restart: HashSet<SessionId>,
}

impl Repairs {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.signed_out.remove(&id);
        self.missing.remove(&id);
        self.to_restart.remove(&id);
    }
}

fn is_offline(trouble: &Trouble) -> bool {
    trouble.cause == Cause::Offline && !trouble.is_over && !trouble.is_behind_a_middleman()
}

fn wants_an_account(session: &TaskSession) -> bool {
    session
        .trouble
        .as_ref()
        .is_some_and(|trouble| trouble.cause.needs_an_account() && !trouble.is_over)
}

fn is_gone(session: &TaskSession) -> bool {
    session
        .trouble
        .as_ref()
        .is_some_and(|trouble| trouble.cause == Cause::ConversationGone)
}

fn wants_claude(session: &TaskSession) -> bool {
    session
        .trouble
        .as_ref()
        .is_some_and(|trouble| trouble.cause == Cause::NotInstalled && !trouble.is_over)
}

impl Cockpit {
    pub fn feel_the_connection(&mut self, probe: Probe) {
        self.repairs.probe = Some(probe);
    }

    pub fn returns(&self, id: SessionId) -> bool {
        self.state.session(id).is_some_and(|session| {
            session.agent == AgentKind::Claude
                && session.agent_session.is_some()
                && !nothing_was_said(session)
                && !is_gone(session)
                && self.can_return_to_its_worktree(session)
        })
    }

    pub fn pays_by_key(&self) -> bool {
        matches!(
            self.readiness().account,
            Account::SignedIn(Method::ApiKey | Method::Gateway | Method::Cloud(_))
        )
    }

    pub fn is_signed_out(&self, session: &TaskSession) -> bool {
        let seems_out = self.readiness().account.needs_sign_in()
            && !self.goes_on_without_an_account()
            && !self.repairs.gateways.has(&session.project_root);
        session.agent == AgentKind::Claude
            && (wants_an_account(session) || session.prompt.is_empty() && seems_out)
    }

    pub fn go_on(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) -> Going {
        let runs = self.terminals.read(cx).running_agent(id, cx).is_some();
        let has_an_old_sign_in = self
            .state
            .session(id)
            .and_then(|session| session.trouble.as_ref())
            .is_some_and(|trouble| trouble.cause.is_read_at_the_start());
        if runs && !has_an_old_sign_in {
            return match self.send_prompt_to(id, GO_ON, cx) {
                true => Going::Sent,
                false => Going::Nowhere,
            };
        }
        match self.start_over(id, window, cx) {
            true => Going::Returning,
            false => Going::Nowhere,
        }
    }

    pub fn start_over(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self.state.session(id).cloned() else {
            return false;
        };
        let runs = self.terminals.read(cx).running_agent(id, cx).is_some();
        if session.slot.is_some() && !runs {
            return self.resume_in_slot(id, window, cx);
        }
        self.run_again(id, false, window, cx)
    }

    pub fn sign_in_for(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        self.repairs.signed_out.insert(id);
        self.sign_in(window, cx);
    }

    pub fn show_agent_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.shown_session() else {
            return;
        };
        self.panel_tab = PanelTab::Terminal;
        self.reveal_panel();
        self.terminals.update(cx, |terminals, cx| {
            if let Some(tab) = terminals.agent(id).map(|tab| tab.id) {
                terminals.select(id, tab, cx);
            }
            terminals.focus_active(id, window, cx);
        });
        self.links.answering = self
            .state
            .session(id)
            .filter(|session| self.agent_link(session) != Link::Heard)
            .map(|session| session.id);
        cx.notify();
    }

    pub fn install_for(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        self.repairs.missing.insert(id);
        self.install_claude(window, cx);
    }

    pub fn keep_model(&mut self, id: SessionId, model: ModelChoice, cx: &mut Context<Self>) {
        let Some(mut session) = self
            .state
            .session(id)
            .map(|known| TaskSession::clone(known))
        else {
            return;
        };
        session.model = Some(model.label().to_owned());
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }

    pub(crate) fn step_is_done(&mut self, step: Step) {
        self.repairs.signed_in_here = matches!(step, Step::SignIn | Step::SignInToConsole);
    }

    pub(super) fn follow_troubles(&mut self, cx: &mut Context<Self>) {
        self.note_the_looks(cx);
        self.look_for_gateways(cx);
        self.follow_the_account(cx);
        self.follow_the_install(cx);
        self.follow_the_connection(cx);
        self.follow_the_resets(cx);
        let waits = self.repairs.waits_for_a_step || self.repairs.waits_for_claude;
        match (waits, self.repairs.eyes.is_some()) {
            (true, false) => {
                self.check_readiness(cx);
                self.repairs.eyes = Some(self.watch_readiness(cx));
            }
            (false, true) => self.repairs.eyes = None,
            _ => {}
        }
    }

    fn in_view(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        self.state
            .sessions()
            .iter()
            .filter(|session| session.is_active() || self.selected == Some(session.id))
    }

    fn follow_the_account(&mut self, cx: &mut Context<Self>) {
        let waiting: Vec<SessionId> = self
            .in_view()
            .filter(|session| wants_an_account(session) || self.starts_signed_out(session, cx))
            .map(|session| session.id)
            .collect();
        let state = &self.state;
        self.repairs.signed_out.retain(|id| {
            state
                .session(*id)
                .is_some_and(|session| wants_an_account(session) || session.prompt.is_empty())
        });
        let waits = !waiting.is_empty() || !self.repairs.signed_out.is_empty();
        self.repairs.waits_for_a_step = waits;
        if !waits {
            self.repairs.was_out = false;
            self.repairs.signed_in_here = false;
            return;
        }
        if self.readiness().account.needs_sign_in() {
            self.repairs.was_out = true;
            self.repairs.signed_out.extend(waiting);
            return;
        }
        let signed_in = matches!(self.readiness().account, Account::SignedIn(_));
        let is_proven = self.repairs.was_out || self.repairs.signed_in_here;
        if !signed_in || !is_proven || self.open_step(cx).is_some() {
            return;
        }
        self.repairs.was_out = false;
        let signed_in_here = std::mem::take(&mut self.repairs.signed_in_here);
        let mut waited = std::mem::take(&mut self.repairs.signed_out);
        waited.extend(waiting);
        for id in waited {
            let Some(session) = self.state.session(id) else {
                continue;
            };
            let signed_in_there = !signed_in_here && self.sees_the_agent(id, cx);
            if session.prompt.is_empty() && self.is_running(id, cx) {
                if !signed_in_there {
                    self.repairs.to_restart.insert(id);
                }
                cx.notify();
            } else {
                self.ease(id, cx);
            }
        }
    }

    fn follow_the_install(&mut self, cx: &mut Context<Self>) {
        let waiting: Vec<SessionId> = self
            .in_view()
            .filter(|session| wants_claude(session))
            .map(|session| session.id)
            .collect();
        self.repairs.waits_for_claude = !waiting.is_empty();
        match self.readiness().claude {
            ClaudeCode::Missing | ClaudeCode::Broken => self.repairs.missing.extend(waiting),
            ClaudeCode::Found(_) if self.open_step(cx).is_none() => {
                for id in std::mem::take(&mut self.repairs.missing) {
                    self.ease(id, cx);
                }
            }
            _ => {}
        }
    }

    fn starts_signed_out(&self, session: &TaskSession, cx: &App) -> bool {
        self.is_signed_out(session)
            && self
                .terminals
                .read(cx)
                .running_agent(session.id, cx)
                .is_some()
    }

    pub fn restart_the_signed_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for id in std::mem::take(&mut self.repairs.to_restart) {
            self.run_again(id, false, window, cx);
        }
    }

    fn follow_the_connection(&mut self, cx: &mut Context<Self>) {
        let offline = self
            .in_view()
            .any(|session| session.trouble.as_ref().is_some_and(is_offline));
        if !offline {
            self.repairs.connection = None;
            return;
        }
        let Some(probe) = self.repairs.probe.clone() else {
            return;
        };
        if self.repairs.connection.is_some() {
            return;
        }
        self.repairs.connection = Some(cx.spawn(async move |this, cx| {
            let pauses = LOOKS_AFTER
                .into_iter()
                .chain(std::iter::repeat(LOOKS_EVERY));
            let mut was_away = false;
            for pause in pauses {
                cx.background_executor().timer(pause).await;
                let probe = probe.clone();
                let is_there = cx.background_spawn(async move { probe() }).await;
                if is_there && was_away {
                    break;
                }
                was_away |= !is_there;
            }
            this.update(cx, |this, cx| this.connection_is_back(cx)).ok();
        }));
    }

    fn follow_the_resets(&mut self, cx: &mut Context<Self>) {
        let now = time::now();
        let next = self
            .state
            .active_sessions()
            .filter_map(|session| {
                let trouble = session.trouble.as_ref()?;
                trouble.left(now).and(trouble.resets_at)
            })
            .min();
        let Some(next) = next else {
            self.repairs.reset = None;
            return;
        };
        if self
            .repairs
            .reset
            .as_ref()
            .is_some_and(|(at, _)| *at == next)
        {
            return;
        }
        let timer = cx.spawn(async move |this, cx| {
            while let Ok(left) = (next - time::now()).to_std() {
                let pause = left.min(LOOKS_AT_THE_CLOCK) + JUST_AFTER;
                cx.background_executor().timer(pause).await;
            }
            this.update(cx, |this, cx| this.limits_are_over(next, cx))
                .ok();
        });
        self.repairs.reset = Some((next, timer));
    }

    fn limits_are_over(&mut self, at: DateTime<Utc>, cx: &mut Context<Self>) {
        let over: Vec<SessionId> = self
            .state
            .active_sessions()
            .filter(|session| {
                let trouble = session.trouble.as_ref();
                trouble.and_then(|trouble| trouble.resets_at) == Some(at)
            })
            .map(|session| session.id)
            .collect();
        self.repairs.reset = None;
        for id in over {
            cx.emit(Change::Session(id));
        }
        cx.notify();
    }

    fn connection_is_back(&mut self, cx: &mut Context<Self>) {
        let back: Vec<SessionId> = self
            .in_view()
            .filter(|session| session.trouble.as_ref().is_some_and(is_offline))
            .map(|session| session.id)
            .collect();
        for id in back {
            self.ease(id, cx);
        }
    }
}
