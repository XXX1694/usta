use chrono::{DateTime, Days, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc};

pub const DEEP_HOUR: u32 = 3;
pub const LASTS: TimeDelta = TimeDelta::hours(4);

pub fn deep_hours_after<Z: TimeZone>(at: DateTime<Utc>, zone: &Z) -> [NaiveDateTime; 2] {
    let deep = NaiveTime::from_hms_opt(DEEP_HOUR, 0, 0).unwrap_or_default();
    let day = at.with_timezone(zone).date_naive();
    [day, day + Days::new(1)].map(|day| day.and_time(deep))
}

pub fn is_deep<Z: TimeZone>(at: DateTime<Utc>, zone: &Z) -> bool {
    let here = at.with_timezone(zone).naive_local();
    let is_near = |deep: &NaiveDateTime| (*deep - LASTS..*deep + LASTS).contains(&here);
    deep_hours_after(at, zone).iter().any(is_near)
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn at(hour: u32, minute: u32, zone: &FixedOffset) -> DateTime<Utc> {
        let here = zone.with_ymd_and_hms(2026, 6, 10, hour, minute, 0);
        here.unwrap().with_timezone(&Utc)
    }

    #[test]
    fn the_night_is_four_hours_on_each_side_of_the_deep_hour() {
        for east in [-8, 0, 5] {
            let zone = FixedOffset::east_opt(east * 3_600).unwrap();
            for (hour, minute) in [(23, 0), (23, 30), (0, 0), (3, 0), (6, 59)] {
                assert!(is_deep(at(hour, minute, &zone), &zone), "{hour}:{minute}");
            }
            for (hour, minute) in [(7, 0), (9, 0), (15, 24), (22, 59)] {
                assert!(!is_deep(at(hour, minute, &zone), &zone), "{hour}:{minute}");
            }
        }
    }
}
