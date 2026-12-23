use chrono::{DateTime, Datelike, Days, Month, NaiveDate, NaiveTime, TimeZone, Utc, Weekday};

const RESETS: [&str; 2] = ["resets on ", "resets "];
const SEPARATORS: [&str; 4] = [" · ", " ∙ ", "\n", ";"];
const DAYS_AHEAD: u64 = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Told {
    weekday: Option<Weekday>,
    date: Option<(u32, u32)>,
    time: Option<NaiveTime>,
    in_utc: bool,
}

pub(crate) fn told_reset<Z: TimeZone>(
    text: &str,
    now: DateTime<Utc>,
    zone: &Z,
    zone_name: Option<&str>,
) -> Option<DateTime<Utc>> {
    let told = RESETS.iter().find_map(|word| {
        let (_, after) = text.split_once(word)?;
        let end = SEPARATORS
            .iter()
            .filter_map(|separator| after.find(separator))
            .min()
            .unwrap_or(after.len());
        read(&after[..end], zone_name)
    })?;
    match told.time {
        Some(time) if told.in_utc => next(told, time, now, &Utc),
        Some(time) => next(told, time, now, zone),
        None => next(told, NaiveTime::MIN, now, &Utc).filter(|_| told.date.is_some()),
    }
}

fn read(words: &str, zone_name: Option<&str>) -> Option<Told> {
    let mut told = Told::default();
    let mut month = None;
    for word in words.split_whitespace() {
        if let Some(place) = word.strip_prefix('(') {
            let place = place.trim_end_matches([')', '.']);
            if place == "UTC" {
                told.in_utc = true;
            } else if Some(place) != zone_name {
                return None;
            }
            break;
        }
        let word = word.trim_matches([',', '.', ')']);
        if word == "at" || word.is_empty() {
            continue;
        } else if word == "UTC" {
            told.in_utc = true;
        } else if let Some(known) = month.take() {
            told.date = Some((known, word.parse().ok()?));
        } else if let Some(time) = clock(word) {
            told.time = Some(time);
        } else if let Ok(weekday) = word.parse::<Weekday>() {
            told.weekday = Some(weekday);
        } else if let Ok(named) = word.parse::<Month>() {
            month = Some(named.number_from_month());
        } else {
            return None;
        }
    }
    (told.time.is_some() || told.date.is_some()).then_some(told)
}

fn clock(word: &str) -> Option<NaiveTime> {
    let word = word.to_ascii_lowercase();
    let (digits, half) = if let Some(digits) = word.strip_suffix("am") {
        (digits, Some(0))
    } else if let Some(digits) = word.strip_suffix("pm") {
        (digits, Some(12))
    } else {
        (word.as_str(), None)
    };
    let (hour, minute) = match digits.split_once(':') {
        Some((hour, minute)) => (hour, minute.parse().ok()?),
        None => (half.map(|_| digits)?, 0),
    };
    let hour: u32 = hour.parse().ok()?;
    let hour = match half {
        Some(_) if !(1..=12).contains(&hour) => return None,
        Some(half) => hour % 12 + half,
        None => hour,
    };
    NaiveTime::from_hms_opt(hour, minute, 0)
}

fn next<Z: TimeZone>(
    told: Told,
    time: NaiveTime,
    now: DateTime<Utc>,
    zone: &Z,
) -> Option<DateTime<Utc>> {
    let today = now.with_timezone(zone).date_naive();
    let on = |day: NaiveDate| {
        zone.from_local_datetime(&day.and_time(time))
            .earliest()
            .map(|at| at.with_timezone(&Utc))
            .filter(|at| *at > now)
    };
    if let Some((month, day)) = told.date {
        return [today.year(), today.year() + 1]
            .into_iter()
            .filter_map(|year| NaiveDate::from_ymd_opt(year, month, day))
            .find_map(on);
    }
    (0..=DAYS_AHEAD)
        .filter_map(|ahead| today.checked_add_days(Days::new(ahead)))
        .filter(|day| told.weekday.is_none_or(|weekday| day.weekday() == weekday))
        .find_map(on)
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn almaty() -> FixedOffset {
        FixedOffset::east_opt(5 * 3600).unwrap()
    }

    fn at(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&Utc)
    }

    fn told(text: &str) -> Option<DateTime<Utc>> {
        let now = at("2026-12-23T13:10:00+05:00");
        told_reset(text, now, &almaty(), Some("Asia/Almaty"))
    }

    #[test]
    fn a_time_of_day_is_its_next_coming() {
        let session = "You've hit your session limit · resets 3:45pm";
        assert_eq!(told(session), Some(at("2026-12-23T15:45:00+05:00")));
        let passed = "You've hit your session limit · resets 9am";
        assert_eq!(told(passed), Some(at("2026-12-24T09:00:00+05:00")));
        let midnight = "resets 12:05am · /usage-credits to continue now";
        assert_eq!(told(midnight), Some(at("2026-12-24T00:05:00+05:00")));
        assert_eq!(
            told("resets 15:45"),
            Some(at("2026-12-23T15:45:00+05:00")),
            "a clock of 24 hours"
        );
    }

    #[test]
    fn a_day_is_the_next_one_with_that_name_or_number() {
        let weekly = "You've hit your weekly limit · resets Mon 12:00am";
        assert_eq!(told(weekly), Some(at("2026-12-28T00:00:00+05:00")));
        let same_day = "resets Wed 9:00am";
        assert_eq!(told(same_day), Some(at("2026-12-30T09:00:00+05:00")));
        assert_eq!(
            told("resets Jan 2 at 3pm (Asia/Almaty)"),
            Some(at("2027-01-02T15:00:00+05:00"))
        );
    }

    #[test]
    fn a_gateway_counts_in_utc() {
        let gateway = "spend limit reached · resets Jan 1";
        assert_eq!(told(gateway), Some(at("2027-01-01T00:00:00Z")));
        let group = "try again after it resets on January 1 at 00:00 UTC.";
        assert_eq!(told(group), Some(at("2027-01-01T00:00:00Z")));
    }

    #[test]
    fn a_time_that_was_not_told_is_not_made_up() {
        for text in [
            "You've hit your session limit",
            "You've hit your session limit · resets soon",
            "resets 3:45pm (America/New_York)",
            "resets 25:99",
            "resets 14pm",
            "resets Mon",
            "resets Feb 31",
        ] {
            assert_eq!(told(text), None, "{text}");
        }
    }
}
