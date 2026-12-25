use chrono::offset::LocalResult;
use chrono::{
    DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc, Weekday,
};

use crate::ids::{ProjectId, RoutineId};
use crate::queue::{
    Called, DraftRefused, QueueDraft, QueueReason, QueueStep, Routine, RoutineDays, RoutineDraft,
    TaskAfter, TaskPlace,
};

#[derive(Clone, Copy)]
struct Harbour;

fn utc(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

impl Harbour {
    fn hours(hours: i32) -> FixedOffset {
        FixedOffset::east_opt(hours * 3600).unwrap()
    }
}

impl TimeZone for Harbour {
    type Offset = FixedOffset;

    fn from_offset(_: &FixedOffset) -> Self {
        Harbour
    }

    fn offset_from_local_date(&self, day: &NaiveDate) -> LocalResult<FixedOffset> {
        self.offset_from_local_datetime(&day.and_time(NaiveTime::MIN))
    }

    fn offset_from_local_datetime(&self, told: &NaiveDateTime) -> LocalResult<FixedOffset> {
        let is_so =
            |offset: &FixedOffset| self.offset_from_utc_datetime(&(*told - *offset)) == *offset;
        let both = [Self::hours(2), Self::hours(1)];
        let fits: Vec<FixedOffset> = both.into_iter().filter(is_so).collect();
        match fits[..] {
            [one] => LocalResult::Single(one),
            [first, second] => LocalResult::Ambiguous(first, second),
            _ => LocalResult::None,
        }
    }

    fn offset_from_utc_date(&self, day: &NaiveDate) -> FixedOffset {
        self.offset_from_utc_datetime(&day.and_time(NaiveTime::MIN))
    }

    fn offset_from_utc_datetime(&self, at: &NaiveDateTime) -> FixedOffset {
        let spring = utc("2027-03-28T01:00:00Z").naive_utc();
        let autumn = utc("2027-10-31T01:00:00Z").naive_utc();
        Self::hours(1 + i32::from(*at >= spring && *at < autumn))
    }
}

fn draft(days: RoutineDays, (hours, minutes): (u32, u32)) -> RoutineDraft {
    RoutineDraft {
        task: QueueDraft::new(ProjectId::new(), "Check the dependencies"),
        days,
        clock: NaiveTime::from_hms_opt(hours, minutes, 0).unwrap(),
    }
}

fn routine(days: RoutineDays, clock: (u32, u32), since: &str) -> Routine {
    Routine::new(RoutineId::new(), draft(days, clock), utc(since))
}

#[test]
fn the_next_run_is_on_a_day_of_the_routine_and_never_now() {
    let weekdays = draft(RoutineDays::Weekdays, (9, 0));
    let next = |draft: &RoutineDraft, now: &str| {
        let next = draft.days.next(draft.clock, utc(now), &Harbour);
        next.unwrap()
    };
    for (now, at) in [
        ("2027-01-08T07:59:59Z", "2027-01-08T08:00:00Z"),
        ("2027-01-08T08:00:00Z", "2027-01-11T08:00:00Z"),
        ("2027-01-09T12:00:00Z", "2027-01-11T08:00:00Z"),
    ] {
        assert_eq!(next(&weekdays, now), utc(at), "{now}");
    }
    let every = draft(RoutineDays::Every, (9, 0));
    let mondays = draft(RoutineDays::On(Weekday::Mon), (9, 0));
    let monday = "2027-01-11T08:00:00Z";
    assert_eq!(next(&every, monday), utc("2027-01-12T08:00:00Z"));
    assert_eq!(next(&mondays, monday), utc("2027-01-18T08:00:00Z"));
}

#[test]
fn a_change_of_the_clocks_neither_loses_a_run_nor_doubles_it() {
    let half_past_two = routine(RoutineDays::Every, (2, 30), "2027-03-27T12:00:00Z");
    let spring = half_past_two.next(half_past_two.since, &Harbour);
    assert_eq!(spring, Some(utc("2027-03-28T01:30:00Z")), "at 03:30");
    let before = half_past_two.dealt_with(utc("2027-10-30T12:00:00Z"));
    let first = before.next(before.since, &Harbour).unwrap();
    assert_eq!(first, utc("2027-10-31T00:30:00Z"), "the first 02:30");
    let after = before.dealt_with(first);
    let second = first + TimeDelta::hours(1);
    assert_eq!(after.called(second, &Harbour, false), None);
    let next = after.next(second, &Harbour);
    assert_eq!(next, Some(utc("2027-11-01T01:30:00Z")));
}

#[test]
fn what_the_mac_slept_through_is_told_once_and_not_caught_up_with() {
    let every = routine(RoutineDays::Every, (9, 0), "2027-01-04T09:00:00Z");
    let called = |now: &str| every.called(utc(now), &Harbour, false);
    assert_eq!(called("2027-01-05T07:59:00Z"), None, "not yet");
    let in_time = Called {
        runs: Some(utc("2027-01-05T08:00:00Z")),
        skipped: Vec::new(),
    };
    for now in ["2027-01-05T08:00:01Z", "2027-01-05T08:59:00Z"] {
        assert_eq!(called(now), Some(in_time.clone()), "{now}");
    }
    let last = utc("2027-01-11T08:00:00Z");
    let slept = Called {
        runs: None,
        skipped: vec![(last, QueueReason::Missed(7))],
    };
    assert_eq!(called("2027-01-11T12:00:00Z"), Some(slept));
    let woke_in_time = Called {
        runs: Some(last),
        skipped: vec![(utc("2027-01-10T08:00:00Z"), QueueReason::Missed(6))],
    };
    assert_eq!(called("2027-01-11T08:20:00Z"), Some(woke_in_time));
}

#[test]
fn a_run_never_begins_over_the_one_before_it() {
    let every = routine(RoutineDays::Every, (9, 0), "2027-01-04T09:00:00Z");
    let at = utc("2027-01-05T08:00:00Z");
    let called = every.called(at, &Harbour, true).unwrap();
    assert_eq!(called.runs, None);
    assert_eq!(called.skipped, [(at, QueueReason::StillGoes(1))]);
}

#[test]
fn a_routine_that_is_off_calls_nobody_and_owes_nothing_later() {
    let every = routine(RoutineDays::Every, (9, 0), "2027-01-04T09:00:00Z");
    let off = every.turned(false, utc("2027-01-04T10:00:00Z"));
    let week_later = utc("2027-01-11T08:00:10Z");
    assert_eq!(off.called(week_later, &Harbour, false), None);
    assert_eq!(off.next(week_later, &Harbour), None);
    let on = off.turned(true, week_later);
    assert_eq!(on.called(week_later, &Harbour, false), None);
    assert_eq!(
        on.next(week_later, &Harbour),
        Some(utc("2027-01-12T08:00:00Z"))
    );
}

#[test]
fn a_new_time_does_not_call_for_what_has_passed_and_new_words_change_no_time() {
    let since = utc("2027-01-04T09:00:00Z");
    let every = routine(RoutineDays::Every, (9, 0), "2027-01-04T09:00:00Z");
    let later = since + TimeDelta::hours(5);
    let mut words = every.draft.clone();
    words.task.text = "Check the licences".to_owned();
    assert_eq!(every.changed(words, later).since, since);
    let mut time = every.draft.clone();
    time.clock = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
    let changed = every.changed(time, later);
    assert_eq!(changed.since, later);
    assert_eq!(changed.called(later, &Harbour, false), None);
}

#[test]
fn a_clock_that_was_wrong_for_a_while_does_not_silence_it_for_a_year() {
    let every = routine(RoutineDays::Every, (9, 0), "2028-01-04T09:00:00Z");
    let now = utc("2027-01-04T09:00:00Z");
    assert!(every.is_ahead_of_the_clock(now));
    assert!(!every.dealt_with(now).is_ahead_of_the_clock(now));
    let an_hour = every.dealt_with(now + TimeDelta::hours(1));
    assert!(!an_hour.is_ahead_of_the_clock(now), "nothing runs twice");
}

#[test]
fn every_run_is_a_task_of_its_own_in_a_new_worktree() {
    let mut chained = draft(RoutineDays::Every, (9, 0));
    chained.task.place = TaskPlace::Main;
    chained.task.after = TaskAfter::Time(utc("2027-01-04T09:00:00Z"));
    let now = utc("2027-01-05T08:00:00Z");
    let routine = Routine::new(RoutineId::new(), chained, now);
    let task = &routine.draft.task;
    assert_eq!(
        (task.place, task.after),
        (TaskPlace::NewCopy, TaskAfter::Now)
    );
    let run = routine.puts(task.clone(), now, 3, now);
    assert_eq!((run.step, run.position), (QueueStep::Waiting, 3));
    assert_eq!(run.text, "Check the dependencies");
    assert!(run.is_called_by(routine.id));
    let mut stopped = run.clone();
    stopped.step = QueueStep::Stopped;
    let again = stopped.once_more(4, now).unwrap();
    assert!(again.is_called_by(routine.id), "it holds its schedule");
    let mut empty = routine.draft.clone();
    empty.task.text = " \n".to_owned();
    assert_eq!(empty.fits(), Err(DraftRefused::Empty));
}

#[test]
fn what_was_missed_again_is_added_to_what_nobody_saw_yet() {
    let routine = routine(RoutineDays::Every, (9, 0), "2027-01-04T09:00:00Z");
    let (first, second) = (utc("2027-01-05T08:00:00Z"), utc("2027-01-07T08:00:00Z"));
    let mut told = routine.skips(QueueReason::Missed(1), first, 0, first);
    assert_eq!(
        (told.step, told.ended_at),
        (QueueStep::Skipped, Some(first))
    );
    let both = told
        .skipped_once_more(&QueueReason::Missed(2), second)
        .unwrap();
    assert_eq!(both.reason, Some(QueueReason::Missed(3)));
    assert_eq!((both.id, both.ended_at), (told.id, Some(second)));
    let other = told.skipped_once_more(&QueueReason::StillGoes(1), second);
    assert_eq!(other, None, "another reason is another line");
    told.seen_at = Some(second);
    let seen = told.skipped_once_more(&QueueReason::Missed(1), second);
    assert_eq!(seen, None, "what was seen stays as it was");
}

#[test]
fn however_the_mac_sleeps_every_hour_is_run_or_told_and_never_both() {
    let mut seed: u64 = 7;
    let mut below = |most: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % most
    };
    for days in RoutineDays::ALL {
        let began = utc("2027-01-01T00:00:00Z");
        let mut routine = Routine::new(RoutineId::new(), draft(days, (2, 30)), began);
        let (mut now, mut runs, mut told) = (began, 0_u32, 0_u32);
        while now < utc("2028-01-01T00:00:00Z") {
            now += TimeDelta::minutes(i64::try_from(1 + below(3 * 24 * 60)).unwrap());
            let still_goes = below(4) == 0;
            let Some(called) = routine.called(now, &Harbour, still_goes) else {
                continue;
            };
            runs += u32::from(called.runs.is_some());
            for (at, why) in called.skipped {
                assert!(at <= now && at > routine.since, "{at}");
                match why {
                    QueueReason::Missed(times) | QueueReason::StillGoes(times) => told += times,
                    other => panic!("{other:?}"),
                }
            }
            routine = routine.dealt_with(now);
        }
        let whole = Routine::new(RoutineId::new(), draft(days, (2, 30)), began);
        let all = whole.called(now, &Harbour, true).unwrap().skipped;
        let all: u32 = all
            .iter()
            .map(|(_, why)| match why {
                QueueReason::Missed(times) | QueueReason::StillGoes(times) => *times,
                _ => 0,
            })
            .sum();
        assert_eq!(runs + told, all, "{days:?}");
    }
}
