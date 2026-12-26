use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, PhoneLack, PhoneLink, PhoneNews, TaskSession, TraceEvent, UserReply};
use tokio::time::{Instant, sleep};

use super::look::{Look, reads};
use super::menu::Menu;
use super::{is_at_work, says};
use crate::cards::number_of;
use crate::seats::Seat;

const COMMAND: &str = "/remote-control";
const ENTER: &[u8] = b"\r";
const BEFORE_ENTER: Duration = Duration::from_millis(150);
const KEEPS_AWAKE_FOR: Duration = Duration::from_secs(60 * 60);
const LOOKS_FOR_A_LINK: u8 = 20;
const NOT_AT_EVERY_LOOK: u8 = 4;
const LEAVES_WITHIN: Duration = Duration::from_secs(10 * 60);

fn is_ours(draft: &str) -> bool {
    let hint = draft.strip_prefix(COMMAND);
    hint.is_some_and(|hint| hint.is_empty() || hint.starts_with(char::is_whitespace))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Next {
    Type,
    Enter,
    Wait,
}

impl Next {
    pub(super) fn of(is_free: bool, draft: Option<&str>) -> Self {
        match draft {
            _ if !is_free => Next::Wait,
            None => Next::Type,
            Some(draft) if is_ours(draft) => Next::Enter,
            Some(_) => Next::Wait,
        }
    }

    fn for_the(seat: &Seat) -> Self {
        Self::of(seat.is_free_for_a_message(), seat.draft().as_deref())
    }
}

pub(super) struct Known {
    session: Arc<TaskSession>,
    cards: HashSet<String>,
    shown: HashSet<String>,
    menu: Menu,
    was_sent: bool,
    said_before: Option<PhoneLack>,
    looks_for_a_link: u8,
    waits_since: Option<Instant>,
    leaves_since: Option<Instant>,
}

impl Known {
    pub(super) fn of(session: Arc<TaskSession>) -> Self {
        let mut known = Self {
            session: Arc::clone(&session),
            cards: HashSet::new(),
            shown: HashSet::new(),
            menu: Menu::default(),
            was_sent: false,
            said_before: None,
            looks_for_a_link: 0,
            waits_since: None,
            leaves_since: None,
        };
        known.learns(session);
        known
    }

    pub(super) fn learns(&mut self, session: Arc<TaskSession>) {
        if session.phone.link != PhoneLink::AfterTheTurn {
            self.was_sent = false;
        }
        if session.phone.link.is_on() != self.session.phone.link.is_on() {
            self.looks_for_a_link = 0;
        }
        let waits = session.agent_status == AgentStatus::NeedsYou && session.phone.link.is_on();
        let leaves = session.phone.link.is_on() && session.phone.wanted == Some(false);
        self.leaves_since = match leaves {
            true => self.leaves_since.or_else(|| Some(Instant::now())),
            false => None,
        };
        self.waits_since = match waits {
            true => self.waits_since.or_else(|| Some(Instant::now())),
            false => None,
        };
        self.session = session;
    }

    pub(super) fn learns_of_a_card(&mut self, row: &TraceEvent) {
        let Some((number, is_open)) = number_of(row) else {
            return;
        };
        match is_open {
            true => self.cards.insert(number.to_owned()),
            false => self.cards.remove(number),
        };
        let is_shown = is_open && row.waits_in_terminal();
        let is_news = match is_shown {
            true => self.shown.insert(number.to_owned()),
            false => self.shown.remove(number),
        };
        if is_news {
            self.menu = Menu::default();
        }
    }

    pub(super) fn waits_for_an_answer(&self) -> bool {
        let since = self.waits_since;
        since.is_some_and(|since| since.elapsed() < KEEPS_AWAKE_FOR)
    }

    fn may_be_leaving(&self) -> bool {
        let since = self.leaves_since;
        since.is_some_and(|since| since.elapsed() < LEAVES_WITHIN)
    }

    fn may_find_a_link(&self) -> bool {
        self.looks_for_a_link < LOOKS_FOR_A_LINK
    }

    pub(super) fn is_to_be_looked_at(&self) -> bool {
        let is_awaited = match &self.session.phone.link {
            PhoneLink::AfterTheTurn => !self.was_sent,
            PhoneLink::Asked { .. } => true,
            PhoneLink::Refused { lack } => *lack == PhoneLack::Consent,
            PhoneLink::On { url: None, .. } => self.may_find_a_link(),
            PhoneLink::Off => self.may_find_a_link() && self.session.heard_at.is_some(),
            PhoneLink::On { .. } | PhoneLink::Lost { .. } => false,
        };
        let is_news_due = is_awaited || self.may_be_leaving();
        is_news_due || !self.shown.is_empty() || self.waits_since.is_some()
    }

    pub(super) async fn looks_at(&mut self, seat: Option<&Seat>) -> Vec<UserReply> {
        let Some(seat) = seat else {
            return Vec::new();
        };
        let id = self.session.id;
        let mut told = Vec::new();
        if !self.shown.is_empty() && self.menu.is_answered(seat.reading()) {
            self.shown.clear();
            told.push(UserReply::AnsweredInTerminal { session_id: id });
        }
        let look = Look {
            session: &self.session,
            screen: seat.last_lines(super::look::LINES),
            said_before: self.said_before.as_ref(),
            was_started_without: seat.was_started_without_the_phone(),
        };
        if self.may_be_leaving() && look.has_left() {
            told.push(says(id, PhoneNews::Left));
            return told;
        }
        match &self.session.phone.link {
            PhoneLink::AfterTheTurn if self.may_be_typed_to() => {
                let is_there = look.link_since(seat.began()).await;
                self.said_before = look.refusal();
                if let Some(link) = is_there {
                    self.was_sent = true;
                    told.push(says(id, link));
                } else if sends_the_command(seat).await {
                    self.was_sent = true;
                    told.push(says(id, PhoneNews::Asked));
                }
            }
            PhoneLink::Off | PhoneLink::On { url: None, .. } if self.may_find_a_link() => {
                let is_due = self.looks_for_a_link.is_multiple_of(NOT_AT_EVERY_LOOK);
                self.looks_for_a_link += 1;
                if is_due {
                    let link = look.link_since(seat.began()).await;
                    told.extend(link.map(|link| says(id, link)));
                }
            }
            PhoneLink::Asked { since } => {
                let news = reads(&look, *since).await;
                told.extend(news.map(|news| says(id, news)));
            }
            PhoneLink::Refused {
                lack: PhoneLack::Consent,
            } => {
                let news = look.after_the_consent().await;
                told.extend(news.map(|news| says(id, news)));
            }
            _ => {}
        }
        told
    }

    fn may_be_typed_to(&self) -> bool {
        let is_heard = self.session.heard_at.is_some();
        let is_resting = !is_at_work(self.session.agent_status);
        !self.was_sent && is_heard && is_resting && self.cards.is_empty()
    }
}

async fn sends_the_command(seat: &Seat) -> bool {
    if Next::for_the(seat) == Next::Type {
        if !seat.pastes_for_the_person(COMMAND) {
            return false;
        }
        sleep(BEFORE_ENTER).await;
    }
    Next::for_the(seat) != Next::Wait && seat.types_for_the_person(ENTER.to_vec())
}
