use ade_git::{Commit, Distance, History, Name, NameKind, Standing};
use chrono::{DateTime, Datelike, Local, Utc};

use crate::format::age;

pub(super) const NO_GIT: &str = "No git in this folder";
pub(super) const SET_UP: &str = "Set up git";
pub(super) const NO_COMMITS: &str = "No commits yet";
pub(super) const READING: &str = "Reading the history…";
pub(super) const NO_PROJECT: &str = "No project open";
pub(super) const NOT_PUSHED: &str = "Not pushed yet";
pub(super) const ON_THE_SERVER: &str = "Only on the server";
pub(super) const HERE: &str = "You are here";
pub(super) const OLDER: &str = "Older commits are not on this Mac";
const FEW_DAYS: i64 = 14;
const PREFIX: usize = 32;

pub(super) fn when(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    if (now - at).num_days() < FEW_DAYS {
        return age(at, now);
    }
    let (day, today) = (at.with_timezone(&Local), now.with_timezone(&Local));
    let form = match day.year() == today.year() {
        true => "%-d %b",
        false => "%b %Y",
    };
    day.format(form).to_string()
}

pub(super) fn on_the_day(at: DateTime<Utc>) -> String {
    let day = at.with_timezone(&Local);
    day.format("%-d %b %Y, %H:%M").to_string()
}

pub(super) fn prefix(subject: &str) -> usize {
    let Some((kind, _)) = subject.split_once(": ") else {
        return 0;
    };
    let word = kind.split('(').next().unwrap_or(kind).trim_end_matches('!');
    let is_kind = !word.is_empty()
        && kind.len() <= PREFIX
        && word.bytes().all(|letter| letter.is_ascii_lowercase())
        && kind.matches('(').count() == kind.matches(')').count();
    if is_kind { kind.len() + 1 } else { 0 }
}

pub(super) fn shown_names(names: &[Name]) -> Vec<&Name> {
    let is_local = |text: &str| {
        names
            .iter()
            .any(|name| name.kind == NameKind::Branch && text.ends_with(&format!("/{}", name.text)))
    };
    let mut shown: Vec<&Name> = names
        .iter()
        .filter(|name| name.kind != NameKind::Server || !is_local(&name.text))
        .collect();
    shown.sort_by_key(|name| (!name.here, name.folder.is_none(), name.kind));
    shown
}

pub(super) fn standing(standing: Standing) -> Option<&'static str> {
    match standing {
        Standing::Shared => None,
        Standing::OnlyHere => Some(NOT_PUSHED),
        Standing::OnlyThere => Some(ON_THE_SERVER),
    }
}

pub(super) fn distance(distance: Distance) -> Option<String> {
    let part = |sign: &str, count: u32| (count > 0).then(|| format!("{sign}{count}"));
    let parts = [part("↑", distance.ahead), part("↓", distance.behind)];
    let told: Vec<String> = parts.into_iter().flatten().collect();
    (!told.is_empty()).then(|| told.join(" "))
}

pub(super) fn distance_told(distance: Distance) -> String {
    let part = |count: u32, what: &str| (count > 0).then(|| format!("{count} {what}"));
    [
        part(distance.ahead, "to push"),
        part(distance.behind, "to get from the server"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
}

pub(super) fn told(history: &History, at: usize, commit: &Commit) -> String {
    let mut lines = vec![
        commit.subject.to_string(),
        format!("{}, {}", commit.author, on_the_day(commit.at())),
    ];
    let names: Vec<&str> = shown_names(history.names(at))
        .iter()
        .map(|name| name.text.as_str())
        .collect();
    if !names.is_empty() {
        lines.push(names.join(", "));
    }
    if history.head() == Some(commit.id) {
        lines.push(HERE.to_owned());
    }
    lines.extend(standing(history.standing(at)).map(str::to_owned));
    if history.is_shallow() && commit.parents.is_empty() {
        lines.push(OLDER.to_owned());
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn the_kind_of_a_commit_steps_back_and_a_sentence_does_not() {
        assert_eq!(prefix("feat(ui): a tree"), "feat(ui):".len());
        assert_eq!(prefix("fix!: a tree"), "fix!:".len());
        for sentence in ["Merge branch 'a': b", "a tree", "Note: x", "", "feat(ui: x"] {
            assert_eq!(prefix(sentence), 0, "{sentence}");
        }
    }

    #[test]
    fn old_commits_are_dated_and_new_ones_have_an_age() {
        let now = DateTime::from_timestamp(1_798_000_000, 0).unwrap_or_default();
        assert_eq!(when(now - TimeDelta::hours(3), now), "3h");
        assert_eq!(when(now - TimeDelta::days(13), now), "13d");
        let year = when(now - TimeDelta::days(500), now);
        assert!(year.ends_with(|letter: char| letter.is_ascii_digit()) && year.contains(' '));
    }

    #[test]
    fn what_waits_is_told_only_when_something_does() {
        let some = Distance {
            ahead: 3,
            behind: 1,
        };
        assert_eq!(distance(some).as_deref(), Some("↑3 ↓1"));
        assert_eq!(distance_told(some), "3 to push, 1 to get from the server");
        assert_eq!(distance(Distance::default()), None);
    }
}
