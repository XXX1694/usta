use std::collections::HashMap;

use ade_core::{BusEvent, BusRecv, SessionId, Surface, TaskSession, TracePayload};
use ade_mcp::{Listed, ThisMac, Toolbox, Viewport};
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;
use crate::terminals::ToolServer;

#[derive(Default)]
pub(super) struct Devices {
    toolbox: Option<Toolbox>,
    surfaces: HashMap<SessionId, Vec<Surface>>,
    listed: Vec<Listed>,
    _listing: Option<Task<()>>,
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
        self.desk
            .update(cx, |desk, cx| desk.attach(move || lent.board(), cx));
        self.devices.toolbox = Some(toolbox);
        cx.notify();
        if let Some(server) = server {
            self.terminals
                .update(cx, |terminals, _| terminals.offer_tools(server));
        }
    }

    pub fn probe_devices(&mut self, cx: &mut Context<Self>) {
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

    pub(super) fn follow_devices(&mut self, batch: &[BusRecv]) {
        let mut moved: Vec<SessionId> = Vec::new();
        for message in batch {
            if let BusRecv::Event(BusEvent::Session(session)) = message
                && let Some(toolbox) = &self.devices.toolbox
            {
                toolbox.works_in(session.id, &session.project_root);
            }
            let BusRecv::Event(BusEvent::Trace(event)) = message else {
                continue;
            };
            let TracePayload::Device { platform, .. } = &event.payload else {
                continue;
            };
            if surface_of(platform).is_some() && !moved.contains(&event.session_id) {
                moved.push(event.session_id);
            }
        }
        for session in moved {
            let started = self.started_surfaces(session);
            if started.is_empty() {
                self.devices.surfaces.remove(&session);
            } else {
                self.devices.surfaces.insert(session, started);
            }
        }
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

    pub(super) fn release_device(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.devices.surfaces.remove(&session);
        if let Some(toolbox) = self.devices.toolbox.clone() {
            cx.background_spawn(async move { toolbox.close(session) })
                .detach();
        }
    }
}
