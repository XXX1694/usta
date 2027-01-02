use ade_core::forge::{MOST_TRIES, MendStand, Mending, Wait, WhyOff};
use ade_words as say;
use chrono::{DateTime, Utc};

use super::line::{PrLine, PrOther, PrStep, name_of};
use super::sign::PrSign;
use crate::trouble::reset_time;

fn why_it_stopped(why: WhyOff) -> Option<String> {
    Some(match why {
        WhyOff::ThreeTries => say::pr::stopped_after_the_tries(MOST_TRIES),
        WhyOff::SameError => say::pr::stopped_at_the_same_error().to_owned(),
        WhyOff::NotHeard => say::pr::stopped_unheard().to_owned(),
        WhyOff::NoCommit => say::pr::stopped_without_a_commit().to_owned(),
        WhyOff::Person => return None,
    })
}

fn what_it_waits_for(wait: Wait, now: DateTime<Utc>) -> String {
    match wait {
        Wait::NotPushed => say::pr::fixed_here().to_owned(),
        Wait::PersonWorks => say::pr::fixing_waits_for_you().to_owned(),
        Wait::NoAgent => say::pr::fixing_waits_for_claude().to_owned(),
        Wait::InTheChat => say::pr::fixing_waits_in_the_chat().to_owned(),
        Wait::NoLog => say::pr::fixing_waits_for_the_log().to_owned(),
        Wait::Plan(until) => say::pr::fixing_waits_for_the_limit(reset_time(until, now)),
    }
}

impl PrLine {
    #[must_use]
    pub(crate) fn mended_by(mut self, mending: Option<&Mending>, now: DateTime<Utc>) -> Self {
        let own = mending.filter(|mending| mending.pr == self.id && !self.is_over);
        let Some(mending) = own.filter(|_| !self.is_dim()) else {
            return self;
        };
        let name = name_of(&self.id);
        match &mending.stand {
            MendStand::Armed => {}
            MendStand::Fixes { nth, checks } => {
                let checks = checks.join(", ");
                self.line = say::pr::claude_fixes(name, checks, nth, MOST_TRIES);
                self.sign = Some(PrSign::Mends);
                self.step = Some(PrStep::StopFixing);
                return self;
            }
            MendStand::Waits(wait) => self.under = Some(what_it_waits_for(*wait, now)),
            MendStand::Stopped(why) => self.under = why_it_stopped(*why).or(self.under),
            MendStand::Done(tries) => self.under = Some(say::pr::fixed_in(*tries)),
        }
        if mending.is_on() {
            self.others.insert(0, PrOther::StopFixing);
        }
        self
    }
}

pub(crate) fn in_short(mending: &Mending) -> Option<String> {
    let MendStand::Fixes { nth, checks } = &mending.stand else {
        return None;
    };
    let name = name_of(&mending.pr);
    Some(say::pr::fixing_in_short(
        name,
        checks.join(", "),
        nth,
        MOST_TRIES,
    ))
}
