use std::borrow::Cow;

use ade_git::{Commit, Distance, End, History, Name, NameKind, Standing};
use chrono::{DateTime, Datelike, Local, TimeDelta, Utc};

use super::look::Look;
use super::server::Server;
use crate::format::{age, home_path};

pub(super) const NO_GIT: &str = "No git in this folder";
pub(super) const SET_UP: &str = "Set up git";
pub(super) const NO_COMMITS: &str = "No commits yet";
pub(super) const READING: &str = "Reading the history…";
pub(super) const NO_PROJECT: &str = "No project open";
const HERE: &str = "You are here";
const AT_WORK: &str = "An agent works on this branch";
const WORKTREE: &str = "slot-";
const ORIGIN: &str = "origin/";
const PACKED: &str = "Several lines run together here";
const OLDER: &str = "Older commits are not on this Mac";
const TOO_LONG: &str = "Older commits are not shown";
const BROKEN: &str = "An older commit cannot be read";
const UNBORN: &str = "No commit on this branch yet";
const FEW_DAYS: i64 = 14;
const JUST_NOW: TimeDelta = TimeDelta::minutes(5);
const THIS_HOUR: TimeDelta = TimeDelta::hours(1);
const NOW: &str = "now";
const HOUR: &str = "this hour";
const PREFIX: usize = 32;
const MERGE: &str = "merge";
const INTO: &str = " into ";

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

pub(super) fn begins_a_time(history: &History, at: usize, now: DateTime<Utc>) -> bool {
    let time_of = |at: usize| {
        let past = now - history.commit(at)?.at();
        Some(if past < JUST_NOW {
            NOW.to_owned()
        } else if past < THIS_HOUR {
            HOUR.to_owned()
        } else {
            when(now - past, now)
        })
    };
    let before = at.checked_sub(1).and_then(time_of);
    before != time_of(at)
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

fn quoted(text: &str) -> Vec<&str> {
    let named = text.split("' into ").next().unwrap_or(text);
    named.split('\'').skip(1).step_by(2).collect()
}

fn merged(subject: &str) -> Option<String> {
    let kind = prefix(subject);
    if subject.starts_with(MERGE) && kind > 0 {
        let what = subject[kind..].trim_start();
        let into = what.rsplit_once(INTO);
        let into = into.filter(|(_, branch)| !branch.contains(' '));
        let what = into.map_or(what, |(what, _)| what);
        return Some(format!("Merge {what}"));
    }
    let (kind, rest) = subject.strip_prefix("Merge ")?.split_once(' ')?;
    let names = match kind {
        "branch" | "branches" | "tag" | "commit" => quoted(rest).join(" and "),
        "remote-tracking" => {
            let names = quoted(rest).into_iter();
            let own = names.map(|name| name.split_once('/').map_or(name, |(_, own)| own));
            own.collect::<Vec<_>>().join(" and ")
        }
        "pull" => rest.split_once(" from ")?.1.split_once('/')?.1.to_owned(),
        _ => return None,
    };
    (!names.is_empty()).then(|| format!("Merge {names}"))
}

pub(super) fn shown(subject: &str, roomy: bool) -> (usize, Cow<'_, str>) {
    if let Some(merged) = merged(subject) {
        return (0, merged.into());
    }
    let kind = prefix(subject);
    if roomy {
        return (kind, subject.into());
    }
    (0, subject[kind..].trim_start().into())
}

pub(super) fn shown_names(history: &History, at: usize, served: Option<usize>) -> Vec<&Name> {
    let names = history.names(at);
    let is_a_copy = |server: &Name| {
        let mut names = names.iter();
        served == Some(at) || names.any(|name| name.copy.as_ref() == Some(&server.text))
    };
    let mut shown: Vec<&Name> = names
        .iter()
        .filter(|name| !name.here)
        .filter(|name| name.kind != NameKind::Server || !is_a_copy(name))
        .collect();
    shown.sort_by_key(|name| (name.folder.is_none(), name.kind));
    shown
}

pub(super) fn called(name: &Name, server: Server) -> String {
    let own = name.text.strip_prefix(ORIGIN);
    match (name.kind, own) {
        (NameKind::Detached, _) => name.at.short(),
        (NameKind::Server, Some(own)) => format!("{own} {}", server.on()),
        _ => name.text.clone(),
    }
}

pub(super) fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|first| first.to_uppercase());
    first.into_iter().flatten().chain(letters).collect()
}

fn standing(history: &History, at: usize, server: Server) -> Option<String> {
    match history.standing(at) {
        Standing::Shared => history.has_server().then(|| capital(&server.on())),
        Standing::OnlyHere => Some(format!(
            "{} yet, only on this Mac",
            capital(&server.not_yet())
        )),
        Standing::OnlyThere => Some(format!("{}, not on this Mac yet", capital(&server.on()))),
        Standing::Untold => None,
    }
}

pub(super) fn whole_branch(name: &Name, history: &History, server: Server) -> Option<String> {
    if name.kind != NameKind::Branch || !history.has_server() {
        return None;
    }
    if name.copy.is_none() {
        return Some(server.not_yet());
    }
    let apart = history.distance_of(name)?;
    (apart == Distance::default()).then(|| server.on())
}

