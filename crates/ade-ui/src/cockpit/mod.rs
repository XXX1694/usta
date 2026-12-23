mod agent;
mod answers;
mod arrival;
mod begin;
mod board;
mod choices;
mod commands;
mod commits;
mod devices;
mod earlier;
mod exits;
mod farewell;
mod files;
mod frame;
mod gateways;
mod git;
mod ground;
mod groups;
mod history;
mod keeping;
mod kit;
mod lacks;
mod link;
mod manage;
mod navigation;
mod outlived;
mod questions;
mod readiness;
mod rehouse;
mod repair;
mod review;
mod run;
mod server;
mod setup;
mod sharing;
mod side;
mod slots;
mod stand_in;
mod start;
mod state;
mod teams;
mod trouble;
mod undo;
mod unsent;
mod whereabouts;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ade_bridge::{Health, Installer};
use ade_core::{
    AgentKind, BusRecv, BusSubscription, EventBus, Project, ProjectId, SessionId, Store, Surface,
    TaskSession, UserReply,
};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, EventEmitter, Subscription, Task};

pub use answers::Wait;
pub use choices::Choices;
pub use commands::{Availability, nothing_was_said};
pub use commits::ReadCommit;
pub use devices::surface_of;
pub use files::ShowFile;
pub use frame::{Fit, Lead, Want, Widths, fit};
pub use git::{GitView, Review};
pub use ground::Look;
pub use groups::{
    GroupKey, HomeKey, HomeSection, SidebarGroup, home_sections, is_moving, sidebar_groups,
};
pub use keeping::Door;
pub use link::SendBlock;
pub use manage::{Ending, given_name};
pub use navigation::PanelTab;
pub use readiness::Watching;
pub use repair::{Going, Probe};
pub(crate) use review::{FETCH_LINE, PUSH_LINE};
pub use review::{GitAction, GitNote};
pub use run::RunState;
pub use setup::{ProjectSetup, Saved};
pub use slots::{SlotRow, SlotStart, Standing, Worktrees};
pub use start::Link;
pub use state::{Change, CockpitState, rests};
pub use trouble::Trouble;

use crate::board::Desk;
use crate::bridge;
use crate::terminals::Terminals;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CenterView {
    #[default]
    Home,
    Session,
    Project(ade_core::ProjectId),
    Board,
    Settings,
}

pub struct Cockpit {
    state: CockpitState,
    bus: Option<EventBus>,
    terminals: Entity<Terminals>,
    selected: Option<SessionId>,
    view: CenterView,
    pinned: Vec<SessionId>,
    pending_only: bool,
    panel_tab: PanelTab,
    panel_collapsed: bool,
    frame: frame::Frame,
    terminal_maximized: bool,
    surface: Option<Surface>,
    skipped: u64,
    watch: readiness::Watch,
    arrival: arrival::Arrival,
    codex: Availability,
    hooks: Option<Installer>,
    health: HashMap<ProjectId, Health>,
    reviewed: HashSet<ProjectId>,
    store: Option<Arc<Store>>,
    loaded: HashSet<SessionId>,
    earlier: earlier::Earlier,
    resyncing: bool,
    links: link::AgentLinks,
    repairs: repair::Repairs,
    kept: unsent::Kept,
    keeping: keeping::Keeping,
    setups: setup::Setups,
    gits: git::Gits,
    commits: commits::Commits,
    grounds: ground::Grounds,
    reviews: review::Reviews,
    slots: slots::Slots,
    sharing: sharing::Sharing,
    servers: server::Servers,
    lacks: lacks::Lacks,
    devices: devices::Devices,
    desk: Entity<Desk>,
    stand_ins: stand_in::StandIns,
    _pump: Option<Task<()>>,
    _events: [Subscription; 2],
}

impl EventEmitter<Change> for Cockpit {}

impl Cockpit {
    pub fn new(
        subscription: Option<BusSubscription>,
        bus: Option<EventBus>,
        cx: &mut Context<Self>,
    ) -> Self {
        let terminals = cx.new(|_| Terminals::default());
        let terminal_events = cx.subscribe(&terminals, Self::on_terminal_event);
        Self {
            state: CockpitState::default(),
            bus,
            terminals,
            selected: None,
            view: CenterView::Home,
            pinned: Vec::new(),
            pending_only: false,
            panel_tab: PanelTab::Changes,
            panel_collapsed: false,
            frame: frame::Frame::default(),
            terminal_maximized: false,
            surface: None,
            skipped: 0,
            watch: readiness::Watch::default(),
            arrival: arrival::Arrival::default(),
            codex: Availability::Unknown,
            hooks: None,
            health: HashMap::new(),
            reviewed: HashSet::new(),
            store: None,
            loaded: HashSet::new(),
            earlier: earlier::Earlier::default(),
            resyncing: false,
            links: link::AgentLinks::default(),
            repairs: repair::Repairs::default(),
            kept: unsent::Kept::default(),
            keeping: keeping::Keeping::default(),
            setups: setup::Setups::default(),
            gits: git::Gits::default(),
            commits: commits::Commits::default(),
            grounds: ground::Grounds::default(),
            reviews: review::Reviews::default(),
            slots: slots::Slots::default(),
            sharing: sharing::Sharing::default(),
            servers: server::Servers::default(),
            lacks: lacks::Lacks::default(),
            devices: devices::Devices::default(),
            desk: cx.new(|_| Desk::default()),
            stand_ins: stand_in::StandIns::default(),
            _pump: subscription.map(|subscription| bridge::pump(subscription, cx, Self::receive)),
            _events: [
                terminal_events,
                cx.observe_self(|this, cx| this.follow_troubles(cx)),
            ],
        }
    }

