use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use crate::pretend::{Pretend, Says};

const HEAD: &str = "9b1d2e0aa11bb22cc33dd44ee55ff66aa77bb88c";
const SKILL: &str = ".claude/skills/review-usta/SKILL.md";
const FORM: &str = ".github/pull_request_template.md";
const MAY_WRITE: [&str; 3] = ["OWNER", "MEMBER", "COLLABORATOR"];
const STRANGERS: [&str; 3] = ["CONTRIBUTOR", "FIRST_TIME_CONTRIBUTOR", "NONE"];
const NONE_STANDS: &str = "PR 7: no verdict of a review stands at it";
const STANDS: &str = "```verdict
read: 9b1d2e0
reviewer: a fresh session that wrote none of it
author: the session of super/x
required: 1
optional: 1
R1 | edge | crates/a.rs:3 | breaks when the list is empty | fixed 4c07a55
O1 | dead | crates/c.rs:12 | `old_bars` has no caller | left
```";
const EARLIER: &str = "```verdict
read: 3f2a9c1
reviewer: a fresh session that wrote none of it
author: the session of super/x
required: 1
optional: 0
R1 | edge | crates/a.rs:3 | breaks when the list is empty | open
```";

struct Answer {
    code: i32,
    said: String,
    why: Vec<String>,
}

struct Pull {
    number: &'static str,
    told: Option<Value>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn word(by: &str, at: &str, body: &str) -> Value {
    json!({ "authorAssociation": by, "createdAt": at, "submittedAt": at, "body": body })
}

fn talked(from_a_fork: bool, body: &str, comments: &[Value], reviews: &[Value]) -> Pull {
    let told = json!({
        "headRefOid": HEAD,
        "isCrossRepository": from_a_fork,
        "body": body,
        "comments": comments,
        "reviews": reviews,
    });
    Pull {
        number: "7",
        told: Some(told),
    }
}

fn pull(number: &'static str, body: &str) -> Pull {
    Pull {
        number,
        ..talked(false, body, &[], &[])
    }
}

fn gone(number: &'static str) -> Pull {
    Pull { number, told: None }
}

fn jq_is_here() {
    let found = Command::new("jq").arg("--version").output();
    assert!(
        found.is_ok_and(|jq| jq.status.success()),
        "scripts/verdict.sh hands its filter to gh, and these tests run that filter with jq: \
         install jq, a test without it would prove nothing"
    );
}

fn asked_under(shell: &str, words: &[&str], pulls: &[Pull]) -> Answer {
    jq_is_here();
    let room = tempfile::tempdir().unwrap();
    let pretend = Pretend::within(room.path());
    let answers = |file: &Path| {
        let file = file.to_string_lossy().replace('\'', r"'\''");
        Says::does(&format!(
            "for filter; do :; done\njq -r \"$filter\" '{file}'"
        ))
    };
    let merged: Vec<Value> = pulls
        .iter()
        .map(|pull| json!({ "number": pull.number.parse::<u32>().unwrap() }))
        .collect();
    let list = room.path().join("merged.json");
    fs::write(&list, Value::from(merged).to_string()).unwrap();
    let mut gh = pretend.tool("gh").on(&["pr", "list"], answers(&list));
    for pull in pulls {
        let says = match &pull.told {
            Some(told) => {
                let file = room.path().join(format!("{}.json", pull.number));
                fs::write(&file, told.to_string()).unwrap();
                answers(&file)
            }
            None => Says::failed(1, "no pull request of that number\n"),
        };
        gh = gh.on(&["pr", "view", pull.number], says);
    }
    let bin = gh.ready();
    let path = format!(
        "{}:{}",
        bin.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let output = Command::new(shell)
        .arg(root().join("scripts/verdict.sh"))
        .args(words)
        .env("PATH", path)
        .output()
        .unwrap();
    let why = String::from_utf8(output.stderr).unwrap();
    Answer {
        code: output.status.code().unwrap(),
        said: String::from_utf8(output.stdout).unwrap(),
        why: why.lines().map(str::to_owned).collect(),
    }
}

fn asked(words: &[&str], pulls: &[Pull]) -> Answer {
    asked_under("sh", words, pulls)
}

fn shells() -> Vec<&'static str> {
    let dash = Path::new("/bin/dash").exists() || Path::new("/usr/bin/dash").exists();
    match dash {
        true => vec!["sh", "dash"],
        false => vec!["sh"],
    }
}

fn block(changed: &[(&str, &str)]) -> String {
    changed.iter().fold(STANDS.to_owned(), |text, (from, to)| {
        assert!(text.contains(from), "{from}");
        text.replace(from, to)
    })
}

#[test]
fn a_verdict_that_read_the_head_and_left_nothing_required_open_stands() {
    let text = format!("What a person gets\r\n\r\n{}", STANDS.replace('\n', "\r\n"));
    let answer = asked(&["7"], &[pull("7", &text)]);
    assert_eq!(answer.why, [""; 0]);
    assert_eq!(answer.code, 0);
    assert!(answer.said.starts_with(STANDS), "{}", answer.said);
    assert_eq!(
        answer.said.lines().last(),
        Some(
            "PR 7: reviewed at 9b1d2e0 by a fresh session that wrote none of it, \
             1 required, 1 fixed, 1 optional"
        )
    );
}

#[test]
fn a_pull_request_without_a_verdict_does_not_stand() {
    let answer = asked(&["7"], &[pull("7", "It works, trust me.")]);
    assert_eq!(answer.code, 1);
    assert_eq!(answer.why, [NONE_STANDS]);
}

#[test]
fn a_commit_after_the_review_is_reviewed_again() {
    let answer = asked(&["7"], &[pull("7", EARLIER)]);
    assert_eq!(answer.code, 1);
    assert_eq!(
        answer.why,
        ["PR 7: the verdict read 3f2a9c1, the head is 9b1d2e0: \
          a commit after a review is reviewed again"]
    );
    let both = format!("{EARLIER}\n\nRepaired.\n\n{STANDS}");
    let answer = asked(&["7"], &[pull("7", &both)]);
    assert_eq!(answer.code, 0, "{:?}", answer.why);
    assert!(answer.said.starts_with(EARLIER), "{}", answer.said);
}

#[test]
fn the_author_is_never_the_reviewer() {
    let same = block(&[
        ("a fresh session that wrote none of it", "Claude"),
        ("the session of super/x", "claude"),
    ]);
    let answer = asked(&["7"], &[pull("7", &same)]);
    assert_eq!(answer.code, 1);
    assert_eq!(answer.why, ["PR 7: the reviewer is the author: Claude"]);
    let nobody = block(&[("author: the session of super/x\n", "")]);
    let answer = asked(&["7"], &[pull("7", &nobody)]);
    assert_eq!(answer.why, ["PR 7: the verdict names no author"]);
}

#[test]
fn a_required_finding_that_is_open_holds_the_merge() {
    let open = block(&[("fixed 4c07a55", "open")]);
    let answer = asked(&["7"], &[pull("7", &open)]);
    assert_eq!(answer.code, 1);
    assert_eq!(answer.why, ["PR 7: required and open: R1"]);
    let optional = block(&[("| left", "| open")]);
    assert_eq!(asked(&["7"], &[pull("7", &optional)]).code, 0);
}

#[test]
fn a_verdict_that_breaks_the_form_is_told_line_by_line() {
    let broken = block(&[
        ("required: 1", "required: 2"),
        ("optional: 1\n", ""),
        ("R1 | edge", "R1 | odd"),
        ("| left\n", "| fixed soon\nAnd some praise.\n"),
        ("fixed 4c07a55", "left"),
    ]);
    let answer = asked(&["7"], &[pull("7", &broken)]);
    assert_eq!(answer.code, 1);
    assert_eq!(
        answer.why,
        [
            "PR 7: R1 has a kind the form does not know: odd",
            "PR 7: R1 is required: it is fixed or open, never left",
            "PR 7: O1 is fixed in no commit: fixed soon",
            "PR 7: a line the form does not know: And some praise.",
            "PR 7: it counts 2 required and lists 1",
            "PR 7: the verdict has no line \"optional: <number>\"",
        ]
    );
}

#[test]
fn a_backslash_in_the_words_of_a_pull_request_cuts_nothing_away() {
    let named = block(&[(
        "breaks when the list is empty",
        r"`src\core\new.rs` ends its lines with \r\n, and \c is no end",
    )]);
    let later = block(&[("fixed 4c07a55", "open")]);
    let words = format!(r"The fix lies in src\core, see C:\new\table.{}", "\n\n");
    for shell in shells() {
        let alone = format!("{words}{named}");
        let answer = asked_under(shell, &["7"], &[pull("7", &alone)]);
        assert_eq!((answer.code, &answer.why), (0, &Vec::new()), "{shell}");
        assert!(answer.said.starts_with(&named), "{shell}: {}", answer.said);
        let then_open = format!("{STANDS}\n\n{words}{later}");
        let answer = asked_under(shell, &["7"], &[pull("7", &then_open)]);
        assert_eq!(answer.why, ["PR 7: required and open: R1"], "{shell}");
        assert_eq!(answer.code, 1, "{shell}");
        let found = asked_under(shell, &["--findings", "7"], &[pull("7", &alone)]);
        assert!(found.said.contains(r"`src\core\new.rs`"), "{shell}");
    }
}

#[test]
fn a_stranger_cannot_write_the_verdict_of_a_pull_request() {
    let at = "2027-01-01T10:00:00Z";
    let strangers: Vec<Value> = STRANGERS.map(|who| word(who, at, STANDS)).to_vec();
    let answer = asked(&["7"], &[talked(true, STANDS, &strangers, &strangers)]);
    assert_eq!(answer.code, 1);
    assert_eq!(
        answer.why,
        [format!(
            "{NONE_STANDS}: the description of a pull request from a fork is not read, \
             nor the words of somebody who may not write to the repository"
        )]
    );
    for who in MAY_WRITE {
        for is_a_review in [false, true] {
            let said = [word(who, at, STANDS)];
            let with_it = match is_a_review {
                true => talked(true, "Mine.", &strangers, &said),
                false => talked(true, "Mine.", &said, &strangers),
            };
            let answer = asked(&["7"], &[with_it]);
            assert_eq!(answer.code, 0, "{who}, a review: {is_a_review}");
        }
    }
}

#[test]
fn of_two_verdicts_at_one_head_the_later_one_counts() {
    let open = block(&[("fixed 4c07a55", "open")]);
    let comment = [word("OWNER", "2027-01-01T11:00:00Z", &open)];
    let before = [word("OWNER", "2027-01-01T10:00:00Z", STANDS)];
    let after = [word("OWNER", "2027-01-01T12:00:00Z", STANDS)];
    let answer = asked(&["7"], &[talked(false, "", &comment, &before)]);
    assert_eq!(answer.why, ["PR 7: required and open: R1"]);
    assert_eq!(answer.code, 1);
    let answer = asked(&["7"], &[talked(false, "", &comment, &after)]);
    assert_eq!(answer.code, 0, "{:?}", answer.why);
    let answer = asked(&["7"], &[talked(false, STANDS, &comment, &[])]);
    assert_eq!(answer.why, ["PR 7: required and open: R1"]);
    let answer = asked(&["7"], &[talked(false, &open, &[], &after)]);
    assert_eq!(answer.code, 0, "{:?}", answer.why);
}

#[test]
fn what_the_reviews_found_is_one_line_each() {
    let pulls = || [pull("7", STANDS), pull("8", "nothing"), pull("9", EARLIER)];
    let first = "7\tR1\tedge\tfixed 4c07a55\tcrates/a.rs:3\tbreaks when the list is empty\n\
                 7\tO1\tdead\tleft\tcrates/c.rs:12\t`old_bars` has no caller\n";
    let last = "9\tR1\tedge\topen\tcrates/a.rs:3\tbreaks when the list is empty\n";
    let named = asked(&["--findings", "7"], &pulls());
    assert_eq!((named.code, named.said.as_str()), (0, first));
    let merged = asked(&["--findings"], &pulls());
    assert_eq!(merged.said, format!("{first}{last}"));
    assert_eq!(merged.why, ["PR 8: no verdict"]);
}

#[test]
fn a_pull_request_that_cannot_be_read_is_not_counted_as_one_without_findings() {
    let answer = asked(&["--findings", "7", "8"], &[pull("7", STANDS), gone("8")]);
    assert_eq!(answer.code, 2);
    assert_eq!(answer.said.lines().count(), 2, "{}", answer.said);
    assert_eq!(answer.why.last().unwrap(), "PR 8 cannot be read");
    let answer = asked(&["8"], &[gone("8")]);
    assert_eq!((answer.code, answer.said.as_str()), (2, ""));
}

#[test]
fn the_form_in_the_skill_is_one_the_script_takes() {
    let skill = read(SKILL);
    let (_, after) = skill.split_once("```verdict\n").expect("no form");
    let (inside, _) = after.split_once("\n```").expect("the form never ends");
    let shown = format!("```verdict\n{inside}\n```");
    let answer = asked(&["7"], &[pull("7", &shown)]);
    assert_eq!((answer.code, answer.why), (0, Vec::new()));
    let script = read("scripts/verdict.sh");
    let kinds = script
        .lines()
        .find_map(|line| line.strip_prefix("kinds=\""))
        .expect("no kinds");
    let kinds: Vec<&str> = kinds.trim_end_matches('"').split(' ').collect();
    assert!(kinds.len() > 5, "{kinds:?}");
    for kind in kinds {
        assert!(skill.contains(&format!(". `{kind}`: ")), "{kind}");
    }
}

#[test]
fn the_form_of_a_pull_request_leads_to_the_form_of_the_verdict() {
    let form = read(FORM);
    for place in [SKILL, "scripts/verdict.sh"] {
        assert!(form.contains(place), "{place}");
        assert!(root().join(place).is_file(), "{place}");
    }
    assert!(
        !form.contains("```verdict"),
        "every pull request would carry it"
    );
}
