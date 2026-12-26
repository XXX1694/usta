mod agent;
mod anew;
mod answers;
mod apart;
mod arrival;
mod aside;
mod at_work;
mod away;
mod back;
mod bases;
mod before;
mod begin;
mod board;
mod broke;
mod choices;
mod code;
mod collisions;
mod commands;
mod commits;
mod decisions;
mod devices;
mod docker;
mod door;
mod earlier;
mod exits;
mod farewell;
mod files;
mod first_tasks;
mod forge;
mod frame;
mod gateways;
mod git;
mod given;
mod ground;
mod groups;
mod guests;
mod history;
mod keeping;
mod kit;
mod knowledge;
mod lacks;
mod left_open;
mod link;
mod manage;
mod navigation;
mod notes;
mod of_request;
mod outlived;
mod own_words;
mod pages;
mod pair;
mod phone;
mod pointed;
mod ports;
mod proofs;
mod questions;
mod queue_acts;
mod queued;
mod readiness;
mod receive;
mod rehouse;
mod repair;
mod review;
mod rules;
mod run;
mod server;
mod services;
mod setup;
mod sharing;
mod settling;
mod side;
mod side_talk;
mod slots;
mod small;
mod spoken;
mod ssh;
mod stand_in;
mod start;
mod state;
mod steady;
mod stumble;
mod taking;
mod teams;
mod trouble;
mod undo;
mod unopened;
mod unsaved;
mod unsent;
mod variants;
mod waits;
mod ways;
mod whereabouts;
mod why;
mod wiped;
mod worklines;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::{Health, Installer};
use ade_core::{
    AgentKind, BusSubscription, EventBus, Project, ProjectId, SessionId, Store, Surface,
    TaskSession, time, title_of,
};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, EventEmitter, FocusHandle, Subscription, Task};

pub use answers::Wait;
pub(crate) use answers::is_announced;
pub use apart::PanelWanted;
pub use at_work::GitWork;
pub use away::Absence;
pub use back::{BackStands, NoPoint, hour};
pub use before::{Comparison, Judged, LookAt, Unseen};
pub use broke::{Hunt, Hunted};
pub use choices::Choices;
pub use collisions::{Between, Both, Collision, Ground as Collides};
pub use commands::{Availability, nothing_was_said};
pub use commits::ReadCommit;
pub use decisions::Kept as KeptDecision;
pub use devices::surface_of;
pub use docker::{AsksDocker, FindsDocker};
pub(crate) use files::is_a_file_near;
pub use files::{EditFile, FileMoved, ShowFile, ToTheChat};
pub use forge::{CheckLog, Drafted, Drafting, Heard, PrDeed, Refusal, TakenIssue};
pub(crate) use forge::{holds_a_key, issue_closed_by, order_of};
pub use frame::{Fit, Lead, Want, Widths, fit};
pub use git::{CommitWords, GitView, Review, SentNowhere};
pub use given::{Gift, Kind, Wrapped};
pub use ground::Look;
pub use groups::{GroupKey, HomeKey, SidebarGroup, is_moving, sidebar_groups};
pub use keeping::Door;
pub use knowledge::{Looked, Person};
pub use link::SendBlock;
pub use manage::{Ending, given_name};
pub use navigation::{Chapter, PanelTab};
pub use of_request::{OfRequest, Read};
pub use pages::Back;
pub use pair::Half;
pub(crate) use queue_acts::why_refused;
pub use queued::Queued;
pub use readiness::Watching;
pub use repair::{Going, Probe};
pub(crate) use review::{FETCH_LINE, PUSH_LINE};
pub use review::{GitAction, GitNote};
pub use rules::{RuleCard, RuleFile, RuleStands, own_words};
pub use run::RunState;
pub(crate) use server::TAKES_LONG;
pub use setup::{ProjectSetup, Saved};
pub use sharing::{Does, Edited, Hand, Where};
pub use side_talk::{Answered, SideQuestion, question_beside};
pub use slots::{Along, Fork, Forks, LeftBehind, SlotRow, SlotStart, Standing, Worktrees};
pub use spoken::{SpokenPlace, Talked};
pub use stand_in::ForTheStage;
pub(crate) use stand_in::{pretended, pretended_merge};
pub use start::Link;
pub(crate) use state::own_words::is_said_by_usta;
pub use state::{Change, CockpitState, rests};
pub use taking::Taking;
pub(crate) use teams::Awaited;
pub use trouble::Trouble;
pub(crate) use unsaved::{ToSave, unsaved_told};
pub use variants::{Before, Lacks};
pub(crate) use waits::{PanelStood, Place};
pub use ways::{Ways, lead, name_of, none_worked};
pub use why::{Asked, Why};

