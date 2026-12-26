use ade_words::{self as say, figures};
use chrono::{DateTime, Datelike, Local, TimeDelta, TimeZone, Utc};

enum Day {
    Today,
    Tomorrow,
    OnWeekday(usize),
    On(String),
}

fn clock_and_day<Z: TimeZone>(at: DateTime<Utc>, now: DateTime<Utc>, zone: &Z) -> (String, Day)
where
    Z::Offset: std::fmt::Display,
{
    let (at, today) = (at.with_timezone(zone), now.with_timezone(zone).date_naive());
    let day = match (at.date_naive() - today).num_days() {
        0 => Day::Today,
        1 => Day::Tomorrow,
        2..7 => Day::OnWeekday(at.weekday().num_days_from_monday() as usize),
        _ => Day::On(figures::day(at.month0() as usize, at.day())),
    };
    (at.format("%H:%M").to_string(), day)
}

pub fn until<Z: TimeZone>(at: DateTime<Utc>, now: DateTime<Utc>, zone: &Z) -> String
where
    Z::Offset: std::fmt::Display,
{
    match clock_and_day(at, now, zone) {
        (clock, Day::Today) => clock,
        (clock, Day::Tomorrow) => say::units::at_clock_tomorrow(clock),
        (clock, Day::OnWeekday(day)) => figures::on_weekday(&clock, day),
        (clock, Day::On(day)) => say::units::at_clock_on_day(clock, day),
    }
}

pub fn comes<Z: TimeZone>(at: DateTime<Utc>, now: DateTime<Utc>, zone: &Z) -> String
where
    Z::Offset: std::fmt::Display,
{
    match clock_and_day(at, now, zone) {
        (clock, Day::Today) => say::units::comes_at_clock(clock),
        (clock, Day::Tomorrow) => say::units::comes_tomorrow(clock),
        (clock, Day::OnWeekday(day)) => figures::comes_on_weekday(&clock, day),
        (clock, Day::On(day)) => say::units::comes_on_day(clock, day),
    }
}

pub fn reset_time(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    until(at, now, &Local)
}

pub fn comes_at(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    comes(at, now, &Local)
}

pub fn countdown(left: TimeDelta) -> String {
    figures::left(u64::try_from(left.num_seconds()).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn a_time_names_its_day_only_when_it_is_not_today() {
        let zone = FixedOffset::east_opt(5 * 3600).unwrap();
        let now = at("2026-12-23T13:10:00+05:00");
        for (reset, said) in [
            ("2026-12-23T15:45:00+05:00", "15:45"),
            ("2026-12-24T00:05:00+05:00", "00:05 tomorrow"),
            ("2026-12-28T00:00:00+05:00", "00:00 on Monday"),
            ("2027-01-02T15:00:00+05:00", "15:00 on Jan 2"),
        ] {
            assert_eq!(until(at(reset), now, &zone), said);
        }
    }

    #[test]
    fn what_is_left_is_told_in_whole_minutes_hours_and_days() {
        for (seconds, said) in [
            (0, "a minute"),
            (59, "a minute"),
            (61, "2 min"),
            (45 * 60, "45 min"),
            (59 * 60 + 30, "1 h"),
            (130 * 60, "2 h 10 min"),
            (24 * 3600, "1 day"),
            (30 * 3600, "1 day 6 h"),
            (4 * 86_400 + 600, "4 days"),
        ] {
            assert_eq!(countdown(TimeDelta::seconds(seconds)), said, "{seconds}");
        }
    }

    #[test]
    fn a_time_and_what_is_left_of_it_in_russian() {
        let _here = say::here(say::Tongue::Russian);
        let zone = FixedOffset::east_opt(5 * 3600).unwrap();
        let now = at("2026-12-23T13:10:00+05:00");
        for (reset, said) in [
            ("2026-12-23T15:45:00+05:00", "15:45"),
            ("2026-12-24T00:05:00+05:00", "00:05 завтра"),
            ("2026-12-28T00:00:00+05:00", "00:00 в понедельник"),
            ("2027-01-02T15:00:00+05:00", "15:00, 2\u{a0}янв"),
        ] {
            assert_eq!(until(at(reset), now, &zone), said);
        }
        for (reset, said) in [
            ("2026-12-23T15:45:00+05:00", "в 15:45"),
            ("2026-12-24T00:05:00+05:00", "завтра в 00:05"),
            ("2026-12-28T00:00:00+05:00", "в понедельник в 00:00"),
            ("2027-01-02T15:00:00+05:00", "2\u{a0}янв в 15:00"),
        ] {
            assert_eq!(comes(at(reset), now, &zone), said);
        }
        assert_eq!(countdown(TimeDelta::minutes(130)), "2\u{a0}ч 10\u{a0}мин");
        assert_eq!(countdown(TimeDelta::days(5)), "5\u{a0}дней");
    }
}
