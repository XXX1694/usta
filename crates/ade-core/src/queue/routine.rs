use chrono::{DateTime, Datelike, Days as Ahead, NaiveDate, NaiveTime, TimeDelta};
use chrono::{TimeZone, Utc, Weekday};
use serde::{Deserialize, Serialize};

use super::{DraftRefused, QueueDraft, QueueReason, QueueStep, QueuedTask, TaskAfter, TaskPlace};
use crate::ids::{ProjectId, RoutineId};

const STILL_IN_TIME: TimeDelta = TimeDelta::hours(1);
const CLOCK_WAS_PUT_BACK: TimeDelta = TimeDelta::days(1);
const SKIPPED_BY_SUMMER_TIME: TimeDelta = TimeDelta::hours(1);
const A_WEEK_AND_TODAY: usize = 8;
const LONGEST_LOOK_BACK: Ahead = Ahead::new(400);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutineDays {
    Every,
    #[default]
    Weekdays,
    On(Weekday),
}

impl RoutineDays {
    pub const ALL: [RoutineDays; 9] = [
        RoutineDays::Weekdays,
        RoutineDays::Every,
        RoutineDays::On(Weekday::Mon),
        RoutineDays::On(Weekday::Tue),
        RoutineDays::On(Weekday::Wed),
        RoutineDays::On(Weekday::Thu),
        RoutineDays::On(Weekday::Fri),
        RoutineDays::On(Weekday::Sat),
        RoutineDays::On(Weekday::Sun),
    ];

    fn holds(self, day: NaiveDate) -> bool {
        let day = day.weekday();
        match self {
            RoutineDays::Every => true,
            RoutineDays::Weekdays => !matches!(day, Weekday::Sat | Weekday::Sun),
            RoutineDays::On(only) => day == only,
        }
    }

    pub fn next<Z: TimeZone>(
        self,
        clock: NaiveTime,
        now: DateTime<Utc>,
        zone: &Z,
    ) -> Option<DateTime<Utc>> {
        let today = now.with_timezone(zone).date_naive();
        let days = today.iter_days().take(A_WEEK_AND_TODAY);
        let mut all = days.filter(|day| self.holds(*day));
        all.find_map(|day| told_on(day, clock, zone).filter(|at| *at > now))
    }
}