use crate::board::Desk;
use crate::bridge;
use crate::demo_ground::DemoGround;
use crate::pen::Pen;
use crate::signal::{Lines, Turns};
use crate::terminals::Terminals;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CenterView {
    #[default]
    Home,
    Session,
    Project(ade_core::ProjectId),
    Board,
    Variants(ade_core::VariantGroupId),
    Code,
    Settings,
}

pub struct Cockpit {
    state: CockpitState,
    bus: Option<EventBus>,
    terminals: Entity<Terminals>,
    selected: Option<SessionId>,
    view: CenterView,
    before_code: CenterView,
    before_settings: CenterView,
    file_in_front: Option<PathBuf>,
    leads_to: Option<navigation::Chapter>,
    pinned: Vec<SessionId>,
    panel_tab: PanelTab,
    panel_collapsed: bool,
    frame: frame::Frame,
    terminal_maximized: bool,
    surface: Option<Surface>,
    skipped: u64,
    watch: readiness::Watch,
    arrival: arrival::Arrival,
    codex: Availability,
    guests: Option<Vec<String>>,
    hooks: Option<Installer>,
    health: HashMap<ProjectId, Health>,
    reviewed: HashSet<ProjectId>,
    store: Option<Arc<Store>>,
    pen: Option<Pen>,
    loaded: HashSet<SessionId>,
    earlier: earlier::Earlier,
    steady: steady::Steady,
    away: away::Away,
    pair: pair::Pair,
    page_focus: FocusHandle,
    turns: Turns,
    lines: Lines,
    worklines: worklines::Worklines,
    of_requests: of_request::OfRequests,
    resync: history::Resync,
    search: spoken::Search,
    pages: pages::Pages,
    proofs: proofs::Proofs,
    before: before::Before,
    links: link::AgentLinks,
    repairs: repair::Repairs,
    kept: unsent::Kept,
    settling: settling::Settling,
    keeping: keeping::Keeping,
    setups: setup::Setups,
    gits: git::Gits,
    forge: forge::Forge,
    commits: commits::Commits,
    grounds: ground::Grounds,
    reviews: review::Reviews,
    slots: slots::Slots,
    sharing: sharing::Sharing,
    collisions: collisions::Collisions,
    rules: rules::Rules,
    servers: server::Servers,
    ssh: ssh::Ssh,
    ports: ports::Ports,
    shelf: bases::Shelf,
    backs: back::Backs,
    hunts: broke::Hunts,
    reasons_need_no_git: bool,
    services: services::Services,
    lacks: lacks::Lacks,
    devices: devices::Devices,
    desk: Entity<Desk>,
    person: Option<Person>,
    demo_ground: Option<DemoGround>,
    decided: decisions::Decisions,
    tried: variants::Tried,
    small: small::Small,
    stand_ins: stand_in::StandIns,
    unopened: unopened::Unopened,
    at_the_host: queued::AtTheHost,
    phones: phone::Phones,
    side_talks: side_talk::SideTalks,
    takings: taking::Takings,
    _pump: Option<Task<()>>,
    _events: [Subscription; 3],
}

impl EventEmitter<Change> for Cockpit {}

