use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::pretend::{Pretend, Says};

const HEAD: &str = "9b1d2e0aa11bb22cc33dd44ee55ff66aa77bb88c";
const SKILL: &str = ".claude/skills/review-usta/SKILL.md";
const FORM: &str = ".github/pull_request_template.md";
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

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn asked(words: &[&str], pulls: &[(&str, &str)]) -> Answer {
    let room = tempfile::tempdir().unwrap();
    let pretend = Pretend::within(room.path());
    let numbers: Vec<&str> = pulls.iter().map(|(number, _)| *number).collect();
    let mut gh = pretend
        .tool("gh")
        .on(&["pr", "list"], Says::printed(&numbers.join("\n")));
    for (number, text) in pulls {
        let told = format!("head: {HEAD}\n{text}\n");
        gh = gh.on(&["pr", "view", number], Says::printed(&told));
    }
    let bin = gh.ready();
    let path = format!(
        "{}:{}",
        bin.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let output = Command::new("sh")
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

fn block(changed: &[(&str, &str)]) -> String {
    changed.iter().fold(STANDS.to_owned(), |text, (from, to)| {
        assert!(text.contains(from), "{from}");
        text.replace(from, to)
    })
}

#[test]
fn a_verdict_that_read_the_head_and_left_nothing_required_open_stands() {
    let text = format!("What a person gets\r\n\r\n{}", STANDS.replace('\n', "\r\n"));
    let answer = asked(&["7"], &[("7", &text)]);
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
    let answer = asked(&["7"], &[("7", "It works, trust me.")]);
    assert_eq!(answer.code, 1);
    assert_eq!(answer.why, ["PR 7: no verdict of a review stands at it"]);
}

#[test]
fn a_commit_after_the_review_is_reviewed_again() {
    let answer = asked(&["7"], &[("7", EARLIER)]);
    assert_eq!(answer.code, 1);
    assert_eq!(
        answer.why,
        ["PR 7: the verdict read 3f2a9c1, the head is 9b1d2e0: \
          a commit after a review is reviewed again"]
    );
    let both = format!("{EARLIER}\n\nRepaired.\n\n{STANDS}");
    let answer = asked(&["7"], &[("7", &both)]);
    assert_eq!(answer.code, 0, "{:?}", answer.why);
    assert!(answer.said.starts_with(EARLIER), "{}", answer.said);
}

#[test]
fn the_author_is_never_the_reviewer() {
    let same = block(&[
        ("a fresh session that wrote none of it", "Claude"),
        ("the session of super/x", "claude"),
    ]);
    let answer = asked(&["7"], &[("7", &same)]);
    assert_eq!(answer.code, 1);
    assert_eq!(answer.why, ["PR 7: the reviewer is the author: Claude"]);
    let nobody = block(&[("author: the session of super/x\n", "")]);
    let answer = asked(&["7"], &[("7", &nobody)]);
    assert_eq!(answer.why, ["PR 7: the verdict names no author"]);
}

#[test]
fn a_required_finding_that_is_open_holds_the_merge() {
    let open = block(&[("fixed 4c07a55", "open")]);
    let answer = asked(&["7"], &[("7", &open)]);
    assert_eq!(answer.code, 1);
    assert_eq!(answer.why, ["PR 7: required and open: R1"]);
    let optional = block(&[("| left", "| open")]);
    assert_eq!(asked(&["7"], &[("7", &optional)]).code, 0);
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
    let answer = asked(&["7"], &[("7", &broken)]);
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
fn what_the_reviews_found_is_one_line_each() {
    let pulls = [("7", STANDS), ("8", "nothing"), ("9", EARLIER)];
    let first = "7\tR1\tedge\tfixed 4c07a55\tcrates/a.rs:3\tbreaks when the list is empty\n\
                 7\tO1\tdead\tleft\tcrates/c.rs:12\t`old_bars` has no caller\n";
    let last = "9\tR1\tedge\topen\tcrates/a.rs:3\tbreaks when the list is empty\n";
    let named = asked(&["--findings", "7"], &pulls);
    assert_eq!((named.code, named.said.as_str()), (0, first));
    let merged = asked(&["--findings"], &pulls);
    assert_eq!(merged.said, format!("{first}{last}"));
    assert_eq!(merged.why, ["PR 8: no verdict"]);
}

#[test]
fn the_form_in_the_skill_is_one_the_script_takes() {
    let skill = read(SKILL);
    let (_, after) = skill.split_once("```verdict\n").expect("no form");
    let (inside, _) = after.split_once("\n```").expect("the form never ends");
    let answer = asked(&["7"], &[("7", &format!("```verdict\n{inside}\n```"))]);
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
