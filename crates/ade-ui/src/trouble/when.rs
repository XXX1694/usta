use chrono::{DateTime, Datelike, Local, TimeDelta, TimeZone, Utc};

const DAY: i64 = 24 * 60;

pub fn until<Z: TimeZone>(at: DateTime<Utc>, now: DateTime<Utc>, zone: &Z) -> String
where
    Z::Offset: std::fmt::Display,
{
    let (at, today) = (at.with_timezone(zone), now.with_timezone(zone).date_naive());
    let clock = at.format("%H:%M");
    match (at.date_naive() - today).num_days() {
        0 => clock.to_string(),
        1 => format!("{clock} tomorrow"),
        2..7 => format!("{clock} on {}", at.format("%A")),
        _ => format!("{clock} on {} {}", at.format("%b"), at.day()),
    }
}

pub fn reset_time(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    until(at, now, &Local)
}

pub fn countdown(left: TimeDelta) -> String {
    let minutes = (left.num_seconds().max(0) + 59) / 60;
    match minutes {
        0 | 1 => "a minute".to_owned(),
        2..60 => format!("{minutes} min"),
        60..DAY => match minutes % 60 {
            0 => format!("{} h", minutes / 60),
            rest => format!("{} h {rest} min", minutes / 60),
        },
        _ => match (minutes + 30) / 60 {
            hours if hours < 48 => format!("1 day {} h", hours - 24)
                .replace(" 0 h", "")
                .trim_end()
                .to_owned(),
            hours => format!("{} days", (hours + 12) / 24),
        },
    }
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
}
