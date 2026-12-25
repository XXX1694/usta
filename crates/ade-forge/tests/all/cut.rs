use std::fmt::Write;

use ade_forge::cut;

const NEAR: usize = 12;

fn log(lines: impl IntoIterator<Item = String>) -> String {
    let mut log = String::from("\u{feff}");
    for (second, line) in lines.into_iter().enumerate() {
        let time = format!(
            "2026-12-24T17:{:02}:{:02}.1234567Z",
            second / 60 % 60,
            second % 60
        );
        writeln!(log, "test\tflutter test\t{time} {line}").unwrap();
    }
    log
}

fn steps(count: usize) -> impl Iterator<Item = String> {
    (0..count).map(|number| format!("step {number} is fine"))
}

#[test]
fn the_error_is_in_the_middle_and_the_tidying_after_it_is_not() {
    let lines = steps(200)
        .chain(["##[error]Expected: 34, actual: 33".to_owned()])
        .chain(steps(2))
        .chain(["Post job cleanup.".to_owned()])
        .chain((0..90).map(|pid| format!("Terminate orphan process: pid ({pid}) (dart)")));
    let cut = cut(&log(lines), NEAR).unwrap();
    assert_eq!(cut.step.as_deref(), Some("flutter test"));
    let lines: Vec<&str> = cut.text.lines().collect();
    assert_eq!(lines.first(), Some(&"step 140 is fine"));
    assert_eq!(lines.last(), Some(&"step 1 is fine"));
    assert!(lines.contains(&"##[error]Expected: 34, actual: 33"));
    assert!(!cut.text.contains("orphan") && !cut.text.contains("2026-12-24T"));
    let near: Vec<&str> = cut.near.lines().collect();
    assert_eq!(near.len(), NEAR);
    assert_eq!(near.last(), Some(&"##[error]Expected: 34, actual: 33"));
}

#[test]
fn an_exit_code_alone_says_nothing_so_the_reason_is_looked_for() {
    let lines = steps(100)
        .chain(["test the_last_field ... FAILED".to_owned()])
        .chain(steps(300))
        .chain(["##[error]Process completed with exit code 1.".to_owned()]);
    let cut = cut(&log(lines), NEAR).unwrap();
    assert!(cut.text.contains("the_last_field ... FAILED"));
    assert!(cut.text.contains("exit code 1"));
    assert!(cut.text.contains("\n…\n"), "what is left out is seen");
}

#[test]
fn many_errors_are_the_first_three_and_the_last() {
    let lines = (0..10).flat_map(|error| {
        let error = format!("##[error]number {error}");
        steps(100).chain([error])
    });
    let cut = cut(&log(lines), NEAR).unwrap();
    let errors: Vec<&str> = cut
        .text
        .lines()
        .filter(|line| line.starts_with("##[error]"))
        .collect();
    assert_eq!(errors.len(), 4);
    assert_eq!(errors.last(), Some(&"##[error]number 9"));
    assert!(cut.text.lines().count() <= 300);
}

#[test]
fn a_huge_log_becomes_small_and_keeps_its_errors() {
    let wide = "x".repeat(2_000);
    let lines = (0..20_000)
        .map(|_| wide.clone())
        .chain(["##[error]the reason".to_owned()])
        .chain((0..50).map(|_| wide.clone()));
    let log = log(lines);
    assert!(log.len() > 40_000_000);
    let cut = cut(&log, NEAR).unwrap();
    assert!(cut.text.len() <= 24 * 1024, "{}", cut.text.len());
    assert!(cut.text.contains("##[error]the reason"));
}

#[test]
fn without_a_marked_error_a_word_that_says_why_is_enough() {
    let lines = steps(100)
        .chain(["thread 'main' panicked at src/cart.rs:42".to_owned()])
        .chain(steps(100));
    let found = cut(&log(lines), NEAR).unwrap();
    assert!(found.text.contains("panicked") && !found.text.contains("step 99 is fine\nstep 0"));
    let nothing = cut(&log(steps(200)), NEAR).unwrap();
    assert_eq!(nothing.text.lines().count(), 80);
    assert_eq!(nothing.step, None);
}

#[test]
fn a_log_without_the_shape_of_github_is_read_too() {
    let trace =
        "$ npm test\n\u{1b}[31mError: expected 34\u{1b}[0m\nERROR: Job failed: exit code 1\n";
    let cut = cut(trace, NEAR).unwrap();
    assert!(cut.text.contains("npm test") && cut.text.contains("expected 34"));
}

#[test]
fn an_empty_log_is_no_log() {
    assert_eq!(cut("", NEAR), None);
    let only_tidying = log(["Post job cleanup.".to_owned(), "##[endgroup]".to_owned()]);
    assert_eq!(cut(&only_tidying, NEAR), None);
}

#[test]
fn a_log_as_the_server_really_sends_it_keeps_only_what_failed() {
    let sent = [
        "\u{feff}2026-12-25T12:44:34.5303968Z ##[group]Run sh forge/test.sh",
        "2026-12-25T12:44:34.5305063Z \u{1b}[36;1msh forge/test.sh\u{1b}[0m",
        "2026-12-25T12:44:34.5344777Z shell: /usr/bin/bash -e {0}",
        "2026-12-25T12:44:34.5345761Z ##[endgroup]",
        "2026-12-25T12:44:34.5508382Z Expected: 100",
        "2026-12-25T12:44:34.5509492Z   Actual: 99",
        "2026-12-25T12:44:34.5510450Z Some tests failed.",
        "2026-12-25T12:44:34.5525072Z ##[error]Process completed with exit code 1.",
    ];
    let sent = sent.map(|line| format!("test\tshares\t{line}\n")).concat();
    let cut = cut(&sent, NEAR).unwrap();
    assert_eq!(cut.step.as_deref(), Some("shares"));
    assert!(cut.near.ends_with(
        "Expected: 100\n  Actual: 99\nSome tests failed.\n##[error]Process completed with exit code 1."
    ));
    for never in ["\u{feff}", "2026-12-25T", "endgroup", "test\t"] {
        assert!(!cut.text.contains(never), "{never:?} in {}", cut.text);
    }
}

#[test]
fn a_colour_that_gh_spells_out_is_no_text() {
    let lines = [
        "^[[36;1msh forge/test.sh^[[0m",
        "  Actual: ^[[31m99^[[39m^[[K",
        "a^[[b] stays, and so does ^[[12",
        "##[error]Process completed with exit code 1.",
    ];
    let cut = cut(&log(lines.map(str::to_owned)), NEAR).unwrap();
    let lines: Vec<&str> = cut.text.lines().collect();
    assert_eq!(lines[0], "sh forge/test.sh");
    assert_eq!(lines[1], "  Actual: 99");
    assert_eq!(lines[2], "a^[[b] stays, and so does ^[[12");
}
