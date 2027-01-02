use crate::{Month, Weekday, units};

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const TENTHS_SHOWN: u64 = 100;

const MONTHS: [Month; 12] = [
    Month::January,
    Month::February,
    Month::March,
    Month::April,
    Month::May,
    Month::June,
    Month::July,
    Month::August,
    Month::September,
    Month::October,
    Month::November,
    Month::December,
];

const WEEKDAYS: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

pub fn age(seconds: u64) -> String {
    match seconds {
        0..MINUTE => units::now().to_owned(),
        MINUTE..HOUR => units::minutes_ago(seconds / MINUTE),
        HOUR..DAY => units::hours_ago(seconds / HOUR),
        _ => units::days_ago(seconds / DAY),
    }
}

pub fn clock(seconds: u64) -> String {
    match seconds / MINUTE {
        0 => units::seconds(seconds),
        minutes => units::minutes_and_seconds(minutes, format!("{:02}", seconds % MINUTE)),
    }
}

pub fn moment(milliseconds: u64) -> String {
    let in_tenths = milliseconds.saturating_add(50) / 100;
    match in_tenths {
        0..TENTHS_SHOWN => units::seconds(tenths(in_tenths.max(1), false)),
        _ => clock(milliseconds / 1_000),
    }
}

pub fn length(seconds: u64) -> String {
    let (hours, minutes) = (seconds / HOUR, seconds / MINUTE % 60);
    match (hours, minutes, seconds % MINUTE) {
        (0, 0, seconds) => units::seconds(seconds),
        (0, minutes, 0) => units::minutes(minutes),
        (0, minutes, seconds) => units::minutes_and_seconds(minutes, seconds),
        (hours, 0, _) => units::hours(hours),
        (hours, minutes, _) => units::hours_and_minutes(hours, minutes),
    }
}

pub fn left(seconds: u64) -> String {
    let minutes = seconds.div_ceil(MINUTE);
    let hours = (minutes + 30) / 60;
    match minutes {
        0 | 1 => units::a_minute().to_owned(),
        2..60 => units::whole_minutes(minutes),
        60..1_440 => match minutes % 60 {
            0 => units::whole_hours(minutes / 60),
            rest => units::whole_hours_and_minutes(minutes / 60, rest),
        },
        _ if hours == 24 => units::whole_days(1),
        _ if hours < 48 => units::a_day_and_hours(hours - 24),
        _ => units::whole_days(usize::try_from((hours + 12) / 24).unwrap_or(usize::MAX)),
    }
}

fn tenths(tenths: u64, is_whole: bool) -> String {
    match is_whole || tenths >= TENTHS_SHOWN {
        true => (tenths / 10).to_string(),
        false => format!("{}{}{}", tenths / 10, units::decimal_point(), tenths % 10),
    }
}

pub fn money(dollars: f64) -> String {
    format!("{dollars:.2}").replace('.', units::decimal_point())
}

pub fn disk(bytes: u64) -> String {
    let of = |size: u64| tenths(bytes.saturating_mul(10) / size, false);
    match bytes {
        0..0x400 => units::bytes(bytes),
        0x400..0x10_0000 => units::kilobytes(of(0x400)),
        0x10_0000..0x4000_0000 => units::megabytes(of(0x10_0000)),
        _ => units::gigabytes(of(0x4000_0000)),
    }
}

pub fn between(low: u32, high: u32) -> String {
    match low == high {
        true => low.to_string(),
        false => format!("{low}–{high}"),
    }
}

pub fn grouped(count: usize) -> String {
    let figures = count.to_string();
    let between = match crate::tongue() {
        crate::Tongue::English => ',',
        crate::Tongue::Russian | crate::Tongue::Kazakh => '\u{a0}',
    };
    let mut told = String::new();
    for (at, figure) in figures.chars().enumerate() {
        if at > 0 && (figures.len() - at).is_multiple_of(3) {
            told.push(between);
        }
        told.push(figure);
    }
    told
}

pub fn tokens(count: u64) -> String {
    let of = |size: u64| {
        let in_tenths = count.saturating_mul(10) / size;
        tenths(in_tenths, in_tenths.is_multiple_of(10))
    };
    match count {
        0..1_000 => count.to_string(),
        1_000..1_000_000 => format!("{}k", of(1_000)),
        _ => format!("{}M", of(1_000_000)),
    }
}

pub fn month(from_january: usize) -> &'static str {
    let of = MONTHS.get(from_january).copied();
    of.map(units::month).unwrap_or_default()
}

pub fn day_in_full(from_january: usize, day: u32) -> String {
    let of = MONTHS.get(from_january).copied();
    of.map(|month| units::day_in_full(month, day))
        .unwrap_or_default()
}

pub fn day(from_january: usize, day: u32) -> String {
    units::day(day, month(from_january))
}

pub fn on_weekday(clock: &str, from_monday: usize) -> String {
    let day = WEEKDAYS.get(from_monday).copied();
    day.map(|day| units::at_clock_on_weekday(clock, day))
        .unwrap_or_default()
}

pub fn comes_on_weekday(clock: &str, from_monday: usize) -> String {
    let day = WEEKDAYS.get(from_monday).copied();
    day.map(|day| units::comes_on_weekday(clock, day))
        .unwrap_or_default()
}
