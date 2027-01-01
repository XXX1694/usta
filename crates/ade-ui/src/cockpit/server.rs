use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use ade_core::{SessionId, Surface};
use ade_project::{Ended, ProjectError, Run, where_it_stands, why_it_ended};
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Task, Window};

use super::door::{answers, door_of, is_here};
use super::{Cockpit, PanelTab, RunState, Saved};
use crate::fault::{
    Fault, about_a_copy_at_rest, about_an_app_at_rest, about_an_app_that_never_ran,
    about_an_ended_app,
};
use crate::sight;
use crate::terminals::RUN_TAB;

const KNOCKS_EVERY: Duration = Duration::from_secs(2);
const KNOCKS_AT_REST: Duration = Duration::from_secs(10);
const EVERY_SECOND: Duration = Duration::from_secs(1);
const SOON: Duration = Duration::from_millis(500);
const LOOKS_SOON: usize = 20;
const LAST_LINES: usize = 40;
const NO_COMMANDS: [Option<&str>; 2] = [None, None];
const STARTS_WITHIN: Duration = Duration::from_secs(60);
pub(crate) const TAKES_LONG: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(super) struct Servers {
    answers: HashMap<SessionId, bool>,
    freed: HashSet<SessionId>,
    said: HashMap<SessionId, String>,
    began: HashMap<SessionId, Instant>,
    knocking: Option<(SessionId, Task<()>)>,
}

impl Servers {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.answers.remove(&id);
        self.freed.remove(&id);
        self.said.remove(&id);
        self.began.remove(&id);
    }

    pub(super) fn stands_at(&self, id: SessionId) -> Option<&str> {
        self.said.get(&id).map(String::as_str)
    }

    fn hears(&mut self, id: SessionId, heard: Option<bool>, is_running: bool) -> bool {
        if heard == Some(false) && !is_running {
            self.freed.insert(id);
        }
        let known = match heard {
            Some(heard) => self.answers.insert(id, heard),
            None => self.answers.remove(&id),
        };
        known != heard
    }
}

impl Cockpit {
    pub fn suggested_run(&self, session: SessionId) -> Option<&Run> {
        let project = self.state.session(session)?.project_id?;
        let setup = self.setup(project)?;
        let brings_its_own = setup.config.run.commands() != NO_COMMANDS;
        let run = &setup.suggestion.run;
        (!brings_its_own && run.dev.is_some()).then_some(run)
    }

    fn way_to_install(&self, session: SessionId) -> Option<String> {
        if let Some(approved) = self.setup_command(session) {
            return Some(approved.to_owned());
        }
        let project = self.state.session(session)?.project_id?;
        let setup = self.setup(project)?;
        let is_free = setup.config.run.setup.is_none() && setup.run_reviewed();
        setup.suggestion.run.setup.clone().filter(|_| is_free)
    }

    fn shows_the_page_of(&self, id: SessionId) -> bool {
        let shown = self.panel_tab() == PanelTab::Preview && self.panel_shown();
        shown && self.panel_session() == Some(id) && self.active_surface() == Some(Surface::Web)
    }

    pub fn knock_while_shown(&mut self, shown: Option<SessionId>, cx: &mut Context<Self>) {
        let wanted = shown.filter(|id| {
            let is_running = matches!(self.run_state(*id, cx), RunState::Running(_));
            is_running || self.preview_address(*id).is_some()
        });
        if self.servers.knocking.as_ref().map(|(id, _)| *id) == wanted {
            return;
        }
        self.servers.knocking = wanted.map(|id| {
            let knocking = cx.spawn(async move |this, cx| {
                let mut looks = 0;
                loop {
                    cx.update(sight::returns).await;
                    let address = this.update(cx, |this, cx| {
                        if !this.shows_the_page_of(id) {
                            this.servers.knocking = None;
                            return Err(());
                        }
                        this.read_where_it_stands(id, cx);
                        Ok(this.preview_address(id))
                    });
                    let Ok(Ok(address)) = address else {
                        return;
                    };
                    let mut pause = KNOCKS_EVERY;
                    if let Some(address) = address {
                        let heard = cx.background_spawn(async move { answers(&address) }).await;
                        let told = this.update(cx, |this, cx| this.hear_the_door(id, heard, cx));
                        if told.is_err() {
                            return;
                        }
                        if heard == Some(true) {
                            pause = KNOCKS_AT_REST;
                        }
                    }
                    let is_silent = this.update(cx, |this, cx| this.has_not_said_where(id, cx));
                    looks = if is_silent.unwrap_or(false) {
                        looks + 1
                    } else {
                        0
                    };
                    if (1..=LOOKS_SOON).contains(&looks) {
                        pause = SOON;
                    }
                    let starts = this.update(cx, |this, cx| {
                        let starts = this.starts_for(id, cx).is_some();
                        if starts {
                            cx.notify();
                        }
                        starts
                    });
                    if starts.unwrap_or(false) {
                        pause = pause.min(EVERY_SECOND);
                    }
                    cx.background_executor().timer(pause).await;
                }
            });
            (id, knocking)
        });
    }