pub(super) fn sign(look: &Look, at: usize) -> Option<String> {
    let lines = [
        (look.here == Some(at)).then(|| HERE.to_owned()),
        look.is_at_work(at).then(|| AT_WORK.to_owned()),
        standing(&look.history, at, look.server),
        look.is_packed(at).then(|| PACKED.to_owned()),
    ];
    let lines: Vec<String> = lines.into_iter().flatten().collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

pub(super) fn end(end: End) -> Option<&'static str> {
    match end {
        End::First | End::Reading => None,
        End::Shallow => Some(OLDER),
        End::TooLong => Some(TOO_LONG),
        End::Broken => Some(BROKEN),
    }
}

pub(super) fn more_branches(count: usize) -> String {
    match count {
        1 => "1 more branch".to_owned(),
        _ => format!("{count} more branches"),
    }
}

pub(super) fn here(history: &History, server: Server) -> String {
    let mut lines = vec![HERE.to_owned()];
    lines.extend(history.unborn().map(|_| UNBORN.to_owned()));
    let whole = history
        .here()
        .and_then(|name| whole_branch(name, history, server));
    lines.extend(whole.map(|told| capital(&told)));
    let folder = history.here().and_then(|name| name.folder.as_deref());
    lines.extend(folder.map(home_path));
    lines.join("\n")
}

pub(super) fn in_its_folder(name: &Name) -> Option<String> {
    let called = name.folder.as_deref()?.file_name()?.to_string_lossy();
    let slot = called.strip_prefix(WORKTREE);
    let slot = slot.filter(|slot| slot.bytes().all(|digit| digit.is_ascii_digit()));
    Some(match slot {
        Some(slot) => format!("in worktree {slot}"),
        None => format!("in {called}"),
    })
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
        part(distance.behind, "to pull"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
}

pub(super) fn told(look: &Look, at: usize, commit: &Commit) -> String {
    let mut lines = vec![
        commit.subject.to_string(),
        format!("{}, {}", commit.author, on_the_day(commit.at())),
    ];
    let folder = |name: &Name| name.folder.as_deref().map(home_path);
    lines.extend(look.history.names(at).iter().map(|name| {
        let called = called(name, look.server);
        folder(name).map_or(called.clone(), |folder| format!("{called}, {folder}"))
    }));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commits::sample::told as told_history;

    #[test]
    fn the_kind_of_a_commit_steps_back_and_a_sentence_does_not() {
        assert_eq!(prefix("feat(ui): a tree"), "feat(ui):".len());
        assert_eq!(prefix("fix!: a tree"), "fix!:".len());
        for sentence in ["Merge branch 'a': b", "a tree", "Note: x", "", "feat(ui: x"] {
            assert_eq!(prefix(sentence), 0, "{sentence}");
        }
    }

    #[test]
    fn a_narrow_row_leaves_the_kind_to_the_tooltip() {
        assert_eq!(shown("feat(ui): a tree", false), (0, "a tree".into()));
        assert_eq!(
            shown("feat(ui): a tree", true),
            (9, "feat(ui): a tree".into())
        );
        assert_eq!(shown("Merge: a tree", false), (0, "Merge: a tree".into()));
    }

    #[test]
    fn a_merge_says_what_came_and_not_where_to() {
        for (subject, expected) in [
            (
                "Merge branch 'first-day' into fd/commits",
                "Merge first-day",
            ),
            ("Merge branch 'feat/x' into 'main'", "Merge feat/x"),
            ("Merge branch 'main' of github.com:a/b", "Merge main"),
            ("Merge branches 'a' and 'b' into c", "Merge a and b"),
            (
                "Merge remote-tracking branch 'origin/feat/x'",
                "Merge feat/x",
            ),
            (
                "Merge pull request #12 from dana/fix/total",
                "Merge fix/total",
            ),
            ("Merge tag 'v1.2'", "Merge v1.2"),
            ("merge: first-day into fd/commits", "Merge first-day"),
            ("merge: the totals", "Merge the totals"),
            (
                "merge: turn the list into a tree",
                "Merge turn the list into a tree",
            ),
            ("merge: a into b into c", "Merge a into b"),
            ("Merge the two lists", "Merge the two lists"),
            ("Merge branch", "Merge branch"),
        ] {
            assert_eq!(shown(subject, false).1, expected, "{subject}");
            assert_eq!(shown(subject, true), (0, expected.into()));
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
    fn a_time_is_said_once_for_all_its_commits() {
        let now = DateTime::from_timestamp(1_798_000_000, 0).unwrap_or_default();
        let ago = |minutes: i64| (now - TimeDelta::minutes(minutes)).timestamp();
        let line = [
            ("f", ago(1_500)),
            ("e", ago(130)),
            ("d", ago(121)),
            ("c", ago(50)),
            ("b", ago(20)),
            ("a", ago(1)),
        ];
        let history = told_history(&line);
        let said: Vec<bool> = (0..6).map(|at| begins_a_time(&history, at, now)).collect();
        assert_eq!(said, [true, true, false, true, false, true]);
    }

    #[test]
    fn what_waits_is_told_only_when_something_does() {
        let some = Distance {
            ahead: 3,
            behind: 1,
        };
        assert_eq!(distance(some).as_deref(), Some("↑3 ↓1"));
        assert_eq!(distance_told(some), "3 to push, 1 to pull");
        assert_eq!(distance(Distance::default()), None);
    }
}
