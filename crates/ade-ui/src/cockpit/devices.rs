use std::collections::HashMap;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, SessionId, Surface, TaskSession, TraceKind, TracePayload,
};
use ade_mcp::{Listed, News, ThisMac, Toolbox, Viewport};
use gpui_kit::{AppContext as _, Context, Task};
use tokio::sync::broadcast::error::RecvError;

use super::Cockpit;
use super::whereabouts::Whereabouts;
use crate::closed::Part;
use crate::motion;
use crate::terminals::ToolServer;

const SOONEST: Duration = Duration::from_millis(1);

#[derive(Default)]
pub(super) struct Devices {
    pub(super) toolbox: Option<Toolbox>,
    surfaces: HashMap<SessionId, Vec<Surface>>,
    listed: Vec<Listed>,
    places: HashMap<SessionId, Place>,
    _listing: Option<Task<()>>,
}

#[derive(Default)]
struct Place {
    agents: Whereabouts,
    _news: Option<Task<()>>,
    _wake: Option<Task<()>>,
}

pub fn surface_of(platform: &str) -> Option<Surface> {
    match platform {
        "web" => Some(Surface::Web),
        "android" => Some(Surface::Android),
        "ios" => Some(Surface::IosSim),
        _ => None,
    }
}

fn family(surface: Surface) -> &'static str {
    match surface {
        Surface::Web => "web",
        Surface::Android => "android",
        Surface::IosSim => "ios",
        Surface::Runtime => "",
    }
}

impl Cockpit {
    pub fn use_tools(
        &mut self,
        toolbox: Toolbox,
        server: Option<ToolServer>,
        cx: &mut Context<Self>,
    ) {
        for session in self.state.sessions() {
            toolbox.works_in(session.id, &session.project_root);
        }
        let lent = toolbox.clone();
        let board = move || {
            let board = lent.board();
            board.keep_looks(Part::Before.is_open());
            board
        };
        self.desk.update(cx, |desk, cx| desk.attach(board, cx));
        self.devices.toolbox = Some(toolbox);
        self.lends_the_rulebook();
        self.opens_the_workshop(cx);
        cx.notify();
        if let Some(server) = server {
            self.terminals
                .update(cx, |terminals, _| terminals.offer_tools(server));
            self.gives_the_outfit(cx);
        }
    }

    pub fn probe_devices(&mut self, cx: &mut Context<Self>) {
        self.may_look_for_devices();
        let listing = cx.background_spawn(async { ThisMac::lacking() });
        self.devices._listing = Some(cx.spawn(async move |this, cx| {
            let listed = listing.await;
            let _ = this.update(cx, |this, cx| this.use_devices(listed, cx));
        }));
    }

    pub fn use_devices(&mut self, listed: Vec<Listed>, cx: &mut Context<Self>) {
        self.devices.listed = listed;
        cx.notify();
    }

    pub fn viewport(&self, session: SessionId) -> Option<Viewport> {
        let toolbox = self.devices.toolbox.as_ref()?;
        Some(toolbox.viewport(session))
    }

    pub fn device_surface(&self, session: SessionId) -> Option<Surface> {
        self.device_surfaces(session).first().copied()
    }

    pub fn device_surfaces(&self, session: SessionId) -> &[Surface] {
        self.devices
            .surfaces
            .get(&session)
            .map_or(&[], Vec::as_slice)
    }

    pub fn surfaces_of(&self, session: &TaskSession) -> Vec<Surface> {
        let mut surfaces = self
            .state
            .project_of(session)
            .map(|project| project.surfaces.clone())
            .unwrap_or_default();
        for extra in self.device_surfaces(session.id) {
            if !surfaces.contains(extra) {
                surfaces.push(*extra);
            }
        }
        surfaces
    }

    pub fn missing_device(&self, surface: Surface) -> Option<&str> {
        let family = family(surface);
        let of_family = |listed: &&Listed| {
            listed.id == family
                || listed
                    .id
                    .split_once(':')
                    .is_some_and(|(kind, _)| kind == family)
        };
        let mut known = self.devices.listed.iter().filter(of_family).peekable();
        known.peek()?;
        let mut missing = None;
        for listed in known {
            if listed.ready {
                return None;
            }
            missing = missing.or(Some(listed.about.as_str()));
        }
        missing
    }