    fn has_not_said_where(&self, id: SessionId, cx: &App) -> bool {
        let is_running = matches!(self.run_state(id, cx), RunState::Running(_));
        is_running && !self.is_where_it_belongs(id)
    }

    fn is_where_it_belongs(&self, id: SessionId) -> bool {
        let planned = self.planned_address(id);
        let said = self.servers.stands_at(id);
        said.is_some_and(|said| planned.is_none_or(|planned| planned == said))
    }

    fn read_where_it_stands(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.forgets_what_ended(id, cx);
        if self.is_asking_for_its_port(id) || !self.has_not_said_where(id, cx) {
            return;
        }
        let tab = self.terminals.read(cx).named(id, RUN_TAB);
        let printed = tab.and_then(|tab| tab.view.read(cx).whole_text());
        let planned = self.planned_address(id);
        let Some(address) =
            printed.and_then(|printed| where_it_stands(planned.as_deref(), &printed))
        else {
            return;
        };
        let comes_back = planned.as_ref() == Some(&address);
        if comes_back || self.servers.stands_at(id).is_none() {
            self.servers.said.insert(id, address);
            cx.notify();
        }
    }

    fn forgets_what_ended(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let is_over = !matches!(self.run_state(id, cx), RunState::Running(_));
        if is_over && self.copy_of(id).is_some() && self.servers.said.remove(&id).is_some() {
            self.servers.answers.remove(&id);
            cx.notify();
        }
    }

    pub fn door_answers(&self, id: SessionId) -> Option<bool> {
        self.servers.answers.get(&id).copied()
    }

    pub fn hear_the_door(&mut self, id: SessionId, heard: Option<bool>, cx: &mut Context<Self>) {
        let is_running = matches!(self.run_state(id, cx), RunState::Running(_));
        if self.servers.hears(id, heard, is_running) {
            cx.notify();
        }
    }

    pub fn fault_of_the_app_in(&self, id: SessionId, cx: &App) -> Option<Fault> {
        let heard = self.door_answers(id);
        let command = match self.run_state(id, cx) {
            RunState::Unreviewed | RunState::Running(_) => return None,
            RunState::NoCommand if heard == Some(true) => return None,
            RunState::NoCommand => {
                let command = self.suggested_run(id)?.dev.as_deref()?;
                return Some(about_an_app_that_never_ran(id, command));
            }
            RunState::Idle(command) => command,
        };
        let tab = self.terminals.read(cx).named(id, RUN_TAB);
        let printed = tab.and_then(|tab| {
            let view = tab.view.read(cx);
            view.exit()?;
            Some(view.last_lines(LAST_LINES).unwrap_or_default())
        });
        let lost_its_port = printed
            .as_deref()
            .is_some_and(|said| self.lost_its_port(id, said));
        let is_a_stranger = lost_its_port && !self.servers.freed.contains(&id);
        let is_a_copy = self.copy_of(id).is_some();
        let at_rest = || match self.port_of(id) {
            Some(lent) => about_a_copy_at_rest(id, &command, lent.first),
            None => about_an_app_at_rest(id, &command),
        };
        match (printed, heard) {
            (_, Some(true)) if !is_a_stranger => None,
            (Some(_), Some(false)) if lost_its_port => Some(at_rest()),
            (Some(printed), _) => Some(about_an_ended_app(id, &printed, self.way_to_install(id))),
            (None, Some(false)) => Some(at_rest()),
            (None, _) => is_a_copy.then(at_rest),
        }
    }

    fn lost_its_port(&self, id: SessionId, printed: &str) -> bool {
        let Ended::PortTaken(taken) = why_it_ended(printed) else {
            return false;
        };
        let door = self.preview_address(id).as_deref().and_then(door_of);
        taken.is_none() || taken == door.map(|(_, port)| port)
    }

