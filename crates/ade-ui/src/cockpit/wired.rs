mod iphone;
mod workshop;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use ade_core::{ProjectId, RunsOn, SessionId, Surface};
use ade_devices::phones::{Lookout, Make, Phone, Roll};
use ade_mcp::Listed;
use ade_project as project;
use gpui_kit::{App, AppContext as _, Context, Task, Window};

use self::workshop::Bench;
use super::Cockpit;
use crate::tokens::waits;
use crate::{layout_memory, sight};

const LOOKS_EVERY: Duration = waits::PHONES_ARE_LOOKED_FOR;
const LOOKS_AT_THE_MAC_EVERY: usize = 10;
const ADB: &str = "adb";
const ANDROID: &str = "android";
const IOS: &str = "ios";

#[derive(Default)]
pub(super) struct Wired {
    roll: Roll,
    here: Vec<Listed>,
    adb: Option<String>,
    looking: Option<(Vec<Make>, Task<()>)>,
    comes: Option<(SessionId, String)>,
    refused: HashMap<SessionId, String>,
    unseen: HashMap<SessionId, String>,
    seeks: HashSet<SessionId>,
    bench: Bench,
}

struct Seen {
    roll: Roll,
    adb: Option<String>,
}

fn seen(makes: &[Make]) -> Seen {
    let lookout = Lookout::locate();
    let adb = lookout.sdk().map(|sdk| sdk.adb().path().to_owned());
    Seen {
        roll: lookout.look(makes),
        adb: adb.map(|path| path.to_string_lossy().into_owned()),
    }
}

fn is_of_this_mac(listed: &Listed, roll: &Roll) -> bool {
    listed.ready && listed.id.contains(':') && roll.find(&listed.id).is_none()
}

pub fn runs_as(on: &RunsOn) -> Option<project::RunsOn> {
    match (on.device.split_once(':')?.0, on.is_a_phone) {
        (ANDROID, _) => Some(project::RunsOn::Android),
        (IOS, true) => Some(project::RunsOn::Iphone),
        (IOS, false) => Some(project::RunsOn::Simulator),
        _ => None,
    }
}

pub(crate) fn is_an_iphone(on: &RunsOn) -> bool {
    runs_as(on) == Some(project::RunsOn::Iphone)
}

impl Cockpit {
    fn makes_of(&self, session: SessionId) -> Vec<Make> {
        let session = self.state.session(session);
        let surfaces = session.map(|session| self.surfaces_of(session));
        let surfaces = surfaces.unwrap_or_default().into_iter();
        let makes = surfaces.filter_map(|surface| match surface {
            Surface::Android => Some(Make::Android),
            Surface::IosSim => Some(Make::Iphone),
            Surface::Web | Surface::Runtime => None,
        });
        makes.collect()
    }

    pub fn look_for_phones(&mut self, is_shown: bool, cx: &mut Context<Self>) {
        let session = self
            .panel_session()
            .filter(|_| is_shown && self.lacks.may_look());
        let wanted = session.map(|session| self.makes_of(session));
        let wanted = wanted.unwrap_or_default();
        let known = self.wired.looking.as_ref().map(|(makes, _)| makes);
        if known.map_or(wanted.is_empty(), |known| *known == wanted) {
            return;
        }
        if wanted.is_empty() {
            self.wired.looking = None;
            return;
        }
        let makes = wanted.clone();
        let looking = cx.spawn(async move |this, cx| {
            let mut looks = 0;
            loop {
                if looks % LOOKS_AT_THE_MAC_EVERY == 0 {
                    let toolbox = this.update(cx, |this, _| this.devices.toolbox.clone());
                    let Ok(toolbox) = toolbox else { return };
                    if let Some(toolbox) = toolbox {
                        let listing = async move { toolbox.board().devices() };
                        let here = cx.background_spawn(listing).await;
                        let _ = this.update(cx, |this, cx| this.use_devices_here(here, cx));
                    }
                }
                looks += 1;
                let of = makes.clone();
                let seen = cx.background_spawn(async move { seen(&of) }).await;
                let told = this.update(cx, |this, cx| {
                    this.wired.adb = seen.adb;
                    this.use_phones(seen.roll, cx);
                });
                if told.is_err() {
                    return;
                }
                cx.background_executor().timer(LOOKS_EVERY).await;
                cx.update(sight::returns).await;
            }
        });
        self.wired.looking = Some((wanted, looking));
    }

    pub fn use_phones(&mut self, roll: Roll, cx: &mut Context<Self>) {
        if self.wired.roll != roll {
            let before = std::mem::replace(&mut self.wired.roll, roll);
            self.looks_again_for_iphones(&before, cx);
            cx.notify();
        }
    }

    pub fn use_devices_here(&mut self, listed: Vec<Listed>, cx: &mut Context<Self>) {
        if self.wired.here != listed {
            self.wired.here = listed;
            cx.notify();
        }
    }

    pub fn phones(&self) -> &Roll {
        &self.wired.roll
    }

    pub fn devices_here(&self, session: SessionId) -> Vec<&Listed> {
        let makes = self.makes_of(session);
        let is_fit = |listed: &&Listed| {
            let family = listed.id.split(':').next().unwrap_or_default();
            makes.iter().any(|make| make.family() == family)
        };
        let here = self.wired.here.iter();
        here.filter(|listed| is_of_this_mac(listed, &self.wired.roll))
            .filter(is_fit)
            .collect()
    }

    pub fn has_devices_to_choose(&self, session: SessionId, cx: &App) -> bool {
        let roll = &self.wired.roll;
        let has_makes = !self.makes_of(session).is_empty();
        let has_any = !roll.phones.is_empty()
            || !roll.lacks.is_empty()
            || !self.devices_here(session).is_empty()
            || self.chosen_device(session, cx).is_some();
        has_makes && has_any
    }