    pub(super) fn follow_devices(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        let mut moved: Vec<(SessionId, Surface)> = Vec::new();
        for message in batch {
            if let BusRecv::Event(BusEvent::Session(session)) = message
                && let Some(toolbox) = &self.devices.toolbox
            {
                toolbox.works_in(session.id, &session.project_root);
            }
            let BusRecv::Event(BusEvent::Trace(event)) = message else {
                continue;
            };
            if event.kind == TraceKind::Prompt {
                if self.selected == Some(event.session_id) {
                    self.services.a_message_went();
                }
                if let Some(place) = self.devices.places.get_mut(&event.session_id) {
                    place.agents.a_turn_begins();
                }
            }
            let TracePayload::Device { platform, .. } = &event.payload else {
                continue;
            };
            let Some(surface) = surface_of(platform) else {
                continue;
            };
            if !moved.contains(&(event.session_id, surface)) {
                moved.push((event.session_id, surface));
            }
        }
        for (session, surface) in moved {
            let started = self.started_surfaces(session);
            if started.is_empty() {
                self.devices.surfaces.remove(&session);
                continue;
            }
            let is_new = !self.device_surfaces(session).contains(&surface);
            let is_started = started.contains(&surface);
            self.devices.surfaces.insert(session, started);
            self.hear_the_acts(session, cx);
            if is_new && is_started {
                let now = motion::now(cx);
                let place = self.devices.places.entry(session).or_default();
                place.agents.opens(surface, now);
            }
        }
    }

    pub fn watch_devices(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let started = self.started_surfaces(session);
        if !started.is_empty() {
            self.devices.surfaces.insert(session, started);
            self.hear_the_acts(session, cx);
        }
    }

    fn hear_the_acts(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let is_heard = |place: &Place| place._news.is_some();
        if self.devices.places.get(&session).is_some_and(is_heard) {
            return;
        }
        let Some(mut news) = self.viewport(session).map(|viewport| viewport.news()) else {
            return;
        };
        let told = cx.spawn(async move |this, cx| {
            loop {
                let heard = match news.recv().await {
                    Ok(news) => this.update(cx, |this, cx| this.hear_an_act(session, news, cx)),
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return,
                };
                if heard.is_err() {
                    return;
                }
            }
        });
        self.devices.places.entry(session).or_default()._news = Some(told);
    }

    fn hear_an_act(&mut self, session: SessionId, news: News, cx: &mut Context<Self>) {
        match news {
            News::Began(act) => {
                let platform = act.screen.split(':').next().unwrap_or_default();
                if let Some(surface) = surface_of(platform) {
                    let agent = act.by.agent.clone();
                    self.agent_acts(session, agent, surface, Some(act.id), cx);
                }
            }
            News::By { act, by } => {
                if let Some(place) = self.devices.places.get_mut(&session) {
                    place.agents.belongs_to(act, by.agent);
                    self.look_where_they_are(session, cx);
                }
            }
            _ => {}
        }
    }

    fn agent_acts(
        &mut self,
        session: SessionId,
        agent: Option<String>,
        surface: Surface,
        act: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        let now = motion::now(cx);
        let place = self.devices.places.entry(session).or_default();
        place.agents.acts(agent, surface, act, now);
        if self.selected == Some(session) {
            self.services.the_agent_acts();
        }
        self.look_where_they_are(session, cx);
    }

    fn look_where_they_are(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let now = motion::now(cx);
        let Some(place) = self.devices.places.get_mut(&session) else {
            return;
        };
        place.agents.look(now);
        place._wake = place.agents.next_change().map(|at| {
            let wait = at.saturating_duration_since(now).max(SOONEST);
            let timer = cx.background_executor().timer(wait);
            cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |this, cx| this.look_where_they_are(session, cx));
            })
        });
        if self.selected == Some(session) {
            cx.notify();
        }
    }

    pub(super) fn surface_of_the_agent(&self) -> Option<Surface> {
        let place = self.devices.places.get(&self.panel_session()?)?;
        place.agents.surface()
    }

    pub(super) fn stay_on(&mut self, surface: Surface) {
        if let Some(session) = self.panel_session() {
            let place = self.devices.places.entry(session).or_default();
            place.agents.choose(surface);
        }
    }

    pub fn agents_on(&self, session: &TaskSession, surface: Surface) -> Vec<Option<String>> {
        let place = self.devices.places.get(&session.id);
        let is_at_work = session.agent_status == AgentStatus::Working;
        place
            .filter(|_| is_at_work)
            .map(|place| place.agents.agents_on(surface))
            .unwrap_or_default()
    }

    fn started_surfaces(&self, session: SessionId) -> Vec<Surface> {
        let Some(toolbox) = self.devices.toolbox.as_ref() else {
            return Vec::new();
        };
        let mut surfaces = Vec::new();
        for screen in toolbox.viewport(session).screens() {
            if let Some(surface) = surface_of(screen.platform())
                && !surfaces.contains(&surface)
            {
                surfaces.push(surface);
            }
        }
        surfaces
    }

    pub(super) fn holds_a_device(&self, session: SessionId) -> bool {
        let devices = &self.devices;
        devices.surfaces.contains_key(&session) || devices.places.contains_key(&session)
    }

    pub(super) fn release_device(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.devices.surfaces.remove(&session);
        self.devices.places.remove(&session);
        if let Some(toolbox) = self.devices.toolbox.clone() {
            cx.background_spawn(async move { toolbox.close(session) })
                .detach();
        }
    }
}