    pub(super) fn starts_anew(&mut self, id: SessionId) {
        self.servers.forget(id);
        self.servers.began.insert(id, Instant::now());
    }

    pub(crate) fn starts_for(&self, id: SessionId, cx: &App) -> Option<Duration> {
        let is_running = matches!(self.run_state(id, cx), RunState::Running(_));
        let is_silent = self.door_answers(id) != Some(true);
        let address = self.preview_address(id);
        let is_ours = address.is_none_or(|address| is_here(&address));
        let since = self.servers.began.get(&id)?.elapsed();
        (is_running && is_silent && is_ours && since < STARTS_WITHIN).then_some(since)
    }

    pub fn offer_run(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let is_web = self
            .state
            .session(session)
            .is_some_and(|known| self.surfaces_of(known).contains(&Surface::Web));
        if self.suggested_run(session).is_some() {
            if is_web {
                self.show_surface(Surface::Web, cx);
            }
            self.show_panel_of(session, PanelTab::Preview, cx);
        } else {
            self.open_session_project(session, cx);
        }
    }

    pub fn keep_and_run(
        &mut self,
        session: SessionId,
        seen: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(preview) = self
            .suggested_run(session)
            .filter(|run| run.dev.as_ref() == Some(&seen))
            .map(|run| run.preview.clone())
        else {
            return;
        };
        let keeps = move |run: &mut Run| {
            if run.commands() != NO_COMMANDS {
                return false;
            }
            run.dev = Some(seen);
            run.preview = run.preview.take().or(preview);
            true
        };
        let kept = self.keep_what_was_seen(session, keeps, cx);
        self.after(kept, window, cx, move |this, window, cx| {
            this.run_dev(session, window, cx);
        });
    }

    pub fn install_packages(
        &mut self,
        session: SessionId,
        seen: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.setup_command(session) == Some(seen.as_str()) {
            self.run_setup(session, window, cx);
            return;
        }
        let approved = self.run_state(session, cx).command().map(str::to_owned);
        let keeps = move |run: &mut Run| {
            if run.commands() != [None, approved.as_deref()] {
                return false;
            }
            run.setup = Some(seen);
            true
        };
        let kept = self.keep_what_was_seen(session, keeps, cx);
        self.after(kept, window, cx, move |this, window, cx| {
            this.run_setup(session, window, cx);
        });
    }

    fn keep_what_was_seen(
        &mut self,
        session: SessionId,
        keeps: impl FnOnce(&mut Run) -> bool + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Option<Saved> {
        let project = self.state.session(session)?.project_id?;
        let saved = self.change_setup(
            project,
            move |place| {
                let mut config = place.config()?;
                if !keeps(&mut config.run) {
                    return Err(ProjectError::Invalid(
                        say::cockpit::run_commands_of_this().to_owned(),
                    ));
                }
                place.saves(&config)?;
                place.approvals()?.approve_run(place.project, &config.run)
            },
            cx,
        );
        Some(saved)
    }

    fn after(
        &self,
        saved: Option<Saved>,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(saved) = saved else {
            return;
        };
        cx.spawn_in(window, async move |this, cx| {
            if saved.await == Ok(true) {
                this.update_in(cx, then).ok();
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use std::net::{TcpListener, TcpStream};

    use super::*;

    #[test]
    fn an_address_leads_to_its_door() {
        for (address, door) in [
            ("http://localhost:5173", Some(("localhost", 5173))),
            ("http://localhost:5173/shop?a=1", Some(("localhost", 5173))),
            ("https://dev.localhost/", Some(("dev.localhost", 443))),
            ("http://[::1]:3000", Some(("::1", 3000))),
            ("http://localhost:port", None),
            ("localhost:3000", None),
        ] {
            let found = door_of(address);
            let found = found.as_ref().map(|(host, port)| (host.as_str(), *port));
            assert_eq!(found, door, "{address}");
        }
    }

    #[test]
    fn only_a_server_on_this_mac_is_knocked_at() {
        let door_at = |port: u16| format!("http://127.0.0.1:{port}");
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let listens = server.local_addr().unwrap();
        assert_eq!(answers(&door_at(listens.port())), Some(true));
        let guest = TcpStream::connect(listens).unwrap();
        let taken_where_nobody_listens = guest.local_addr().unwrap().port();
        assert_eq!(answers(&door_at(taken_where_nobody_listens)), Some(false));
        assert_eq!(answers("https://example.com"), None);
    }
}
