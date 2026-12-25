mod agents;
mod claude;
mod host;
mod preset;
mod run;
mod version;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{ProjectId, SessionId};
use ade_host::Link;
use ade_terminal::{Command, SpawnOptions, default_shell};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, EventEmitter, Focusable, Subscription, Window};

use self::agents::Origin;
pub use self::host::{Seat, link_to_the_host};
pub use self::preset::{
    Host, Offer, Preset, ToolServer, agent_command, agent_program, resume_command,
};
pub use self::run::{PUSH_TAB, RUN_TAB, SETUP_TAB};
pub use self::version::pinned_models;
use crate::terminal::palette::palette;
use crate::terminal::{TerminalView, TerminalViewEvent};
pub use ade_bridge::readiness::CliVersion;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(u64);

impl TabId {
    pub fn value(self) -> u64 {
        self.0
    }
}

pub struct TerminalTab {
    pub id: TabId,
    pub name: String,
    pub agent: bool,
    pub view: Entity<TerminalView>,
    launch: Launch,
    _events: Subscription,
}

impl TerminalTab {
    pub fn command(&self) -> &Command {
        &self.launch.command
    }

    pub fn is_told_in_the_chat(&self) -> bool {
        self.launch.origin.is_told_in_the_chat()
    }
}

#[derive(Clone)]
struct Launch {
    origin: Origin,
    command: Command,
    directory: PathBuf,
}

#[derive(Default)]
struct Dock {
    tabs: Vec<TerminalTab>,
    active: Option<TabId>,
    agent_is_called: bool,
}

impl Dock {
    fn laid_out(&self) -> impl Iterator<Item = &TerminalTab> {
        self.tabs
            .iter()
            .filter(|tab| self.agent_is_called || !tab.is_told_in_the_chat())
    }

    fn in_front(&self) -> Option<&TerminalTab> {
        self.laid_out()
            .find(|tab| tab.is_told_in_the_chat())
            .or_else(|| self.tabs.iter().find(|tab| Some(tab.id) == self.active))
    }

    fn select(&mut self, tab: TabId) -> bool {
        let Some(known) = self.tabs.iter().find(|known| known.id == tab) else {
            return false;
        };
        self.agent_is_called = known.is_told_in_the_chat();
        if !self.agent_is_called {
            self.active = Some(tab);
        }
        true
    }