fn told_on<Z: TimeZone>(day: NaiveDate, clock: NaiveTime, zone: &Z) -> Option<DateTime<Utc>> {
    let told = day.and_time(clock);
    let there = |told| zone.from_local_datetime(&told).earliest();
    let at = there(told).or_else(|| there(told + SKIPPED_BY_SUMMER_TIME));
    at.map(|at| at.with_timezone(&Utc))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineDraft {
    pub task: QueueDraft,
    pub days: RoutineDays,
    pub clock: NaiveTime,
}

impl RoutineDraft {
    pub fn fits(&self) -> Result<(), DraftRefused> {
        self.task.fits(None, &[])
    }

    fn standing_alone(mut self) -> Self {
        (self.task.after, self.task.place) = (TaskAfter::Now, TaskPlace::NewCopy);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnSchedule {
    pub routine: RoutineId,
    pub due: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routine {
    pub id: RoutineId,
    pub draft: RoutineDraft,
    pub is_on: bool,
    pub since: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Due {
    pub runs: Option<DateTime<Utc>>,
    pub skipped: Vec<(DateTime<Utc>, QueueReason)>,
}

impl Routine {
    pub fn new(id: RoutineId, draft: RoutineDraft, at: DateTime<Utc>) -> Self {
        Self {
            id,
            draft: draft.standing_alone(),
            is_on: true,
            since: at,
            created_at: at,
        }
    }

    pub fn project(&self) -> ProjectId {
        self.draft.task.project_id
    }

    pub fn changed(&self, draft: RoutineDraft, at: DateTime<Utc>) -> Self {
        let when = |draft: &RoutineDraft| (draft.days, draft.clock);
        let since = match when(&draft) == when(&self.draft) {
            true => self.since,
            false => at,
        };
        Self {
            draft: draft.standing_alone(),
            since,
            ..self.clone()
        }
    }

    pub fn turned(&self, is_on: bool, at: DateTime<Utc>) -> Self {
        Self {
            is_on,
            since: at,
            ..self.clone()
        }
    }

    pub fn dealt_with(&self, at: DateTime<Utc>) -> Self {
        Self {
            since: at,
            ..self.clone()
        }
    }

    pub fn next<Z: TimeZone>(&self, now: DateTime<Utc>, zone: &Z) -> Option<DateTime<Utc>> {
        let after = self.since.max(now);
        let RoutineDraft { days, clock, .. } = self.draft;
        days.next(clock, after, zone).filter(|_| self.is_on)
    }

    pub fn is_ahead_of_the_clock(&self, now: DateTime<Utc>) -> bool {
        self.is_on && self.since - now > CLOCK_WAS_PUT_BACK
    }

    fn missed_until<Z: TimeZone>(&self, now: DateTime<Utc>, zone: &Z) -> Vec<DateTime<Utc>> {
        let today = now.with_timezone(zone).date_naive();
        let since = self.since.with_timezone(zone).date_naive();
        let first = today.checked_sub_days(LONGEST_LOOK_BACK).unwrap_or(since);
        let days = since.max(first).iter_days().take_while(|day| *day <= today);
        let due = days.filter(|day| self.draft.days.holds(*day));
        due.filter_map(|day| told_on(day, self.draft.clock, zone))
            .filter(|at| *at > self.since && *at <= now)
            .collect()
    }

    pub fn called<Z: TimeZone>(
        &self,
        now: DateTime<Utc>,
        zone: &Z,
        still_goes: bool,
    ) -> Option<Due> {
        if !self.is_on || self.since >= now {
            return None;
        }
        let mut all = self.missed_until(now, zone);
        let last = all.pop()?;
        let mut called = Due::default();
        if now - last > STILL_IN_TIME {
            all.push(last);
        } else if still_goes {
            called.skipped.push((last, QueueReason::StillGoes(1)));
        } else {
            called.runs = Some(last);
        }
        if let Some(latest) = all.last() {
            let times = u32::try_from(all.len()).unwrap_or(u32::MAX);
            let missed = (*latest, QueueReason::Missed(times));
            called.skipped.insert(0, missed);
        }
        Some(called)
    }

    pub fn puts(
        &self,
        draft: QueueDraft,
        due: DateTime<Utc>,
        position: u32,
        at: DateTime<Utc>,
    ) -> QueuedTask {
        let routine = self.id;
        QueuedTask {
            call: Some(OnSchedule { routine, due }),
            ..QueuedTask::new(draft, position, at)
        }
    }

    pub fn skips(
        &self,
        why: QueueReason,
        due: DateTime<Utc>,
        position: u32,
        at: DateTime<Utc>,
    ) -> QueuedTask {
        QueuedTask {
            step: QueueStep::Skipped,
            reason: Some(why),
            ended_at: Some(due),
            ..self.puts(self.draft.task.clone(), due, position, at)
        }
    }
}

impl QueuedTask {
    pub fn is_called_by(&self, routine: RoutineId) -> bool {
        self.call.is_some_and(|call| call.routine == routine)
    }

    pub fn skipped_once_more(&self, why: &QueueReason, due: DateTime<Utc>) -> Option<Self> {
        let is_unseen = self.step == QueueStep::Skipped && self.seen_at.is_none();
        let reason = match (self.reason.as_ref().filter(|_| is_unseen)?, why) {
            (QueueReason::Missed(before), QueueReason::Missed(times)) => {
                QueueReason::Missed(before.saturating_add(*times))
            }
            (QueueReason::StillGoes(before), QueueReason::StillGoes(times)) => {
                QueueReason::StillGoes(before.saturating_add(*times))
            }
            _ => return None,
        };
        let call = self.call.map(|call| OnSchedule { due, ..call })?;
        Some(Self {
            reason: Some(reason),
            call: Some(call),
            ended_at: Some(due),
            ..self.clone()
        })
    }
}
