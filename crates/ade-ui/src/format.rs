use std::path::{Path, PathBuf};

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

pub fn disk(bytes: u64) -> String {
    const UNITS: [(u64, &str); 3] = [(1 << 30, "GB"), (1 << 20, "MB"), (1 << 10, "KB")];
    for (size, unit) in UNITS {
        if bytes >= size {
            let tenths = bytes.saturating_mul(10) / size;
            return if tenths >= 100 {
                format!("{} {unit}", tenths / 10)
            } else {
                format!("{}.{} {unit}", tenths / 10, tenths % 10)
            };
        }
    }
    format!("{bytes} B")
}

pub fn tokens(count: u64) -> String {
    const UNITS: [(u64, &str); 2] = [(1_000_000, "M"), (1_000, "k")];
    for (size, unit) in UNITS {
        if count >= size {
            let tenths = count.saturating_mul(10) / size;
            return if tenths >= 100 || tenths.is_multiple_of(10) {
                format!("{}{unit}", tenths / 10)
            } else {
                format!("{}.{}{unit}", tenths / 10, tenths % 10)
            };
        }
    }
    count.to_string()
}

pub fn is_web_address(address: &str) -> bool {
    ["http://", "https://"]
        .iter()
        .any(|scheme| address.len() > scheme.len() && address.starts_with(scheme))
}

pub fn home_path(path: &Path) -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    under_home(path, home.as_deref())
}

fn under_home(path: &Path, home: Option<&Path>) -> String {
    let inside = home
        .filter(|home| home.components().count() > 1)
        .and_then(|home| path.strip_prefix(home).ok());
    match inside {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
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

    #[test]
    fn a_path_under_the_home_folder_starts_with_a_tilde() {
        let home = Some(Path::new("/Users/dev"));
        let short = |path: &str| under_home(Path::new(path), home);
        assert_eq!(short("/Users/dev/work/app"), "~/work/app");
        assert_eq!(short("/Users/dev"), "~");
        assert_eq!(short("/Users/developer/app"), "/Users/developer/app");
        assert_eq!(under_home(Path::new("/srv/app"), None), "/srv/app");
        assert_eq!(under_home(Path::new("/srv"), Some(Path::new("/"))), "/srv");
    }

    #[test]
    fn token_counts_read_short() {
        assert_eq!(tokens(940), "940");
        assert_eq!(tokens(1_250), "1.2k");
        assert_eq!(tokens(14_300), "14k");
        assert_eq!(tokens(200_000), "200k");
        assert_eq!(tokens(1_000_000), "1M");
        assert_eq!(tokens(1_500_000), "1.5M");
    }

    #[test]
    fn only_http_and_https_count_as_web_addresses() {
        assert!(is_web_address("https://example.com"));
        assert!(is_web_address("http://localhost:3000/cart"));
        for other in [
            "file:///etc/hosts",
            "ssh://host",
            "javascript:alert(1)",
            "https://",
            "notes://open",
            "/usr/bin/open",
            "",
        ] {
            assert!(!is_web_address(other), "{other}");
        }
    }

    #[test]
    fn disk_sizes_are_short() {
        assert_eq!(disk(512), "512 B");
        assert_eq!(disk(1_536), "1.5 KB");
        assert_eq!(disk(340 * 1_048_576), "340 MB");
        assert_eq!(disk(1_288_490_189), "1.2 GB");
    }
}