    pub fn terminals(&self) -> &Entity<Terminals> {
        &self.terminals
    }

    pub fn terminal_maximized(&self) -> bool {
        self.terminal_maximized
            && !self.panel_collapsed
            && self.panel_tab == PanelTab::Terminal
            && self.view == CenterView::Session
    }

    pub fn availability(&self, agent: AgentKind) -> Availability {
        match agent {
            AgentKind::Claude => self.claude_availability(),
            AgentKind::Codex => self.codex,
            AgentKind::Shell => Availability::Found,
        }
    }

    pub fn state(&self) -> &CockpitState {
        &self.state
    }

    pub fn view(&self) -> CenterView {
        self.view
    }

    pub fn selected(&self) -> Option<SessionId> {
        self.selected
    }

    pub fn selected_session(&self) -> Option<&Arc<TaskSession>> {
        self.selected.and_then(|id| self.state.session(id))
    }

    pub fn selected_project(&self) -> Option<&Arc<Project>> {
        self.selected_session()
            .and_then(|session| self.state.project_of(session))
    }

    pub fn pinned(&self) -> &[SessionId] {
        &self.pinned
    }

    pub fn is_pinned(&self, id: SessionId) -> bool {
        self.pinned.contains(&id)
    }

    pub fn pending_only(&self) -> bool {
        self.pending_only
    }

    pub fn panel_tab(&self) -> PanelTab {
        match self.panel_tab {
            PanelTab::Team if self.team().is_none() => PanelTab::Changes,
            tab => tab,
        }
    }

    pub fn active_surface(&self) -> Option<Surface> {
        let project = self.selected_project()?;
        let devices = self
            .selected
            .map(|id| self.device_surfaces(id))
            .unwrap_or_default();
        [self.surface_of_the_agent(), self.surface]
            .into_iter()
            .flatten()
            .find(|surface| project.has_surface(*surface) || devices.contains(surface))
            .or_else(|| project.surfaces.first().copied())
            .or_else(|| devices.first().copied())
    }

    pub fn skipped_events(&self) -> u64 {
        self.skipped
    }

    pub fn receive(&mut self, batch: Vec<BusRecv>, cx: &mut Context<Self>) {
        let mut changes = Vec::new();
        let busy = self.terminals.read(cx).busy_sessions(cx);
        self.state.protect(
            self.selected
                .iter()
                .chain(&self.earlier.wanted)
                .chain(&self.pinned)
                .copied()
                .chain(busy),
        );
        let mut lagged = false;
        for message in &batch {
            match message {
                BusRecv::Event(event) => self.state.apply(event, &mut changes),
                BusRecv::Lagged(skipped) => {
                    lagged = true;
                    self.skipped += skipped;
                    tracing::warn!(
                        skipped,
                        total = self.skipped,
                        "the cockpit missed events from the bus"
                    );
                }
                BusRecv::Closed => {}
            }
        }
        for change in &changes {
            if let Change::SessionRemoved(id) = *change {
                self.links.forget(id);
                self.repairs.forget(id);
                self.sharing.forget(id);
                self.servers.forget(id);
                self.loaded.remove(&id);
                self.pinned.retain(|pinned| *pinned != id);
                if self.selected == Some(id) {
                    self.selected = None;
                    self.view = CenterView::Home;
                }
                self.terminals
                    .update(cx, |terminals, cx| terminals.forget(id, cx));
                self.release_device(id, cx);
            }
            cx.emit(*change);
        }
        self.follow_devices(&batch, cx);
        self.follow_edits(&batch);
        self.hear_commits(&batch);
        self.show_the_first_work(cx);
        if changes.contains(&Change::Projects) {
            self.review_hooks(cx);
            self.look_at_the_ground(cx);
        }
        self.hear_answers(&changes);
        self.confirm_modes(&changes, cx);
        self.follow_questions(&changes, cx);
        self.follow_setups(&changes, cx);
        self.follow_git(&changes, cx);
        if lagged {
            self.resync(cx);
        }
        if !batch.is_empty() {
            self.follow_earlier(cx);
            self.keep_looking(cx);
            cx.notify();
        }
    }

    pub fn review_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.show_panel(PanelTab::Changes, cx);
        self.open_session(id, cx);
    }

    pub fn toggle_pin(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.hold(id, cx);
        match self.pinned.iter().position(|pinned| *pinned == id) {
            Some(at) => {
                self.pinned.remove(at);
            }
            None => self.pinned.push(id),
        }
        self.follow_earlier(cx);
        cx.notify();
    }

    pub fn set_pending_only(&mut self, pending_only: bool, cx: &mut Context<Self>) {
        if self.pending_only != pending_only {
            self.pending_only = pending_only;
            cx.notify();
        }
    }

    pub fn show_panel(&mut self, tab: PanelTab, cx: &mut Context<Self>) {
        self.turn_from_commit();
        self.panel_tab = tab;
        self.reveal_panel();
        if tab != PanelTab::Terminal {
            self.terminal_maximized = false;
        }
        cx.notify();
    }

    pub fn show_chat(&mut self, cx: &mut Context<Self>) {
        if self.terminal_maximized() {
            self.terminal_maximized = false;
            cx.notify();
        }
    }

    pub fn show_surface(&mut self, surface: Surface, cx: &mut Context<Self>) {
        self.surface = Some(surface);
        self.stay_on(surface);
        cx.notify();
    }

    pub fn reply(&self, reply: UserReply) -> bool {
        match &self.bus {
            Some(bus) => {
                bus.publish_reply(reply);
                true
            }
            None => false,
        }
    }
}
