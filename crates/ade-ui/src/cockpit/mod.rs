mod groups;
mod state;

use std::sync::Arc;

use ade_core::{
    BusRecv, BusSubscription, EventBus, Project, SessionId, Surface, TaskSession, UserReply,
};
use gpui_kit::{Context, EventEmitter, Task};

pub use groups::{GroupKey, SidebarGroup, sidebar_groups};
pub use state::{Change, CockpitState, is_pending};

use crate::bridge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CenterView {
    #[default]
    Home,
    Session,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelTab {
    #[default]
    Changes,
    Preview,
    Terminal,
}

impl PanelTab {
    pub const ALL: [PanelTab; 3] = [PanelTab::Changes, PanelTab::Preview, PanelTab::Terminal];

    pub fn label(self) -> &'static str {
        match self {
            PanelTab::Changes => "Changes",
            PanelTab::Preview => "Preview",
            PanelTab::Terminal => "Terminal",
        }
    }
}

pub struct Cockpit {
    state: CockpitState,
    replies: Option<EventBus>,
    selected: Option<SessionId>,
    view: CenterView,
    pinned: Vec<SessionId>,
    pending_only: bool,
    panel_tab: PanelTab,
    panel_collapsed: bool,
    surface: Option<Surface>,
    skipped: u64,
    _pump: Option<Task<()>>,
}

impl EventEmitter<Change> for Cockpit {}

impl Cockpit {
    pub fn new(
        subscription: Option<BusSubscription>,
        replies: Option<EventBus>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            state: CockpitState::default(),
            replies,
            selected: None,
            view: CenterView::Home,
            pinned: Vec::new(),
            pending_only: false,
            panel_tab: PanelTab::Changes,
            panel_collapsed: false,
            surface: None,
            skipped: 0,
            _pump: subscription.map(|subscription| bridge::pump(subscription, cx, Self::receive)),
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
        self.panel_tab
    }

    pub fn panel_collapsed(&self) -> bool {
        self.panel_collapsed
    }

    pub fn can_send(&self) -> bool {
        false
    }

    pub fn active_surface(&self) -> Option<Surface> {
        let project = self.selected_project()?;
        self.surface
            .filter(|surface| project.has_surface(*surface))
            .or_else(|| project.surfaces.first().copied())
    }

    pub fn skipped_events(&self) -> u64 {
        self.skipped
    }

    pub fn receive(&mut self, batch: Vec<BusRecv>, cx: &mut Context<Self>) {
        let mut changes = Vec::new();
        self.state
            .protect(self.selected.iter().chain(&self.pinned).copied());
        for message in &batch {
            match message {
                BusRecv::Event(event) => self.state.apply(event, &mut changes),
                BusRecv::Lagged(skipped) => {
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
                self.pinned.retain(|pinned| *pinned != id);
                if self.selected == Some(id) {
                    self.selected = None;
                    self.view = CenterView::Home;
                }
            }
            cx.emit(*change);
        }
        if !batch.is_empty() {
            cx.notify();
        }
    }

    pub fn show_home(&mut self, cx: &mut Context<Self>) {
        if self.view != CenterView::Home {
            self.view = CenterView::Home;
            cx.notify();
        }
    }

    pub fn open_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if self.state.session(id).is_none() {
            return;
        }
        self.selected = Some(id);
        self.view = CenterView::Session;
        cx.notify();
    }

    pub fn review_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.panel_tab = PanelTab::Changes;
        self.panel_collapsed = false;
        self.open_session(id, cx);
    }

    pub fn toggle_pin(&mut self, id: SessionId, cx: &mut Context<Self>) {
        match self.pinned.iter().position(|pinned| *pinned == id) {
            Some(at) => {
                self.pinned.remove(at);
            }
            None => self.pinned.push(id),
        }
        cx.notify();
    }

    pub fn set_pending_only(&mut self, pending_only: bool, cx: &mut Context<Self>) {
        if self.pending_only != pending_only {
            self.pending_only = pending_only;
            cx.notify();
        }
    }

    pub fn show_panel(&mut self, tab: PanelTab, cx: &mut Context<Self>) {
        self.panel_tab = tab;
        self.panel_collapsed = false;
        cx.notify();
    }

    pub fn toggle_panel(&mut self, cx: &mut Context<Self>) {
        self.panel_collapsed = !self.panel_collapsed;
        cx.notify();
    }

    pub fn show_surface(&mut self, surface: Surface, cx: &mut Context<Self>) {
        if self.surface != Some(surface) {
            self.surface = Some(surface);
            cx.notify();
        }
    }

    pub fn reply(&self, reply: UserReply) -> bool {
        match &self.replies {
            Some(bus) => {
                bus.publish_reply(reply);
                true
            }
            None => false,
        }
    }
}
