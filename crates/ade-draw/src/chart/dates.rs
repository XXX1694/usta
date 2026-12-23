use super::Tongue;

fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let within = year - era * 400;
    let shifted = (month + 9) % 12;
    let of_year = (153 * shifted + 2) / 5 + day - 1;
    era * 146_097 + within * 365 + within / 4 - within / 100 + of_year
}

fn day_of(text: &str) -> Option<i64> {
    let mut parts = text.trim().split('-');
    let year = parts.next().filter(|year| year.len() == 4)?.parse().ok()?;
    let month = parts
        .next()?
        .parse()
        .ok()
        .filter(|it| (1..=12).contains(it))?;
    let day = match parts.next() {
        Some(day) => day.parse().ok().filter(|it| (1..=31).contains(it))?,
        None => 1,
    };
    parts.next().is_none().then(|| days(year, month, day))
}

pub(super) fn places(labels: &[String]) -> Option<Vec<f64>> {
    let rising = |found: Vec<f64>| {
        let rises = found.windows(2).all(|pair| pair[0] < pair[1]);
        (found.len() > 1 && rises).then_some(found)
    };
    let as_days: Option<Vec<f64>> = labels
        .iter()
        .map(|label| day_of(label).map(|day| day as f64))
        .collect();
    let as_numbers = || {
        labels
            .iter()
            .map(|label| label.trim().parse::<f64>().ok().filter(|it| it.is_finite()))
            .collect::<Option<Vec<f64>>>()
    };
    as_days.or_else(as_numbers).and_then(rising)
}

fn month_of(label: &str) -> Option<usize> {
    label.get(5..7)?.parse::<usize>().ok()?.checked_sub(1)
}

pub(super) fn shortened(labels: &[String], tongue: Tongue) -> Vec<String> {
    let is_dated = |label: &String| day_of(label).is_some();
    if labels.len() < 2 || !labels.iter().all(is_dated) {
        return labels.to_vec();
    }
    let in_one_year = labels.iter().all(|label| label[..4] == labels[0][..4]);
    let told = |label: &String| {
        let month = tongue.month(month_of(label)?)?;
        let day = label
            .get(8..)
            .and_then(|day| day.parse::<u8>().ok())
            .map(|day| tongue.day(day, month));
        Some(match (day, in_one_year) {
            (Some(day), true) => day,
            (Some(day), false) => format!("{day} {}", &label[..4]),
            (None, true) => month.to_owned(),
            (None, false) => format!("{month} {}", &label[..4]),
        })
    };
    labels
        .iter()
        .map(|label| told(label).unwrap_or_else(|| label.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(labels: &[&str]) -> Vec<String> {
        labels.iter().map(|label| (*label).to_owned()).collect()
    }

    #[test]
    fn days_stand_apart_as_they_do_in_the_calendar() {
        let found = places(&owned(&["2026-02-27", "2026-03-01", "2026-12-22"])).unwrap();
        assert_eq!(found[1] - found[0], 2.0);
        assert_eq!(found[2] - found[1], 296.0);
        assert!(places(&owned(&["Mon", "Tue"])).is_none());
        assert!(places(&owned(&["2026-13-01", "2026-14-01"])).is_none());
    }

    #[test]
    fn a_day_is_told_as_people_say_it() {
        let days = owned(&["2026-12-01", "2026-12-22"]);
        assert_eq!(shortened(&days, Tongue::English), ["Dec 1", "Dec 22"]);
        assert_eq!(shortened(&days, Tongue::Russian), ["1 дек", "22 дек"]);
        let years = owned(&["2025-12-31", "2026-01-01"]);
        assert_eq!(
            shortened(&years, Tongue::English),
            ["Dec 31 2025", "Jan 1 2026"]
        );
        let months = owned(&["2026-11", "2026-12"]);
        assert_eq!(shortened(&months, Tongue::Russian), ["ноя", "дек"]);
        let words = owned(&["Mon", "2026-12-01"]);
        assert_eq!(shortened(&words, Tongue::English), words);
    }
}
