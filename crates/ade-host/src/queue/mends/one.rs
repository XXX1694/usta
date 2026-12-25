use std::sync::Arc;

use ade_core::forge::{MendStand, Mending, Pr, Repair, Step};
use ade_core::{BusEvent, SessionId};
use ade_forge::Fall;
use ade_git::Tip;
use chrono::{DateTime, Utc};

pub(super) struct Mend {
    pub(super) repair: Repair,
    pub(super) pr: Option<Pr>,
    pub(super) falls: Option<(String, Vec<Fall>)>,
    pub(super) is_reading: bool,
    pub(super) logs_rest_until: Option<DateTime<Utc>>,
    pub(super) is_sending: bool,
    pub(super) begun_by_the_person_at: Option<String>,
    pub(super) mended: Option<(String, usize)>,
    pub(super) typed: Option<String>,
    pub(super) tip: Option<Tip>,
    pub(super) stand: MendStand,
}

impl Mend {
    pub(super) fn of(repair: Repair) -> Self {
        let stand = match repair.why_off {
            Some(why) => MendStand::Stopped(why),
            None => MendStand::Armed,
        };
        Self {
            repair,
            pr: None,
            falls: None,
            is_reading: false,
            logs_rest_until: None,
            is_sending: false,
            begun_by_the_person_at: None,
            mended: None,
            typed: None,
            tip: None,
            stand,
        }
    }

    pub(super) fn told(&self, session: SessionId) -> BusEvent {
        let mending = Mending {
            pr: self.repair.pr.clone(),
            head: self.pr.as_ref().map(|pr| pr.head.clone()),
            stand: self.stand.clone(),
        };
        BusEvent::Mending(session, Some(Arc::new(mending)))
    }

    pub(super) fn falls_here(&self) -> &[Fall] {
        let head = self.pr.as_ref().map(|pr| pr.head.as_str());
        let falls = self.falls.as_ref();
        let own = falls.filter(|(at, _)| Some(at.as_str()) == head);
        own.map_or(&[], |(_, falls)| falls)
    }

    pub(super) fn wants_the_logs(&self, now: DateTime<Utc>) -> Option<&Pr> {
        let pr = self.pr.as_ref().filter(|pr| !pr.from_a_fork)?;
        let is_red = !pr.is_going() && pr.failed().next().is_some();
        let rests = self.logs_rest_until.is_some_and(|until| now < until);
        let has_read = self.falls.as_ref().is_some_and(|(at, _)| *at == pr.head);
        (is_red && !has_read && !rests && !self.is_reading).then_some(pr)
    }

    pub(super) fn stands_after(&self, step: &Step) -> MendStand {
        if let Some(why) = self.repair.why_off {
            return MendStand::Stopped(why);
        }
        if let Step::Waits(wait) = step {
            return MendStand::Waits(*wait);
        }
        if self.repair.counted > 0 {
            let last = self.repair.made.last();
            let fell = last.map_or(&[][..], |last| &last.fell);
            return MendStand::Fixes {
                nth: self.repair.counted,
                checks: fell.iter().map(|fell| fell.check.clone()).collect(),
            };
        }
        let head = self.pr.as_ref().map(|pr| pr.head.as_str());
        let mended = self.mended.as_ref();
        let mended = mended.filter(|(at, _)| Some(at.as_str()) == head);
        mended.map_or(MendStand::Armed, |(_, tries)| MendStand::Done(*tries))
    }
}
