use chrono::{DateTime, Days, NaiveTime, TimeZone, Utc};

const BETWEEN: [char; 3] = [':', '.', ' '];
const LONGEST: usize = "02:00".len();

pub(super) fn may_be_a_clock(written: &str) -> bool {
    let is_of_a_clock = |it: char| it.is_ascii_digit() || BETWEEN.contains(&it);
    written.len() <= LONGEST && written.chars().all(is_of_a_clock)
}

pub(super) fn clock_in(written: &str) -> Option<NaiveTime> {
    let written = written.trim();
    let (hours, minutes) = match written.split_once(BETWEEN) {
        Some((hours, "")) => (hours, "0"),
        Some((hours, minutes)) => (hours, minutes),
        None if written.len() > 2 => written.split_at_checked(written.len() - 2)?,
        None => (written, "0"),
    };
    let is_a_number = |text: &str| !text.is_empty() && text.chars().all(|it| it.is_ascii_digit());
    if !is_a_number(hours) || !is_a_number(minutes) {
        return None;
    }
    NaiveTime::from_hms_opt(hours.parse().ok()?, minutes.parse().ok()?, 0)
}

pub(super) fn next<Z: TimeZone>(clock: NaiveTime, now: &DateTime<Z>) -> Option<DateTime<Utc>> {
    let today = now.date_naive();
    let at = |day: chrono::NaiveDate| {
        let zone = now.timezone();
        zone.from_local_datetime(&day.and_time(clock)).earliest()
    };
    let soon = at(today).filter(|at| at > now);
    let soon = soon.or_else(|| at(today.checked_add_days(Days::new(1))?));
    soon.map(|at| at.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    #[test]
    fn a_time_is_read_as_people_write_it() {
        for (written, hours, minutes) in [
            ("2", 2, 0),
            ("02:00", 2, 0),
            ("230", 2, 30),
            ("2:", 2, 0),
            ("2:30", 2, 30),
            ("2.30", 2, 30),
            ("1530", 15, 30),
            (" 23 ", 23, 0),
        ] {
            let clock = NaiveTime::from_hms_opt(hours, minutes, 0);
            assert_eq!(clock_in(written), clock, "{written}");
        }
        for odd in ["", "25", "2:75", "at two", "12345", ":30", "ю2"] {
            assert_eq!(clock_in(odd), None, "{odd}");
        }
    }

    #[test]
    fn a_field_of_a_clock_holds_a_clock_and_no_more() {
        for fits in ["", "2", "02:00", "2.30", "1530"] {
            assert!(may_be_a_clock(fits), "{fits}");
        }
        for odd in ["02:0099", "at two", "02:000", "ю2"] {
            assert!(!may_be_a_clock(odd), "{odd}");
        }
    }

    #[test]
    fn a_time_that_has_passed_is_of_tomorrow() {
        let zone = FixedOffset::east_opt(5 * 3600).unwrap();
        let now = zone.with_ymd_and_hms(2026, 12, 25, 23, 10, 0).unwrap();
        let told = |written: &str| {
            let at = next(clock_in(written).unwrap(), &now).unwrap();
            at.with_timezone(&zone).format("%d %H:%M").to_string()
        };
        assert_eq!(told("2"), "26 02:00");
        assert_eq!(told("23:30"), "25 23:30");
        assert_eq!(told("23:10"), "26 23:10");
    }
}
