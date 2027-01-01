use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Instant;

use ade_bridge::phone::{known_before, own_folder, sends_every_session};
use ade_bridge::readiness::Step;
use ade_core::week::Opened;
use ade_core::{
    AgentKind, BusEvent, BusRecv, EventId, PhoneLack, PhoneLink, PhoneNews, SessionId, UserReply,
    time,
};
use ade_host::card_of;
use ade_host::launch::NightPhone;
use ade_words as say;
use gpui_kit::{App, AppContext as _, ClipboardItem, Context, Window};

use super::{Change, Cockpit};
use crate::closed::Part;
use crate::motion::now;
use crate::phone::{Act, Beside, Stand, reason, told};
use crate::prefs;
use crate::toasts::{self, Toast};
use crate::tokens::motion;
use crate::week;

const COMMAND: &str = "/remote-control";
const LEAVES: &str = "phone-leaves";

#[derive(Default)]
pub(super) struct Phones {
    is_offered: bool,
    beside: Beside,
    answered: RefCell<HashSet<String>>,
    told: HashSet<EventId>,
    linked: HashMap<SessionId, bool>,
    came_at: HashMap<SessionId, Instant>,
}

impl Cockpit {
    pub fn offer_the_phone(&mut self) {
        self.phones.is_offered = true;
    }

    pub fn stands_beside_the_phone(&mut self, beside: Beside) {
        self.phones.beside = beside;
    }

    pub fn offers_the_phone(&self, id: SessionId, cx: &App) -> bool {
        let session = self.state.session(id);
        let is_claude = session.is_some_and(|it| it.agent == AgentKind::Claude);
        let is_open = Part::Phone.is_open() && self.phones.is_offered;
        is_open && is_claude && self.has_agent(id, cx)
    }

    pub fn phone_in_reach(&self, cx: &App) -> Option<SessionId> {
        let shown = self.shown_session()?;
        self.offers_the_phone(shown, cx).then_some(shown)
    }

    pub fn phone_lack(&self) -> Option<PhoneLack> {
        known_before(self.readiness())
    }

    pub(super) fn night_on_the_phone(&self, cx: &App) -> NightPhone {
        NightPhone {
            always: prefs::read(cx).queue_phone && Part::Phone.is_open(),
            lack: self.phone_lack(),
        }
    }

    pub fn phone_stand(&self, id: SessionId, cx: &App) -> Option<Stand> {
        let session = self.state.session(id)?;
        let waits = session.phone.link == PhoneLink::AfterTheTurn;
        let line_is_taken = waits && self.line_is_taken(id, cx);
        let known = self.known_lack(&session.project_root);
        Some(Stand::of(
            session,
            known,
            (self.phones.beside, line_is_taken),
            time::now(),
        ))
    }

    fn known_lack(&self, root: &Path) -> Option<PhoneLack> {
        let comes_by_a_gateway = self.repairs.gateways.has(root);
        let gateway = comes_by_a_gateway.then_some(PhoneLack::Elsewhere);
        self.phone_lack().or(gateway)
    }

