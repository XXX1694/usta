use std::sync::Arc;

use ade_core::forge::{MendStand, Mending, Pr, Repair, Step};
use ade_core::{BusEvent, SessionId, TaskSession};
use ade_forge::Fall;
use ade_git::Tip;
use chrono::{DateTime, TimeDelta, Utc};

use super::super::sight::A_COMMAND_MAY_RUN;
use crate::awake::Need;

const A_TURN_HAS_BEGUN: TimeDelta = TimeDelta::seconds(15);
const A_PUSH_IS_SEEN_WITHIN: TimeDelta = TimeDelta::minutes(10);
const CHECKS_MAY_RUN: TimeDelta = TimeDelta::hours(6);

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
    pub(super) watched: Option<(Watched, DateTime<Utc>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Watched {
    Push(String),
    Checks(String),
}

impl Watched {
    fn is_worth_waiting(&self, waited: TimeDelta) -> bool {
        match self {
            Self::Push(_) => waited < A_PUSH_IS_SEEN_WITHIN,
            Self::Checks(_) => waited < CHECKS_MAY_RUN,
        }
    }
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
            watched: None,
        }
    }

    fn what_goes_on_there(&self) -> Option<Watched> {
        let pr = self.pr.as_ref().filter(|pr| !pr.is_over())?;
        let tip = self.tip.as_ref();
        let sent = tip.filter(|tip| tip.is_sent && tip.head != pr.head);
        match sent {
            Some(tip) => Some(Watched::Push(tip.head.clone())),
            None => pr.is_going().then(|| Watched::Checks(pr.head.clone())),
        }
    }

    pub(super) fn need(&mut self, now: DateTime<Utc>) -> Need {
        if self.repair.why_off.is_some() {
            self.watched = None;
            return Need::Nothing;
        }
        if self.is_sending || self.is_reading {
            return Need::Works;
        }
        let since = self.watched.take();
        self.watched = self.what_goes_on_there().map(|watched| {
            let known = since.filter(|(before, _)| *before == watched);
            known.unwrap_or((watched, now))
        });
        let watched = self.watched.as_ref();
        match watched.is_some_and(|(what, since)| what.is_worth_waiting(now - *since)) {
            true => Need::Works,
            false => Need::Nothing,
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

#[cfg(test)]
mod tests {
    use ade_core::forge::{Repo, WhyOff};
    use ade_core::time;
    use serde_json::json;

    use super::*;

    fn pr(head: &str, outcome: &str) -> Pr {
        let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
        serde_json::from_value(json!({
            "url": id.page(), "id": id, "title": "Splits", "state": "open", "is_draft": false,
            "head": head, "branch": "splits", "base": "main", "from_a_fork": false,
            "joins": "yes", "gate": "open", "review": "not_needed", "open_threads": 0,
            "checks": [{ "name": "test", "group": "ci", "outcome": outcome, "job": null }],
            "changed_at": "2026-12-24T17:39:09Z",
        }))
        .unwrap()
    }

    fn mends(head: &str, outcome: &str, tip: &str) -> Mend {
        let seen = pr(head, outcome);
        let mut mend = Mend::of(Repair::of(seen.id.clone()));
        mend.pr = Some(seen);
        mend.tip = Some(Tip {
            branch: Some("splits".to_owned()),
            head: tip.to_owned(),
            is_sent: true,
        });
        mend
    }

    #[test]
    fn checks_that_run_are_work_and_checks_that_ended_are_not() {
        let now = time::now();
        for (outcome, need) in [
            ("runs", Need::Works),
            ("waits", Need::Works),
            ("passed", Need::Nothing),
            ("failed", Need::Nothing),
        ] {
            assert_eq!(mends("one", outcome, "one").need(now), need, "{outcome}");
        }
        let mut off = mends("one", "runs", "one");
        off.repair.why_off = Some(WhyOff::Person);
        assert_eq!(off.need(now), Need::Nothing, "nobody mends it");
    }

    #[test]
    fn a_log_that_is_read_and_a_message_on_its_way_are_work() {
        let now = time::now();
        let mut red = mends("one", "failed", "one");
        assert_eq!(red.need(now), Need::Nothing);
        red.is_reading = true;
        assert_eq!(red.need(now), Need::Works);
        (red.is_reading, red.is_sending) = (false, true);
        assert_eq!(red.need(now), Need::Works);
        red.repair.why_off = Some(WhyOff::ThreeTries);
        assert_eq!(red.need(now), Need::Nothing, "it was given up");
    }

    #[test]
    fn checks_and_a_push_are_not_waited_for_for_ever() {
        let begun = time::now();
        let after = |minutes| begun + TimeDelta::minutes(minutes);
        let mut hangs = mends("one", "runs", "one");
        assert_eq!(hangs.need(begun), Need::Works);
        assert_eq!(hangs.need(after(359)), Need::Works);
        assert_eq!(hangs.need(after(360)), Need::Nothing);
        hangs.pr = Some(pr("two", "runs"));
        hangs.tip.as_mut().unwrap().head = "two".to_owned();
        assert_eq!(hangs.need(after(361)), Need::Works, "these are new ones");
        let mut pushed = mends("one", "failed", "two");
        assert_eq!(pushed.need(begun), Need::Works, "GitHub did not see it yet");
        assert_eq!(pushed.need(after(10)), Need::Nothing);
    }
}
