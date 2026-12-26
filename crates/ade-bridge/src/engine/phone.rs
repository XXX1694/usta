use ade_core::{Ability, PhoneLink, PhoneNews, time};
use chrono::{DateTime, Utc};

use super::{HEARD_EVERY_MS, Live};
use crate::agent::Agent;
use crate::event::{HookEvent, HookKind};

const GONE_AFTER: u8 = 2;

impl Live {
    pub(super) fn hears_the_phone(&mut self, event: &HookEvent) {
        let has_a_phone = self.session.can(Ability::LivesOnThePhone);
        if !has_a_phone || !Agent::of(&event.common).is_main() {
            return;
        }
        if let HookKind::SessionStart { source } = &event.kind {
            if matches!(source.as_str(), "startup" | "resume") {
                self.starts_beside_the_phone();
            }
            return;
        }
        match &event.common.phone {
            Some(id) => self.is_on_the_phone(id),
            None => self.may_have_left_the_phone(),
        }
    }

    fn starts_beside_the_phone(&mut self) {
        self.hooks_without_a_phone = 0;
        let phone = &mut self.session.phone;
        phone.lost_at = None;
        phone.link = match (&phone.link, phone.wanted) {
            (PhoneLink::Asked { since }, Some(true)) => PhoneLink::Asked { since: *since },
            (_, Some(true)) => PhoneLink::Asked { since: time::now() },
            _ => PhoneLink::Off,
        };
    }

    fn is_on_the_phone(&mut self, id: &str) {
        self.hooks_without_a_phone = 0;
        let now = time::now();
        let phone = &mut self.session.phone;
        let mut url = None;
        if let PhoneLink::On {
            id: known,
            url: link,
            heard_at,
        } = &phone.link
        {
            let is_the_same = known.as_deref().is_none_or(|known| known == id);
            let age = now.signed_duration_since(heard_at).num_milliseconds();
            if known.is_some() && is_the_same && age < HEARD_EVERY_MS {
                return;
            }
            url = link.clone().filter(|_| is_the_same);
        }
        phone.seen_at = Some(now);
        phone.link = PhoneLink::On {
            id: Some(id.to_owned()),
            url,
            heard_at: now,
        };
    }

    fn may_have_left_the_phone(&mut self) {
        if !self.session.phone.link.is_on() {
            return;
        }
        self.hooks_without_a_phone += 1;
        let is_sent_away = self.session.phone.wanted == Some(false);
        if is_sent_away || self.hooks_without_a_phone >= GONE_AFTER {
            self.is_without_the_phone();
        }
    }

    fn is_without_the_phone(&mut self) {
        self.hooks_without_a_phone = 0;
        let now = time::now();
        let phone = &mut self.session.phone;
        phone.lost_at = Some(now);
        phone.link = match phone.wanted {
            Some(false) => PhoneLink::Off,
            _ => PhoneLink::Lost { at: now },
        };
    }

    pub(super) fn reads_of_a_link(&mut self, url: String, at: Option<DateTime<Utc>>) {
        let phone = &self.session.phone;
        let is_known = phone.link.url() == Some(url.as_str());
        let is_older = |lost: DateTime<Utc>| at.is_none_or(|at| at <= lost);
        if !is_known && !phone.lost_at.is_some_and(is_older) {
            self.has_a_link(url);
        }
    }

    fn has_a_link(&mut self, url: String) {
        self.hooks_without_a_phone = 0;
        let now = time::now();
        let phone = &mut self.session.phone;
        let known = match &mut phone.link {
            PhoneLink::On { id, .. } => id.take(),
            _ => None,
        };
        phone.seen_at = Some(now);
        phone.link = PhoneLink::On {
            id: known,
            url: Some(url),
            heard_at: now,
        };
    }

    pub(super) fn hears_of_the_phone(&mut self, news: &PhoneNews) {
        let phone = &mut self.session.phone;
        match news {
            PhoneNews::Wanted => {
                phone.wanted = Some(true);
                if !phone.link.is_on() && !phone.link.is_awaited() {
                    phone.link = PhoneLink::AfterTheTurn;
                }
            }
            PhoneNews::NotWanted if phone.link == PhoneLink::AfterTheTurn => {
                (phone.wanted, phone.link) = (None, PhoneLink::Off);
            }
            PhoneNews::NotWanted => {
                phone.wanted = Some(false);
                if !phone.link.is_on() {
                    phone.link = PhoneLink::Off;
                }
            }
            PhoneNews::Asked if !phone.link.is_on() => {
                phone.link = PhoneLink::Asked { since: time::now() };
            }
            PhoneNews::Left if phone.link.is_on() => self.is_without_the_phone(),
            PhoneNews::Asked | PhoneNews::Left => {}
            PhoneNews::Linked(url) => self.has_a_link(url.clone()),
            PhoneNews::Refused(lack) => {
                if !phone.link.is_on() {
                    phone.link = PhoneLink::Refused { lack: lack.clone() };
                }
            }
        }
    }
}
