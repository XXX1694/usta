use chrono::{DateTime, Utc};

pub fn age(since: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let seconds = (now - since).num_seconds().max(0);
    match seconds {
        0..60 => "now".to_owned(),
        60..3_600 => format!("{}m", seconds / 60),
        3_600..86_400 => format!("{}h", seconds / 3_600),
        _ => format!("{}d", seconds / 86_400),
    }
}

pub fn counted(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

pub fn split_path(path: &str) -> (&str, &str) {
    match path.rfind('/') {
        Some(at) => path.split_at(at + 1),
        None => ("", path),
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn ages_are_short_and_never_negative() {
        let now = DateTime::from_timestamp(1_800_000_000, 0).unwrap_or_default();
        assert_eq!(age(now + TimeDelta::seconds(5), now), "now");
        assert_eq!(age(now - TimeDelta::seconds(59), now), "now");
        assert_eq!(age(now - TimeDelta::minutes(7), now), "7m");
        assert_eq!(age(now - TimeDelta::minutes(95), now), "1h");
        assert_eq!(age(now - TimeDelta::hours(49), now), "2d");
    }

    #[test]
    fn paths_split_into_directory_and_name() {
        assert_eq!(
            split_path("lib/auth/auth_bloc.dart"),
            ("lib/auth/", "auth_bloc.dart")
        );
        assert_eq!(split_path("pubspec.yaml"), ("", "pubspec.yaml"));
        assert_eq!(counted(1, "file"), "1 file");
        assert_eq!(counted(4, "file"), "4 files");
    }
}