    pub fn looks_beside_the_phone(&mut self, cx: &mut Context<Self>) {
        if !self.phones.is_offered {
            return;
        }
        let looks = cx.background_spawn(async {
            Beside {
                every_session: sends_every_session(&own_folder()),
                on_battery: ade_host::is_on_battery(),
            }
        });
        cx.spawn(async move |this, cx| {
            let beside = looks.await;
            let _ = this.update(cx, |this, cx| {
                if std::mem::replace(&mut this.phones.beside, beside) != beside {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn tells_the_phone(&self, id: SessionId, news: PhoneNews) {
        self.reply(UserReply::Phone {
            session_id: id,
            news,
        });
    }

    pub fn wants_the_phone(&self, id: SessionId) {
        self.tells_the_phone(id, PhoneNews::Wanted);
    }

    pub fn takes_the_wish_back(&self, id: SessionId) {
        self.tells_the_phone(id, PhoneNews::NotWanted);
    }

    pub fn sends_to_the_phone(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = self.state.session(id);
        let known = session.and_then(|session| self.known_lack(&session.project_root));
        match (self.phone_stand(id, cx), known) {
            (Some(Stand::Lacking(_)), Some(lack)) => {
                let told = reason(&lack);
                let toast = match told.advice {
                    Some(advice) => Toast::warning(advice).title(told.headline),
                    None => Toast::warning(told.headline),
                };
                toasts::push(toast, window, cx);
            }
            (Some(Stand::Off | Stand::Lost | Stand::Leaving { .. } | Stand::Lacking(_)), _) => {
                week::opened(Opened::Phone, self.pen(), cx);
                self.wants_the_phone(id)
            }
            _ => {}
        }
    }

    pub fn disconnects_the_phone(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let linked = self.state.session(id).filter(|it| it.phone.link.is_on());
        let Some(session) = linked else {
            return;
        };
        let is_leaving = session.phone.wanted == Some(false);
        if session.main_agent_works() {
            let later = Toast::info(say::phone::disconnect_after());
            return toasts::push(later.key(LEAVES), window, cx);
        }
        let told = if self.line_is_taken(id, cx) {
            say::phone::clear_the_line()
        } else if self.send_prompt_to(id, COMMAND, cx) {
            self.tells_the_phone(id, PhoneNews::NotWanted);
            say::phone::press_disconnect()
        } else if is_leaving {
            say::phone::press_disconnect()
        } else {
            say::phone::answer_first()
        };
        self.open_agent_terminal(window, cx);
        toasts::push(Toast::info(told).key(LEAVES), window, cx);
    }

    fn line_is_taken(&self, id: SessionId, cx: &App) -> bool {
        let agent = self.terminals.read(cx).running_agent(id, cx);
        let draft = agent.and_then(|agent| agent.read(cx).draft());
        draft.is_some_and(|draft| !draft.starts_with(COMMAND))
    }

    pub fn night_without_the_phone(&self, cx: &App) -> Option<PhoneLack> {
        if !Part::Phone.is_open() || !self.phones.is_offered {
            return None;
        }
        let NightPhone { always, lack } = self.night_on_the_phone(cx);
        let mut waiting = self.state.queue().not_over();
        let is_missed = waiting.any(|task| task.phone.unwrap_or(always));
        lack.filter(|_| is_missed)
    }

    pub fn copies_the_link(&self, id: SessionId, cx: &mut Context<Self>) {
        let session = self.state.session(id);
        if let Some(link) = session.and_then(|session| session.phone.link.url()) {
            cx.write_to_clipboard(ClipboardItem::new_string(link.to_owned()));
        }
    }

    pub fn acts_for_the_phone(
        &mut self,
        id: SessionId,
        act: &Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match act {
            Act::Send | Act::Again | Act::BringBack => self.wants_the_phone(id),
            Act::Terminal => {
                self.open_agent_terminal(window, cx);
            }
            other => self.mends_the_phone(other, window, cx),
        }
    }

    pub fn mends_the_phone(&mut self, act: &Act, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            Act::Update => {
                let is_there = self.readiness().claude.installed().is_some();
                let step = match is_there {
                    true => Step::Update,
                    false => Step::Install,
                };
                self.take_step(step, window, cx);
            }
            Act::SignIn | Act::SignInWithAPlan => self.sign_in(window, cx),
            Act::Open(address) => cx.open_url(address),
            Act::OpenFile(file) => cx.open_with_system(file),
            Act::Send | Act::Again | Act::BringBack | Act::Terminal => {}
        }
    }

    pub(super) fn notes_the_answer(&self, reply: &UserReply) {
        if let Some(request) = reply.request_id() {
            let mut answered = self.phones.answered.borrow_mut();
            answered.insert(request.to_owned());
        }
    }

    pub fn is_answered_already(&self, reply: &UserReply) -> bool {
        let request = reply.request_id().filter(|_| Part::Phone.is_open());
        let Some(request) = request else {
            return false;
        };
        let timeline = self.state.timeline(reply.session_id());
        let cards = timeline.into_iter().flat_map(|it| it.told_events());
        let mut cards = cards.filter_map(|event| card_of(event));
        let known = cards.find(|(number, _)| *number == request);
        let is_closed = known.is_some_and(|(_, is_open)| !is_open);
        is_closed || self.phones.answered.borrow().contains(request)
    }

    pub(super) fn hears_of_the_phone(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        self.hears_what_is_asked_again(batch);
        self.hears_what_ran_all_the_same(batch, cx);
        self.hears_who_is_on_the_phone(batch, cx);
    }

    fn hears_what_is_asked_again(&self, batch: &[BusRecv]) {
        let mut answered = self.phones.answered.borrow_mut();
        if answered.is_empty() {
            return;
        }
        for message in batch {
            if let BusRecv::Event(BusEvent::Trace(row)) = message
                && let Some((number, true)) = card_of(row)
            {
                answered.remove(number);
            }
        }
    }

    fn hears_what_ran_all_the_same(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        for message in batch {
            let BusRecv::Event(BusEvent::Trace(row)) = message else {
                continue;
            };
            let was_denied_here = card_of(row)
                .is_some_and(|(number, _)| self.phones.answered.borrow().contains(number));
            let ran = told::ran_against_the_person(row.settled_by());
            if ran && was_denied_here && self.phones.told.insert(row.id) {
                cx.emit(Change::RanAllTheSame(row.session_id));
            }
        }
    }

    fn looks_at_the_line_again(&self, cx: &mut Context<Self>) {
        let pause = cx.background_executor().timer(motion::SECOND);
        cx.spawn(async move |this, cx| {
            pause.await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    fn hears_who_is_on_the_phone(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        for message in batch {
            let BusRecv::Event(BusEvent::Session(session)) = message else {
                continue;
            };
            if session.phone.link == PhoneLink::AfterTheTurn {
                self.looks_at_the_line_again(cx);
            }
            let is_on = session.phone.link.is_on();
            let was_on = self.phones.linked.insert(session.id, is_on);
            match (was_on, is_on) {
                (Some(false), true) => {
                    self.phones.came_at.insert(session.id, now(cx));
                }
                (_, false) => {
                    self.phones.came_at.remove(&session.id);
                }
                _ => {}
            }
        }
    }

    pub(crate) fn came_to_the_phone_at(&self, id: SessionId) -> Option<Instant> {
        self.phones.came_at.get(&id).copied()
    }

    pub(super) fn may_be_answered_again(&self, request: &str) {
        self.phones.answered.borrow_mut().remove(request);
    }

    pub fn is_on_the_phone(&self, id: SessionId) -> bool {
        let link = self.state.session(id).map(|session| &session.phone.link);
        link.is_some_and(PhoneLink::is_on) && Part::Phone.is_open()
    }
}
