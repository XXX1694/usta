mod preset;
mod run;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use ade_core::{SessionId, TaskSession};
use ade_terminal::{Command, SpawnOptions, default_shell};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, EventEmitter, Focusable, Subscription, Window};

pub use self::preset::{Offer, Preset, ToolServer, agent_command, agent_program, resume_command};
pub use self::run::{RUN_TAB, SETUP_TAB};
use crate::prefs;
use crate::terminal::palette::palette;
use crate::terminal::{TerminalView, TerminalViewEvent};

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
    command: Command,
    directory: PathBuf,
    _events: Subscription,
}

impl TerminalTab {
    pub fn command(&self) -> &Command {
        &self.command
    }
}

struct Start {
    name: &'static str,
    agent: bool,
    front: bool,
    command: Command,
    directory: PathBuf,
}

#[derive(Default)]
struct Dock {
    tabs: Vec<TerminalTab>,
    active: Option<TabId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalsEvent {
    AgentStarted(SessionId),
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
        }
    }

    pub fn offer_tools(&mut self, tools: ToolServer) {
        self.tools = Some(tools);
    }

    fn offer(&self, cx: &App) -> Option<Offer<'_>> {
        self.tools.as_ref().map(|server| Offer {
            server,
            unasked: prefs::current(cx).allow_device_tools,
        })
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
        let dock = self.docks.get(&session)?;
        dock.tabs.iter().find(|tab| Some(tab.id) == dock.active)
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

    pub fn open_agent(
        &mut self,
        session: &TaskSession,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let start = Start {
            name: Preset::ALL
                .into_iter()
                .find(|preset| preset.agent() == session.agent)
                .map_or("Agent", Preset::tab_name),
            agent: true,
            front: true,
            command: agent_command(&self.shell, session, self.offer(cx)),
            directory: session.project_root.clone(),
        };
        self.open(session.id, start, window, cx)
    }

    pub fn resume_agent(
        &mut self,
        session: &TaskSession,
        conversation: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<TabId> {
        let command = resume_command(&self.shell, session, conversation, self.offer(cx))?;
        let known = self.agent(session.id).map(|tab| tab.id);
        let Some(tab) = known else {
            let start = Start {
                name: Preset::Claude.tab_name(),
                agent: true,
                front: true,
                command,
                directory: session.project_root.clone(),
            };
            return Some(self.open(session.id, start, window, cx));
        };
        if let Some(dock) = self.docks.get_mut(&session.id) {
            dock.active = Some(tab);
            if let Some(known) = dock.tabs.iter_mut().find(|known| known.id == tab) {
                known.command = command;
            }
        }
        self.restart(session.id, tab, window, cx);
        Some(tab)
    }

    pub fn running_agent(&self, session: SessionId, cx: &App) -> Option<Entity<TerminalView>> {
        let tab = self.agent(session)?;
        tab.view.read(cx).is_running().then(|| tab.view.clone())
    }

    pub fn open_preset(
        &mut self,
        session: SessionId,
        directory: &Path,
        preset: Preset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let start = Start {
            name: preset.tab_name(),
            agent: false,
            front: true,
            command: preset.command(&self.shell),
            directory: directory.to_path_buf(),
        };
        self.open(session, start, window, cx)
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
        let agent = known.agent;
        let options = SpawnOptions::new(known.command.clone()).in_directory(&known.directory);
        let (view, events) = self.start(session, tab, agent, options, window, cx);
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
        if let Some(dock) = self.docks.get_mut(&session)
            && dock.tabs.iter().any(|known| known.id == tab)
        {
            dock.active = Some(tab);
            cx.notify();
        }
    }

    pub fn close(&mut self, session: SessionId, tab: TabId, cx: &mut Context<Self>) {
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
            dock.active = dock
                .tabs
                .get(at.saturating_sub(1))
                .or(dock.tabs.first())
                .map(|neighbour| neighbour.id);
        }
        cx.notify();
    }

    pub fn forget(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.shared_caches.remove(&session);
        if self.docks.remove(&session).is_some() {
            cx.notify();
        }
    }

    pub fn focus_active(&self, session: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.active(session) {
            tab.view.focus_handle(cx).focus(window, cx);
        }
    }

    fn open(
        &mut self,
        session: SessionId,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let Start {
            name: base,
            agent,
            front,
            command,
            directory,
        } = start;
        let id = TabId(self.next);
        self.next += 1;
        let options = SpawnOptions::new(command.clone()).in_directory(&directory);
        let (view, events) = self.start(session, id, agent, options, window, cx);
        if front {
            view.focus_handle(cx).focus(window, cx);
        }
        let dock = self.docks.entry(session).or_default();
        let twins = dock
            .tabs
            .iter()
            .filter(|tab| tab.name == base || tab.name.starts_with(&format!("{base} ")))
            .count();
        let name = if twins == 0 {
            base.to_owned()
        } else {
            format!("{base} {}", twins + 1)
        };
        dock.tabs.push(TerminalTab {
            id,
            name,
            agent,
            view,
            command,
            directory,
            _events: events,
        });
        if front || dock.active.is_none() {
            dock.active = Some(id);
        }
        cx.notify();
        id
    }

    fn start(
        &self,
        session: SessionId,
        tab: TabId,
        agent: bool,
        options: SpawnOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TerminalView>, Subscription) {
        let mut options = options.with_palette(palette(cx));
        if agent {
            options = options.with_env(ade_bridge::SESSION_VARIABLE, session.to_string());
        }
        if let Some(home) = std::env::home_dir().filter(|_| self.shared_caches.contains(&session)) {
            for (name, value) in ade_git::cache_env(&home) {
                options = options.with_env(name, value);
            }
        }
        let view = cx.new(|cx| TerminalView::new(tab.0, options, window, cx));
        let events = cx.subscribe(&view, move |this, _, event: &TerminalViewEvent, cx| {
            this.relay(session, tab, *event, cx);
        });
        (view, events)
    }

    fn relay(
        &mut self,
        session: SessionId,
        tab: TabId,
        event: TerminalViewEvent,
        cx: &mut Context<Self>,
    ) {
        if self.tab(session, tab).is_some_and(|tab| tab.agent) {
            match event {
                TerminalViewEvent::Started => cx.emit(TerminalsEvent::AgentStarted(session)),
                TerminalViewEvent::Exited(code) => {
                    cx.emit(TerminalsEvent::AgentExited { session, code });
                }
                TerminalViewEvent::Failed => cx.emit(TerminalsEvent::AgentFailed(session)),
                TerminalViewEvent::TitleChanged => {}
            }
        }
        cx.notify();
    }
}
