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

pub(super) fn shortened(labels: &[String]) -> Vec<String> {
    let year = |label: &String| day_of(label).map(|_| label[..4].to_owned());
    let first = labels.first().and_then(year);
    let same = first.is_some()
        && labels.len() > 1
        && labels
            .iter()
            .all(|label| label.len() > 7 && year(label) == first);
    if !same {
        return labels.to_vec();
    }
    labels.iter().map(|label| label[5..].to_owned()).collect()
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
    fn one_year_is_not_repeated_under_every_day() {
        let days = owned(&["2026-12-01", "2026-12-02"]);
        assert_eq!(shortened(&days), ["12-01", "12-02"]);
        let years = owned(&["2025-12-31", "2026-01-01"]);
        assert_eq!(shortened(&years), years);
        let months = owned(&["2026-11", "2026-12"]);
        assert_eq!(shortened(&months), months);
    }
}