    fn neighbour_of(&self, at: usize) -> Option<TabId> {
        let (before, after) = self.tabs.split_at(at.min(self.tabs.len()));
        before
            .iter()
            .rev()
            .chain(after)
            .find(|tab| !tab.is_told_in_the_chat())
            .map(|tab| tab.id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalsEvent {
    AgentStarted(SessionId),
    AgentPrinted(SessionId),
    AgentMoved(SessionId),
    AgentTypedTo(SessionId),
    AgentExited {
        session: SessionId,
        code: Option<i32>,
    },
    AgentFailed(SessionId),
    AgentClosed(SessionId),
}

pub struct Terminals {
    docks: HashMap<SessionId, Dock>,
    shared_caches: HashSet<SessionId>,
    next: u64,
    shell: String,
    tools: Option<ToolServer>,
    claude: Option<CliVersion>,
    claude_program: String,
    status_line: Option<String>,
    with_its_own_line: HashSet<ProjectId>,
    host: Option<Arc<Link>>,
}

impl EventEmitter<TerminalsEvent> for Terminals {}

impl Default for Terminals {
    fn default() -> Self {
        Self::with_shell(default_shell())
    }
}

impl Terminals {
    pub fn with_shell(shell: impl Into<String>) -> Self {
        Self {
            docks: HashMap::new(),
            shared_caches: HashSet::new(),
            next: 1,
            shell: shell.into(),
            tools: None,
            claude: None,
            claude_program: self::preset::CLAUDE.to_owned(),
            status_line: None,
            with_its_own_line: HashSet::new(),
            host: None,
        }
    }

    pub fn shell(&self) -> &str {
        &self.shell
    }

    pub fn share_caches(&mut self, session: SessionId) {
        self.shared_caches.insert(session);
    }

    pub fn set_shell(&mut self, shell: impl Into<String>) {
        self.shell = shell.into();
    }

    pub fn tabs(&self, session: SessionId) -> &[TerminalTab] {
        self.docks
            .get(&session)
            .map_or(&[], |dock| dock.tabs.as_slice())
    }

    pub fn tab(&self, session: SessionId, tab: TabId) -> Option<&TerminalTab> {
        self.tabs(session).iter().find(|known| known.id == tab)
    }

    pub fn active(&self, session: SessionId) -> Option<&TerminalTab> {
        self.docks.get(&session)?.in_front()
    }

    pub fn laid_out(&self, session: SessionId) -> Vec<&TerminalTab> {
        self.docks
            .get(&session)
            .map_or_else(Vec::new, |dock| dock.laid_out().collect())
    }

    pub fn agent(&self, session: SessionId) -> Option<&TerminalTab> {
        self.tabs(session).iter().find(|tab| tab.agent)
    }

    pub fn running(&self, cx: &App) -> usize {
        self.docks
            .keys()
            .map(|session| self.running_in(*session, cx))
            .sum()
    }

    pub fn running_in(&self, session: SessionId, cx: &App) -> usize {
        self.tabs(session)
            .iter()
            .filter(|tab| tab.view.read(cx).is_running())
            .count()
    }

    pub fn busy_sessions(&self, cx: &App) -> Vec<SessionId> {
        self.docks
            .keys()
            .copied()
            .filter(|session| self.running_in(*session, cx) > 0)
            .collect()
    }

    pub fn restart(
        &mut self,
        session: SessionId,
        tab: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(known) = self.tab(session, tab) else {
            return;
        };
        let launch = known.launch.clone();
        let (view, events) = self.start(session, tab, &launch, window, cx);
        if let Some(known) = self
            .docks
            .get_mut(&session)
            .and_then(|dock| dock.tabs.iter_mut().find(|known| known.id == tab))
        {
            known.view = view;
            known._events = events;
        }
        cx.notify();
    }

    pub fn select(&mut self, session: SessionId, tab: TabId, cx: &mut Context<Self>) {
        let dock = self.docks.get_mut(&session);
        if dock.is_some_and(|dock| dock.select(tab)) {
            cx.notify();
        }
    }

    pub fn put_the_agents_away(&mut self, cx: &mut Context<Self>) {
        for dock in self.docks.values_mut() {
            if std::mem::take(&mut dock.agent_is_called) {
                cx.notify();
            }
        }
    }

    pub fn close(&mut self, session: SessionId, tab: TabId, cx: &mut Context<Self>) {
        self.ends(session, tab, cx);
        let Some(dock) = self.docks.get_mut(&session) else {
            return;
        };
        let Some(at) = dock.tabs.iter().position(|known| known.id == tab) else {
            return;
        };
        if dock.tabs.remove(at).agent {
            cx.emit(TerminalsEvent::AgentClosed(session));
        }
        if dock.active == Some(tab) {
            dock.active = dock.neighbour_of(at);
        }
        cx.notify();
    }

    pub fn forget(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.shared_caches.remove(&session);
        self.ends_all(session, cx);
        if self.docks.remove(&session).is_some() {
            cx.notify();
        }
    }

    fn open(
        &mut self,
        session: SessionId,
        launch: Launch,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let base = launch.origin.tab_name();
        let in_the_chat = launch.origin.is_told_in_the_chat();
        let id = TabId(self.next);
        self.next += 1;
        let (view, events) = self.start(session, id, &launch, window, cx);
        if front && !in_the_chat {
            view.focus_handle(cx).focus(window, cx);
        }
        let dock = self.docks.entry(session).or_default();
        let name = free_name(base, &dock.tabs);
        dock.tabs.push(TerminalTab {
            id,
            name,
            agent: launch.origin.is_agent(),
            view,
            launch,
            _events: events,
        });
        if !in_the_chat && (front || dock.active.is_none()) {
            dock.active = Some(id);
            dock.agent_is_called &= !front;
        }
        cx.notify();
        id
    }

    fn start(
        &self,
        session: SessionId,
        tab: TabId,
        launch: &Launch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TerminalView>, Subscription) {
        let mut options = SpawnOptions::new(launch.command.clone())
            .in_directory(&launch.directory)
            .with_palette(palette(cx));
        if launch.origin.is_agent() {
            options = options.with_env(ade_bridge::SESSION_VARIABLE, session.to_string());
        }
        if let Some(home) = std::env::home_dir().filter(|_| self.shared_caches.contains(&session)) {
            for (name, value) in ade_git::cache_env(&home) {
                options = options.with_env(name, value);
            }
        }
        for (name, model) in self.pins(&launch.origin) {
            options = options.with_env(*name, *model);
        }
        let seat = self.seat(session, &launch.origin);
        let view = cx.new(|cx| TerminalView::at(seat, tab.0, options, window, cx));
        let events = cx.subscribe(&view, move |this, _, event: &TerminalViewEvent, cx| {
            this.relay(session, tab, *event, cx);
        });
        (view, events)
    }

    fn starts_again(&self, session: SessionId, tab: TabId, cx: &mut Context<Self>) -> bool {
        let tab = self.tab(session, tab);
        let tab = tab.filter(|tab| tab.launch.origin.may_be_repeated());
        let view = tab.map(|tab| tab.view.clone());
        view.is_some_and(|view| view.update(cx, |view, cx| view.starts_again(cx)))
    }

    pub(crate) fn agent_starts_again(&self, session: SessionId, cx: &mut Context<Self>) -> bool {
        let agent = self.agent(session).map(|tab| tab.id);
        agent.is_some_and(|tab| self.starts_again(session, tab, cx))
    }

    fn relay(
        &mut self,
        session: SessionId,
        tab: TabId,
        event: TerminalViewEvent,
        cx: &mut Context<Self>,
    ) {
        let is_the_agents = self.tab(session, tab).is_some_and(|tab| tab.agent);
        if event == TerminalViewEvent::Typed && is_the_agents {
            cx.emit(TerminalsEvent::AgentTypedTo(session));
        }
        if event == TerminalViewEvent::Moved && is_the_agents {
            cx.emit(TerminalsEvent::AgentMoved(session));
        }
        if matches!(
            event,
            TerminalViewEvent::Typed | TerminalViewEvent::TitleChanged | TerminalViewEvent::Moved
        ) {
            return;
        }
        if !is_the_agents && matches!(event, TerminalViewEvent::Exited(_)) {
            self.starts_again(session, tab, cx);
        }
        if is_the_agents {
            match event {
                TerminalViewEvent::Started => cx.emit(TerminalsEvent::AgentStarted(session)),
                TerminalViewEvent::Printed => cx.emit(TerminalsEvent::AgentPrinted(session)),
                TerminalViewEvent::Exited(code) => {
                    cx.emit(TerminalsEvent::AgentExited { session, code });
                }
                TerminalViewEvent::Failed => cx.emit(TerminalsEvent::AgentFailed(session)),
                TerminalViewEvent::Typed
                | TerminalViewEvent::TitleChanged
                | TerminalViewEvent::Moved => {}
            }
        }
        cx.notify();
    }
}

fn free_name(base: &str, tabs: &[TerminalTab]) -> String {
    let taken = |name: &str| tabs.iter().any(|tab| tab.name == name);
    let mut name = base.to_owned();
    let mut number = 1;
    while taken(&name) {
        number += 1;
        name = format!("{base} {number}");
    }
    name
}
