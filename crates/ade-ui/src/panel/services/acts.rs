use std::path::PathBuf;

use ade_core::{Lack, SessionId};
use ade_project::ApprovedServices;
use ade_services::{Act, Blueprint, Holder, Ready, Service, Taken};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Task, Window};

use super::allow::Asks;
use super::{Key, ServicesView, Turned};
use crate::dialogs::{self, Question, Weight};
use crate::terminals::SERVICES_TAB;

const LAST_LINES: usize = 40;

pub(super) struct Doing {
    pub(super) act: Act,
    session: SessionId,
    is_agreed: bool,
    is_in_the_terminal: bool,
    _prepares: Option<Task<()>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Why {
    PortIsTaken(u16, Option<Holder>),
    NameIsTaken(String, Option<PathBuf>),
    Said(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Trouble {
    pub(super) of: Option<String>,
    pub(super) why: Why,
}

type Prepared = Result<(Ready, Option<ApprovedServices>), Lack>;

fn whose(act: &Act) -> Option<String> {
    match act {
        Act::Start(name) => Some(name.clone()),
        Act::Stop(service) | Act::Restart(service) | Act::Shell(service) => {
            Some(service.name.clone())
        }
        Act::StartAll | Act::StopAll => None,
    }
}

impl ServicesView {
    pub fn asks_or_acts(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shared.first() else {
            return self.act(act, window, cx);
        };
        let (title, answer) = match &act {
            Act::Stop(service) => (
                say::services::ask_to_stop(&service.name, session),
                say::services::stop(),
            ),
            Act::Restart(service) => (
                say::services::ask_to_restart(&service.name, session),
                say::services::restart(),
            ),
            Act::StopAll => (
                say::services::ask_to_stop_all(session),
                say::services::stop_all(),
            ),
            Act::Start(_) | Act::StartAll | Act::Shell(_) => return self.act(act, window, cx),
        };
        let question = Question {
            title: title.into(),
            note: say::services::the_data_stays().into(),
            answer,
            weight: Weight::Usual,
        };
        let view = cx.weak_entity();
        dialogs::ask(question, window, cx, move |window, cx| {
            let act = act.clone();
            let _ = view.update(cx, |view, cx| view.act(act, window, cx));
        });
    }

    pub fn act(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        self.begins(act, false, window, cx);
    }

    fn begins(&mut self, act: Act, is_agreed: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.doing.is_some() || self.is_acting_elsewhere(cx) {
            return;
        }
        let cockpit = self.cockpit.read(cx);
        let place = self
            .of
            .and_then(|project| Some((project, cockpit.place_of_services(project)?)));
        let known = (
            cockpit.panel_session(),
            cockpit.docker_for_an_act(cx),
            place,
        );
        let (Some(session), Some(asks), Some((project, place))) = known else {
            return;
        };
        let approvals = cockpit.kept_approvals();
        let finds_lsof = cockpit.finds_lsof();
        let wanted = act.clone();
        let prepares = cx.background_spawn(async move {
            let docker = asks()?;
            let kept = approvals.map(|approvals| approvals.load_services(project));
            let kept = kept.and_then(Result::ok).flatten();
            let is_allowed =
                |file: &Blueprint| kept.as_ref().is_some_and(|kept| kept.print == file.print);
            let lsof = finds_lsof();
            let ready = docker.prepare(&wanted, &place, is_allowed, lsof.as_ref())?;
            Prepared::Ok((ready, kept))
        });
        let task = cx.spawn_in(window, async move |this, cx| {
            let ready = prepares.await;
            let _ = this.update_in(cx, |this, window, cx| this.goes_on(ready, window, cx));
        });
        self.trouble = None;
        self.asks = None;
        self.doing = Some(Doing {
            act,
            session,
            is_agreed,
            is_in_the_terminal: false,
            _prepares: Some(task),
        });
        self.turned(cx);
    }

    fn is_acting_elsewhere(&self, cx: &Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        cockpit.panel_session().is_some_and(|session| {
            let terminals = cockpit.terminals().read(cx);
            terminals.is_running_named(session, SERVICES_TAB, cx)
        })
    }

    fn asks_about_the_others(
        &self,
        act: Act,
        restarts: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self.shared.first().filter(|_| !restarts.is_empty()) else {
            return false;
        };
        let question = Question {
            title: say::services::ask_to_restart_too(restarts.join(", "), session).into(),
            note: say::services::their_file_changed().into(),
            answer: say::services::start(),
            weight: Weight::Usual,
        };
        let view = cx.weak_entity();
        dialogs::ask(question, window, cx, move |window, cx| {
            let act = act.clone();
            let _ = view.update(cx, |view, cx| view.begins(act, true, window, cx));
        });
        true
    }

    fn turned(&mut self, cx: &mut Context<Self>) {
        cx.emit(Turned);
        cx.notify();
    }

    fn goes_on(&mut self, ready: Prepared, window: &mut Window, cx: &mut Context<Self>) {
        let Some(doing) = self.doing.take() else {
            return;
        };
        let of = whose(&doing.act);
        match ready {
            Ok((Ready::Goes(order), _))
                if !doing.is_agreed
                    && self.asks_about_the_others(
                        doing.act.clone(),
                        &order.restarts,
                        window,
                        cx,
                    ) => {}
            Ok((Ready::Goes(order), _)) => {
                let session = doing.session;
                let is_a_shell = matches!(doing.act, Act::Shell(_));
                let runs = self.cockpit.update(cx, |cockpit, cx| match is_a_shell {
                    true => cockpit.open_a_service_shell(session, &order, window, cx),
                    false => cockpit.run_a_service_order(session, &order, window, cx),
                });
                if runs && !is_a_shell {
                    self.doing = Some(Doing {
                        is_in_the_terminal: true,
                        _prepares: None,
                        ..doing
                    });
                }
            }
            Ok((ready, before)) => self.is_refused(doing.act, ready, before, cx),
            Err(Lack::Said(why)) => {
                self.trouble = Some(Trouble {
                    of,
                    why: Why::Said(why),
                });
            }
            Err(_) => {
                tracing::warn!("a service was not touched");
                self.look_again();
            }
        }
        self.turned(cx);
    }

    pub fn is_refused(
        &mut self,
        act: Act,
        ready: Ready,
        before: Option<ApprovedServices>,
        cx: &mut Context<Self>,
    ) {
        let of = whose(&act);
        let trouble = match ready {
            Ready::PortIsTaken {
                service,
                port,
                taken,
            } => {
                let holder = match taken {
                    Taken::By(holder) => Some(holder),
                    Taken::BySomebody => None,
                };
                Trouble {
                    of: Some(service),
                    why: Why::PortIsTaken(port, holder),
                }
            }
            Ready::Differs(file) => {
                self.asks = Some(Asks::of(act, file, before));
                return self.turned(cx);
            }
            Ready::Unread(why) => Trouble {
                of,
                why: Why::Said(why),
            },
            Ready::NotUnderstood => Trouble {
                of,
                why: Why::Said(say::services::in_a_form_not_known().to_owned()),
            },
            Ready::NameIsTaken { project, folder } => Trouble {
                of,
                why: Why::NameIsTaken(project, folder),
            },
            Ready::IsGone | Ready::Goes(_) => return self.look_again(),
        };
        self.trouble = Some(trouble);
        self.turned(cx);
    }

    fn look_again(&self) {
        if let Some(watch) = &self.watch {
            watch.look_again();
        }
    }

    pub(super) fn hear_the_terminal(&mut self, cx: &mut Context<Self>) {
        let is_there = self.doing.as_ref().filter(|doing| doing.is_in_the_terminal);
        let Some(doing) = is_there else {
            return;
        };
        let terminals = self.cockpit.read(cx).terminals().read(cx);
        let tab = terminals.named(doing.session, SERVICES_TAB);
        let ended = match tab.map(|tab| tab.view.read(cx)) {
            None => Some((true, String::new())),
            Some(view) if view.has_ended() => {
                let said = view.last_lines(LAST_LINES).unwrap_or_default();
                Some((view.exit() == Some(Some(0)), said))
            }
            Some(_) => None,
        };
        let Some((went_well, said)) = ended else {
            return;
        };
        let act = self.doing.take().map(|doing| doing.act);
        if let Some(act) = act {
            self.remember(&act);
            if !went_well {
                self.trouble = self.why_not(&act, &said);
            }
        }
        self.look_again();
        self.turned(cx);
    }

    fn remember(&mut self, act: &Act) {
        let seen = self.seen().map(|seen| seen.services.as_slice());
        let services = seen.unwrap_or_default().iter();
        let is_meant = |service: &&Service| match act {
            Act::Start(name) => service.name == *name && service.copy.is_none(),
            Act::Stop(known) | Act::Restart(known) => Key::of(service) == Key::of(known),
            Act::StartAll | Act::StopAll => service.copy.is_none(),
            Act::Shell(_) => false,
        };
        let meant: Vec<Key> = services.filter(is_meant).map(Key::of).collect();
        let stops = matches!(act, Act::Stop(_) | Act::StopAll);
        self.stopped_by_hand.retain(|key| !meant.contains(key));
        if stops {
            self.stopped_by_hand.extend(meant);
        }
    }

    fn why_not(&self, act: &Act, said: &str) -> Option<Trouble> {
        let of = whose(act);
        let why = match ade_services::port_that_was_taken(said) {
            Some(port) => {
                let wanted_by = of.as_deref().unwrap_or_default();
                let holder = self.seen().and_then(|seen| seen.holder(port, wanted_by));
                Why::PortIsTaken(port, holder)
            }
            None => Why::Said(ade_services::reason_in(said)?),
        };
        Some(Trouble { of, why })
    }

    pub(super) fn covers(&self, service: &Service) -> Option<&Act> {
        let act = &self.doing.as_ref()?.act;
        let is_up = service.condition.is_up();
        let is_ours = service.copy.is_none();
        let is_covered = match act {
            Act::Start(name) => is_ours && service.name == *name,
            Act::StartAll => is_ours && !service.is_on_demand && !is_up,
            Act::Stop(known) | Act::Restart(known) => Key::of(known) == Key::of(service),
            Act::StopAll => is_ours && is_up,
            Act::Shell(_) => false,
        };
        is_covered.then_some(act)
    }

    pub fn for_all(&self) -> Option<Act> {
        if self.asks.is_some() {
            return None;
        }
        let mut services = self.seen()?.services.iter();
        let ours = services
            .by_ref()
            .filter(|service| service.copy.is_none() && !service.is_on_demand);
        let up: Vec<bool> = ours.map(|service| service.condition.is_up()).collect();
        match (up.is_empty(), up.iter().all(|is_up| *is_up)) {
            (true, _) => None,
            (false, true) => Some(Act::StopAll),
            (false, false) => Some(Act::StartAll),
        }
    }

    pub fn is_busy(&self) -> bool {
        self.doing.is_some()
    }
}