    pub fn chosen_device<'a>(&self, session: SessionId, cx: &'a App) -> Option<&'a RunsOn> {
        let project = self.state.session(session)?.project_id?;
        let kept = layout_memory::read(cx)?;
        kept.runs_on.iter().find(|on| on.project == project)
    }

    pub fn chosen_phone(&self, session: SessionId, cx: &App) -> Option<&Phone> {
        self.wired
            .roll
            .find(&self.chosen_device(session, cx)?.device)
    }

    pub fn choose_device(
        &mut self,
        session: SessionId,
        device: Option<(String, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let project = self
            .state
            .session(session)
            .and_then(|known| known.project_id);
        let Some(project) = project else {
            return;
        };
        let wanted = device.map(|(device, name)| RunsOn {
            project,
            is_a_phone: self.wired.roll.find(&device).is_some(),
            device,
            name,
        });
        let before = self.chosen_device(session, cx).cloned();
        let chosen = wanted.clone();
        layout_memory::change(cx, |kept| {
            kept.runs_on.retain(|on| on.project != project);
            kept.runs_on.extend(chosen);
        });
        self.wired.refused.remove(&session);
        self.wired.unseen.remove(&session);
        let after = wanted.as_ref().map(|on| on.device.as_str());
        if let Some(before) = before.filter(|on| on.is_a_phone && Some(on.device.as_str()) != after)
        {
            self.gives_back(project, &before.device, cx);
        }
        if let Some(on) = wanted {
            self.brings(session, &on, window, cx, |_, _, _| {});
        }
        cx.notify();
    }

    fn gives_back(&self, project: ProjectId, phone: &str, cx: &Context<Self>) {
        let Some(toolbox) = self.devices.toolbox.clone() else {
            return;
        };
        let sessions = self.state.sessions().iter();
        let sessions = sessions.filter(|session| session.project_id == Some(project));
        let sessions: Vec<SessionId> = sessions.map(|session| session.id).collect();
        let phone = phone.to_owned();
        cx.background_spawn(async move { toolbox.take_the_phone_back(&sessions, &phone) })
            .detach();
    }

    fn stands_on_screen(&self, session: SessionId, device: &str) -> Option<String> {
        let screens = self.viewport(session)?.screens();
        let screen = screens.iter().find(|screen| screen.id() == device)?;
        Some(screen.label().to_owned())
    }

    fn brings(
        &mut self,
        session: SessionId,
        on: &RunsOn,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(toolbox) = self.devices.toolbox.clone() else {
            return then(self, window, cx);
        };
        if is_an_iphone(on) {
            self.shows_an_iphone(session, &on.device, cx);
            return then(self, window, cx);
        }
        self.wired.comes = Some((session, on.name.clone()));
        self.wired.refused.remove(&session);
        let (device, is_a_phone) = (on.device.clone(), on.is_a_phone);
        let coming = cx.background_spawn(async move {
            match is_a_phone {
                true => toolbox.lend_a_phone(session, &device),
                false => toolbox.hand_over(session, &device),
            }
        });
        cx.spawn_in(window, async move |this, cx| {
            let come = coming.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.wired.comes = None;
                match come {
                    Ok(()) => {
                        this.watch_devices(session, cx);
                        then(this, window, cx);
                    }
                    Err(why) => {
                        tracing::warn!(why, "a chosen device did not come");
                        this.wired.refused.insert(session, why);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn brings_it_before_the_run(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(on) = self.chosen_device(session, cx).cloned() else {
            return false;
        };
        let snag = self.wired.roll.find(&on.device).and_then(Phone::stopped_by);
        if let Some(snag) = snag {
            self.wired.refused.insert(session, snag.told().to_owned());
            cx.notify();
            return true;
        }
        if is_an_iphone(&on) {
            self.wired.refused.remove(&session);
            self.shows_an_iphone(session, &on.device, cx);
            return false;
        }
        if self.stands_on_screen(session, &on.device).is_some() {
            self.wired.refused.remove(&session);
            return false;
        }
        if !self.is_connecting(session) {
            self.brings(session, &on, window, cx, move |this, window, cx| {
                this.runs_now(session, window, cx);
            });
        }
        true
    }

    fn is_connecting(&self, session: SessionId) -> bool {
        let comes = self.wired.comes.as_ref();
        comes.is_some_and(|(whose, _)| *whose == session)
    }

    pub fn connects_to(&self, session: SessionId) -> Option<&str> {
        let (whose, name) = self.wired.comes.as_ref()?;
        (*whose == session).then_some(name.as_str())
    }

    pub fn why_no_device(&self, session: SessionId) -> Option<&str> {
        self.wired.refused.get(&session).map(String::as_str)
    }

    pub(super) fn aimed_run(&self, session: SessionId, cx: &App) -> Option<String> {
        let on = self.chosen_device(session, cx)?;
        let setup = self.setup_of(session)?;
        let dev = self
            .reviewed_run(session)
            .and_then(|run| run.dev.as_deref());
        if setup.config.run.dev.is_some() != dev.is_some() {
            return None;
        }
        let on_screen = self.stands_on_screen(session, &on.device);
        let written = on.device.split_once(':').map(|(_, serial)| serial);
        let serial = on_screen.as_deref().or(written)?;
        let aim = project::Aim {
            on: runs_as(on)?,
            serial,
            adb: self.wired.adb.as_deref().unwrap_or(ADB),
        };
        setup.suggestion.apps.line(dev, aim)
    }
}
