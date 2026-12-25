use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{EventBus, SessionId, TerminalId, WindowId, journal};
use ade_host::wire::Seen;
use ade_host::{Link, Place};
use ade_terminal::{SpawnOptions, Terminal, TerminalEvent};
use gpui_kit::{Context, Focusable as _, Window};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedReceiver;

use super::{Launch, TabId, Terminals, about};
use crate::closed;

const PROGRAM: &str = "usta-host";

#[derive(Clone, Default)]
pub enum Seat {
    #[default]
    Here,
    AtTheHost(Arc<Link>, SessionId, Value),
    FoundThere(Arc<Link>, TerminalId),
}

impl Seat {
    pub(crate) fn was_found(&self) -> bool {
        matches!(self, Seat::FoundThere(..))
    }

    pub(crate) fn host(&self) -> Option<Arc<Link>> {
        match self {
            Seat::Here => None,
            Seat::AtTheHost(link, ..) | Seat::FoundThere(link, _) => Some(Arc::clone(link)),
        }
    }

    pub(crate) fn ends(&self) {
        if let Seat::FoundThere(link, terminal) = self {
            link.ends(*terminal);
        }
    }

    pub async fn opens(
        self,
        options: SpawnOptions,
    ) -> Result<(Terminal, UnboundedReceiver<TerminalEvent>), String> {
        match self {
            Seat::Here => Terminal::spawn(options).map_err(|error| error.to_string()),
            Seat::AtTheHost(link, session, about) => {
                link.opens(Some(session), options, about).await
            }
            Seat::FoundThere(link, terminal) => link.shows(terminal, options).await,
        }
    }
}

fn program() -> Option<PathBuf> {
    let own = std::env::current_exe().ok()?;
    Some(own.with_file_name(PROGRAM)).filter(|program| program.is_file())
}

fn its_program(place: &Place) -> PathBuf {
    let host = ade_host::holder(place).ok().flatten();
    let program = host.and_then(ade_host::program_of_the_host);
    program.unwrap_or_else(|| PathBuf::from(PROGRAM))
}

pub fn link_to_the_host(
    runtime: &Handle,
    data: &Path,
    store: &Path,
    bus: &EventBus,
) -> Option<Arc<Link>> {
    let place = Place::of(data).keeping(store);
    let holds_the_store = ade_host::is_held(&place).unwrap_or(false);
    if !closed::agents_outlive_the_window() && !holds_the_store {
        return None;
    }
    let program = match program() {
        Some(program) => program,
        None if holds_the_store => its_program(&place),
        None => {
            tracing::error!("the host does not lie beside Usta, terminals open here");
            return None;
        }
    };
    let place = match journal::folder() {
        Some(folder) => place.noting_in(folder),
        None => place,
    };
    let link = Link::begins(runtime, place, program, WindowId::new(), Some(bus));
    Some(Arc::new(link))
}

impl Terminals {
    pub fn live_at(&mut self, host: Arc<Link>) {
        self.host = Some(host);
    }

    pub fn finds(
        &mut self,
        host: &Arc<Link>,
        seen: Seen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SessionId> {
        let (session, launch) = (seen.session?, about::read(seen.about)?);
        let seat = Seat::FoundThere(Arc::clone(host), seen.terminal);
        self.open_at(seat, session, launch, false, window, cx);
        Some(session)
    }

    pub(super) fn seat(&self, session: SessionId, launch: &Launch) -> Seat {
        match &self.host {
            Some(host) => Seat::AtTheHost(Arc::clone(host), session, about::told(launch)),
            None => Seat::Here,
        }
    }

    pub fn focus_active(&self, session: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.active(session) {
            tab.view.focus_handle(cx).focus(window, cx);
        }
    }

    pub(super) fn ends_all(&self, session: SessionId, cx: &mut Context<Self>) {
        for tab in self.tabs(session) {
            tab.view.clone().update(cx, |view, _| view.ends());
        }
    }

    pub(super) fn ends(&self, session: SessionId, tab: TabId, cx: &mut Context<Self>) {
        if let Some(tab) = self.tab(session, tab) {
            tab.view.clone().update(cx, |view, _| view.ends());
        }
    }
}