impl Cockpit {
    pub fn new(
        subscription: Option<BusSubscription>,
        bus: Option<EventBus>,
        cx: &mut Context<Self>,
    ) -> Self {
        let terminals = cx.new(|_| Terminals::default());
        let terminal_events = Self::hears_the_terminals(&terminals, cx);
        cx.observe_global::<crate::look::Look>(Self::holds_the_words)
            .detach();
        cx.observe_global::<crate::tongue::Spoken>(Self::says_it_anew)
            .detach();
        let setups = cx.observe(&terminals, |this, _, cx| this.follow_the_setups(cx));
        let services = services::Services::beside(&terminals, cx);
        let desk = cx.new(|_| Desk::default());
        cx.subscribe(&desk, Self::compare_what_ended).detach();
        cx.subscribe_self(Self::a_line_hears).detach();
        Self {
            state: CockpitState::since(time::now()),
            bus,
            terminals,
            selected: None,
            view: CenterView::Home,
            before_code: CenterView::Home,
            before_settings: CenterView::Home,
            file_in_front: None,
            leads_to: None,
            pinned: Vec::new(),
            panel_tab: PanelTab::Changes,
            panel_collapsed: false,
            frame: frame::Frame::default(),
            terminal_maximized: false,
            surface: None,
            skipped: 0,
            watch: readiness::Watch::default(),
            arrival: arrival::Arrival::default(),
            codex: Availability::Unknown,
            guests: None,
            hooks: None,
            health: HashMap::new(),
            reviewed: HashSet::new(),
            store: None,
            pen: None,
            loaded: HashSet::new(),
            earlier: earlier::Earlier::default(),
            steady: steady::Steady::default(),
            away: away::Away::default(),
            pair: pair::Pair::default(),
            page_focus: cx.focus_handle(),
            turns: Turns::default(),
            lines: Lines::default(),
            worklines: worklines::Worklines::default(),
            of_requests: of_request::OfRequests::default(),
            resync: history::Resync::default(),
            search: spoken::Search::default(),
            pages: pages::Pages::default(),
            proofs: proofs::Proofs::default(),
            before: before::Before::default(),
            links: link::AgentLinks::default(),
            repairs: repair::Repairs::default(),
            kept: unsent::Kept::default(),
            settling: settling::Settling::default(),
            keeping: keeping::Keeping::default(),
            setups: setup::Setups::default(),
            gits: git::Gits::default(),
            forge: forge::Forge::default(),
            commits: commits::Commits::default(),
            grounds: ground::Grounds::default(),
            reviews: review::Reviews::default(),
            slots: slots::Slots::default(),
            sharing: sharing::Sharing::default(),
            collisions: collisions::Collisions::default(),
            rules: rules::Rules::default(),
            servers: server::Servers::default(),
            ssh: ssh::Ssh::default(),
            ports: ports::Ports::default(),
            shelf: bases::Shelf::default(),
            backs: back::Backs::default(),
            hunts: broke::Hunts::default(),
            reasons_need_no_git: false,
            services,
            lacks: lacks::Lacks::default(),
            devices: devices::Devices::default(),
            desk,
            person: None,
            demo_ground: None,
            decided: decisions::Decisions::default(),
            tried: variants::Tried::default(),
            small: small::Small::default(),
            stand_ins: stand_in::StandIns::default(),
            unopened: unopened::Unopened::default(),
            at_the_host: queued::AtTheHost::default(),
            phones: phone::Phones::default(),
            side_talks: side_talk::SideTalks::default(),
            takings: taking::Takings::default(),
            _pump: subscription.map(|subscription| bridge::pump(subscription, cx, Self::receive)),
            _events: [
                terminal_events,
                cx.observe_self(|this, cx| {
                    this.follow_troubles(cx);
                    this.keep_up_with_the_prs(cx);
                    this.lines.forget();
                    this.sees_what_fell();
                    this.sees_who_asks();
                    this.looks_at_the_project_after_a_merge(cx);
                    this.the_lines_learn_the_proofs();
                }),
                setups,
            ],
        }
    }

    pub fn use_demo_ground(&mut self, ground: Option<DemoGround>) {
        self.demo_ground = ground;
    }

    pub fn use_person(&mut self, person: Option<Person>) {
        self.person = person;
        self.lends_the_rulebook();
    }

    pub fn terminals(&self) -> &Entity<Terminals> {
        &self.terminals
    }

    pub fn availability(&self, agent: AgentKind) -> Availability {
        match agent {
            AgentKind::Claude => self.claude_availability(),
            AgentKind::Codex => self.codex,
            AgentKind::Shell | AgentKind::Acp => Availability::Found,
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

    pub(crate) fn last_request(&self, session: &TaskSession) -> Option<String> {
        let timeline = self.state.timeline(session.id)?;
        let asked = self.turns.last_request(session.id, timeline)?;
        let is_the_name = title_of(&asked).as_deref() == Some(&*session.title);
        (!is_the_name).then_some(asked)
    }

    pub(crate) fn has_edited(&self, session: &TaskSession) -> Option<bool> {
        let timeline = self.state.timeline(session.id);
        let timeline = timeline.filter(|_| session.talks_in_the_chat())?;
        Some(self.turns.has_edited(session.id, timeline))
    }

    pub(crate) fn turns(&self) -> &Turns {
        &self.turns
    }

    pub(crate) fn lines(&self) -> &Lines {
        &self.lines
    }

    pub fn skipped_events(&self) -> u64 {
        self.skipped
    }
}
