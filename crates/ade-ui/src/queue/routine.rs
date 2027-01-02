use ade_core::{Routine, RoutineDays, title_of};
use ade_words as say;
use chrono::{DateTime, Local, Utc, Weekday};

use crate::trouble::comes_at;

pub fn on_which_days(days: RoutineDays) -> &'static str {
    match days {
        RoutineDays::Weekdays => say::queue::on_weekdays(),
        RoutineDays::Every => say::queue::every_day(),
        RoutineDays::On(day) => match day {
            Weekday::Mon => say::queue::on_mondays(),
            Weekday::Tue => say::queue::on_tuesdays(),
            Weekday::Wed => say::queue::on_wednesdays(),
            Weekday::Thu => say::queue::on_thursdays(),
            Weekday::Fri => say::queue::on_fridays(),
            Weekday::Sat => say::queue::on_saturdays(),
            Weekday::Sun => say::queue::on_sundays(),
        },
    }
}

fn how_often(days: RoutineDays) -> &'static str {
    match days {
        RoutineDays::On(_) => say::queue::every_week(),
        often => on_which_days(often),
    }
}

pub fn name(routine: &Routine) -> String {
    let text = &routine.draft.task.text;
    title_of(text).unwrap_or_else(|| text.trim().to_owned())
}

pub fn when(routine: &Routine, now: DateTime<Utc>) -> String {
    let days = routine.draft.days;
    match routine.next(now, &Local) {
        Some(next) => say::queue::next_time(comes_at(next, now), how_often(days)),
        None => {
            let clock = routine.draft.clock.format("%H:%M");
            say::queue::turned_off(on_which_days(days), clock)
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{ProjectId, QueueDraft, RoutineDraft, RoutineId, time};
    use ade_words::{Tongue, said_in};
    use chrono::{Datelike, NaiveTime, TimeDelta, TimeZone};

    use super::*;

    fn at_nine(days: RoutineDays, now: DateTime<Utc>) -> Routine {
        let draft = RoutineDraft {
            task: QueueDraft::new(ProjectId::new(), "Check the dependencies\nand licences"),
            days,
            clock: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        };
        Routine::new(RoutineId::new(), draft, now)
    }

    fn noon_on(day: u32) -> DateTime<Utc> {
        let noon = Local.with_ymd_and_hms(2026, 12, day, 12, 0, 0);
        noon.earliest().unwrap().with_timezone(&Utc)
    }

    #[test]
    fn a_schedule_says_its_next_run_and_how_often_it_comes() {
        let friday = noon_on(25);
        for (days, english, russian) in [
            (
                RoutineDays::Every,
                "09:00 tomorrow, every\u{a0}day",
                "завтра в 09:00, каждый\u{a0}день",
            ),
            (
                RoutineDays::Weekdays,
                "09:00 on Monday, on\u{a0}weekdays",
                "в понедельник в 09:00, по\u{a0}будням",
            ),
            (
                RoutineDays::On(Weekday::Wed),
                "09:00 on Wednesday, every\u{a0}week",
                "в среду в 09:00, каждую\u{a0}неделю",
            ),
        ] {
            let routine = at_nine(days, friday);
            let told = |tongue| said_in(tongue, || when(&routine, friday));
            assert_eq!(told(Tongue::English), english);
            assert_eq!(told(Tongue::Russian), russian);
        }
    }

    #[test]
    fn a_schedule_that_is_off_says_so_and_what_it_was() {
        let now = noon_on(25);
        let off = at_nine(RoutineDays::On(Weekday::Mon), now).turned(false, now);
        let told = |tongue| said_in(tongue, || when(&off, now));
        assert_eq!(told(Tongue::English), "off, on\u{a0}Mondays at\u{a0}09:00");
        assert_eq!(
            told(Tongue::Russian),
            "выключено, по\u{a0}понедельникам в\u{a0}09:00"
        );
        assert_eq!(name(&off), "Check the dependencies");
    }

    #[test]
    fn every_choice_of_days_has_its_own_words() {
        let now = time::now();
        assert!(now.year() > 2000);
        for tongue in [Tongue::English, Tongue::Russian] {
            let all = RoutineDays::ALL.map(|days| said_in(tongue, || on_which_days(days)));
            let own: std::collections::BTreeSet<&str> = all.into_iter().collect();
            assert_eq!(own.len(), RoutineDays::ALL.len(), "{tongue:?}");
        }
        let week = at_nine(RoutineDays::On(Weekday::Fri), noon_on(25));
        let next = week.next(noon_on(25), &Local).unwrap();
        assert!(next - noon_on(25) > TimeDelta::days(6));
    }
}
