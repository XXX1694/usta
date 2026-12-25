use std::sync::Arc;

use ade_core::forge::{MendStand, Mending, Pr, Repair, Step};
use ade_core::{BusEvent, SessionId, TaskSession};
use ade_forge::Fall;
use ade_git::Tip;
use chrono::{DateTime, TimeDelta, Utc};

use super::super::sight::A_COMMAND_MAY_RUN;

const A_TURN_HAS_BEGUN: TimeDelta = TimeDelta::seconds(15);

pub(super) struct Mend {
    pub(super) repair: Repair,
    pub(super) pr: Option<Pr>,
    pub(super) falls: Option<(String, Vec<Fall>)>,
    pub(super) is_reading: bool,
    pub(super) logs_rest: Option<(String, DateTime<Utc>)>,
    pub(super) is_sending: bool,
    pub(super) begun_by_the_person_at: Option<String>,
    pub(super) mended: Option<(String, usize)>,
    pub(super) typed: Option<String>,
    pub(super) heard_at: Option<DateTime<Utc>>,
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
            logs_rest: None,
            is_sending: false,
            begun_by_the_person_at: None,
            mended: None,
            typed: None,
            heard_at: None,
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

    pub(super) fn has_answered(&self, session: &TaskSession, now: DateTime<Utc>) -> bool {
        let Some(heard) = self.heard_at else {
            return false;
        };
        let rested = session.rested_at;
        let is_late = rested.is_some_and(|rested| now - rested >= A_COMMAND_MAY_RUN);
        let is_alone = session.commands_left_running == 0 || is_late;
        let has_rested = rested >= Some(heard) || now - heard >= A_TURN_HAS_BEGUN;
        has_rested && !session.waits_for_subagents && is_alone
    }

    pub(super) fn lacks_a_log(&self) -> bool {
        let head = self.pr.as_ref().map(|pr| pr.head.as_str());
        let is_here = |at: &str| Some(at) == head;
        let says_nothing = self.falls.as_ref();
        let says_nothing = says_nothing.is_some_and(|(at, falls)| is_here(at) && falls.is_empty());
        says_nothing || self.logs_rest.as_ref().is_some_and(|(at, _)| is_here(at))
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
        let rests = self.logs_rest.as_ref();
        let rests = rests.is_some_and(|(at, until)| *at == pr.head && now < *until);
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
