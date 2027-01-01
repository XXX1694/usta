use std::path::PathBuf;

use ade_core::{AgentKind, ProjectId, SessionId, TaskSession};
use ade_terminal::{Command, SpawnOptions};
use gpui_kit::{App, Context, Entity, Window};

use ade_bridge::Installer;
use ade_bridge::readiness::{CliVersion, Installed};
use ade_host::launch::{Kit, NightPhone, pinned_models};
use ade_host::wire::Outfit;

use super::lent::Lent;
use super::preset::{Host, Offer, Preset, ToolServer, agent_command, resume_command};
use super::run::PUSH_TAB;
use super::{Launch, TabId, Terminals};
use crate::terminal::TerminalView;
use crate::{menu_bar, prefs};

const HISTORY_BESIDE_THE_CHAT: usize = 3_000;

type Variable = (&'static str, &'static str);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Origin {
    Agent {
        kind: AgentKind,
        resumed: Option<String>,
    },
    Preset(Preset),
    Line(&'static str),
    Server(String),
    Log(String),
}

impl Origin {
    pub(super) fn tab_name(&self) -> &str {
        match self {
            Origin::Agent { kind, .. } => Preset::ALL
                .into_iter()
                .find(|preset| preset.agent() == *kind)
                .map_or("Agent", Preset::tab_name),
            Origin::Preset(preset) => preset.tab_name(),
            Origin::Line(name) => name,
            Origin::Server(name) | Origin::Log(name) => name,
        }
    }

    pub(super) fn may_be_repeated(&self) -> bool {
        !matches!(self, Origin::Line(PUSH_TAB) | Origin::Log(_))
    }

    pub(super) fn is_told_in_the_chat(&self) -> bool {
        matches!(
            self,
            Origin::Agent {
                kind: AgentKind::Claude,
                ..
            }
        )
    }

    pub(super) fn is_agent(&self) -> bool {
        matches!(self, Origin::Agent { .. })
    }

    fn runs_claude(&self) -> bool {
        match self {
            Origin::Agent { kind, .. } => *kind == AgentKind::Claude,
            Origin::Preset(preset) => preset.agent() == AgentKind::Claude,
            Origin::Line(_) | Origin::Server(_) | Origin::Log(_) => false,
        }
    }
}

impl Terminals {
    pub(super) fn options(&self, session: SessionId, launch: &Launch) -> SpawnOptions {
        let mut options = SpawnOptions::new(launch.command.clone()).in_directory(&launch.directory);
        if launch.origin.is_told_in_the_chat() {
            let (name, value) = ade_bridge::NO_SUGGESTIONS;
            options = options.with_scrollback(HISTORY_BESIDE_THE_CHAT);
            options = options.with_env(name, value);
        }
        if launch.origin.is_agent() {
            options = options.with_env(ade_bridge::SESSION_VARIABLE, session.to_string());
        }
        if let Some(home) = std::env::home_dir().filter(|_| self.shared_caches.contains(&session)) {
            for (name, value) in ade_git::cache_env(&home) {
                options = options.with_env(name, value);
            }
        }
        let own_env = self.own_env.get(&launch.directory);
        for (name, value) in own_env.into_iter().flatten() {
            options = options.with_env(name, value);
        }
        let port = self.ports.get(&launch.directory).copied();
        for (name, value) in port.map(ade_git::port_env).into_iter().flatten() {
            options = options.with_env(name, value);
        }
        for (name, model) in self.pins(&launch.origin) {
            options = options.with_env(*name, *model);
        }
        options
    }

    pub fn offer_tools(&mut self, tools: ToolServer) {
        self.tools = Some(tools);
    }

    pub fn use_claude_version(&mut self, version: Option<CliVersion>) {
        self.claude = version;
    }

    pub fn outfit(&self, worktrees: PathBuf, phone: NightPhone, cx: &App) -> Outfit {
        let host = Host {
            shell: &self.shell,
            claude: &self.claude_program,
            settings: self.lent.as_ref().map(|lent| lent.settings(false)),
        };
        let runs = Origin::Preset(Preset::Claude);
        let pins = self.pins(&runs);
        let pins = pins.map(|(name, model)| ((*name).to_owned(), (*model).to_owned()));
        let kit = Kit {
            pins: pins.collect(),
            ..host.kit(self.offer(cx))
        };
        Outfit {
            kit,
            worktrees,
            phone,
            lid_closed: prefs::read(cx).lid_closed,
            menu_bar: menu_bar::is_wanted(cx),
        }
    }

    pub fn claude_version(&self) -> Option<CliVersion> {
        self.claude
    }

    pub fn use_claude(&mut self, installed: &Installed) {
        self.claude = installed.version;
        self.claude_program = installed.program();
    }

    pub fn claude_program(&self) -> &str {
        &self.claude_program
    }

    pub fn lend_the_hooks(&mut self, installer: Installer) {
        self.lent = Some(Lent::of(installer));
    }

    pub fn note_the_status_line(&mut self, project: ProjectId, is_its_own: bool) {
        match is_its_own {
            true => self.with_its_own_line.insert(project),
            false => self.with_its_own_line.remove(&project),
        };
    }

    fn host(&self, session: &TaskSession) -> Host<'_> {
        let project = session.project_id;
        let is_its_own = project.is_some_and(|it| self.with_its_own_line.contains(&it));
        Host {
            shell: &self.shell,
            claude: &self.claude_program,
            settings: self.lent.as_ref().map(|lent| lent.settings(is_its_own)),
        }
    }

    fn offer(&self, cx: &App) -> Option<Offer<'_>> {
        self.tools.as_ref().map(|server| Offer {
            server,
            unasked: prefs::read(cx).allow_device_tools,
            compact_at: prefs::read(cx).compact_at,
        })
    }

    pub(super) fn pins(&self, origin: &Origin) -> impl Iterator<Item = &'static Variable> {
        let pinned = if origin.runs_claude() {
            pinned_models(self.claude)
        } else {
            &[]
        };
        pinned
            .iter()
            .filter(|(name, _)| std::env::var_os(name).is_none())
    }

    pub fn open_agent(
        &mut self,
        session: &TaskSession,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let launch = Launch {
            origin: Origin::Agent {
                kind: session.agent,
                resumed: None,
            },
            command: agent_command(self.host(session), session, self.offer(cx)),
            directory: session.project_root.clone(),
        };
        self.open(session.id, launch, front, window, cx)
    }

    pub fn run_agent(
        &mut self,
        session: &TaskSession,
        conversation: Option<&str>,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<TabId> {
        let origin = Origin::Agent {
            kind: session.agent,
            resumed: conversation.map(str::to_owned),
        };
        let launch = Launch {
            command: self.command_now(&origin, session, cx)?,
            origin,
            directory: session.project_root.clone(),
        };
        let Some(tab) = self.agent(session.id).map(|tab| tab.id) else {
            return Some(self.open(session.id, launch, front, window, cx));
        };
        let in_the_chat = launch.origin.is_told_in_the_chat();
        self.relaunch(session.id, tab, launch);
        if !in_the_chat {
            self.select(session.id, tab, cx);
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
        session: &TaskSession,
        preset: Preset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let launch = Launch {
            origin: Origin::Preset(preset),
            command: preset.command(self.host(session), session),
            directory: session.project_root.clone(),
        };
        self.open(session.id, launch, true, window, cx)
    }

    pub fn start_again(
        &mut self,
        session: &TaskSession,
        tab: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(known) = self.tab(session.id, tab).map(|tab| tab.launch.clone()) else {
            return;
        };
        if let Some(command) = self.command_now(&known.origin, session, cx) {
            self.relaunch(session.id, tab, Launch { command, ..known });
        }
        self.restart(session.id, tab, window, cx);
    }

    fn command_now(&self, origin: &Origin, session: &TaskSession, cx: &App) -> Option<Command> {
        match origin {
            Origin::Agent { resumed: None, .. } => {
                Some(agent_command(self.host(session), session, self.offer(cx)))
            }
            Origin::Agent {
                resumed: Some(conversation),
                ..
            } => resume_command(self.host(session), session, conversation, self.offer(cx)),
            Origin::Preset(preset) => Some(preset.command(self.host(session), session)),
            Origin::Line(_) | Origin::Server(_) | Origin::Log(_) => None,
        }
    }

    pub(super) fn relaunch(&mut self, session: SessionId, tab: TabId, launch: Launch) {
        if let Some(known) = self
            .docks
            .get_mut(&session)
            .and_then(|dock| dock.tabs.iter_mut().find(|known| known.id == tab))
        {
            known.launch = launch;
        }
    }
}
