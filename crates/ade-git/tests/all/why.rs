#![cfg(unix)]

use std::fs;

use ade_core::{EventId, Moment};
use ade_git::why::{Edited, Reason, Source, Story, grouped, is_the_file, told};
use ade_git::{Checkpoints, FileDiff, LineKind, changes};
use chrono::Utc;

use crate::support::{Repo, git, lines};

const SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";
const FILE: &str = "src/cart.rs";

struct Talk {
    repo: Repo,
    edits: Vec<Edited>,
    messages: usize,
}

impl Talk {
    fn about(text: &str) -> Self {
        let repo = Repo::new();
        repo.write(FILE, text);
        repo.commit_all("shop");
        Self {
            repo,
            edits: Vec::new(),
            messages: 0,
        }
    }

    fn kept(&self) -> Checkpoints {
        Checkpoints::of(&self.repo.root, SESSION).unwrap()
    }

    fn asks(&mut self, message: &str) -> usize {
        self.kept().take(message).unwrap();
        self.messages += 1;
        self.messages - 1
    }

    fn rests(&self) {
        self.kept().mark(Moment::After).unwrap();
    }

    fn text(&self) -> String {
        self.repo.read(FILE)
    }

    fn edits(&mut self, change: impl FnOnce(String) -> String) -> EventId {
        let before = self.text();
        let after = change(before.clone());
        fs::write(self.repo.base.join("before"), &before).unwrap();
        self.repo.write(FILE, &after);
        let event = EventId::new();
        std::thread::sleep(std::time::Duration::from_millis(2));
        self.edits.push(Edited {
            event,
            at: Utc::now(),
            diff: self.patch(),
        });
        std::thread::sleep(std::time::Duration::from_millis(2));
        event
    }

    fn patch(&self) -> String {
        let (old, new) = (self.repo.base.join("before"), self.repo.path(FILE));
        let found = crate::support::try_git(
            &self.repo.base,
            &[
                "diff",
                "--no-index",
                "--no-color",
                old.to_str().unwrap(),
                new.to_str().unwrap(),
            ],
        );
        let told = String::from_utf8(found.stdout).unwrap();
        let told = told.lines().skip_while(|line| !line.starts_with("@@"));
        told.collect::<Vec<_>>().join("\n")
    }

    fn runs(&self, change: impl FnOnce(String) -> String) {
        let text = change(self.text());
        self.repo.write(FILE, &text);
    }

    fn story(&self) -> Story {
        told(&self.kept(), FILE, None, &self.edits)
            .unwrap()
            .unwrap()
            .story
    }

    fn source(&self, story: &Story, text: &str) -> Source {
        let at = self.text().lines().position(|line| line == text);
        let at = at.unwrap_or_else(|| panic!("no line {text}"));
        story.born(u32::try_from(at + 1).unwrap()).unwrap()
    }
}

fn after(text: String, line: &str, new: &str) -> String {
    assert!(text.contains(&format!("{line}\n")), "{line} in {text}");
    text.replacen(&format!("{line}\n"), &format!("{line}\n{new}\n"), 1)
}

fn block(name: &str) -> String {
    (1..=5)
        .map(|at| format!("    {name} does its step number {at};"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn thirty_lines_of_three_edits_in_three_turns_lead_to_their_own_messages() {
    let mut talk = Talk::about(&lines(60));
    let mut wanted = Vec::new();
    for (turn, message) in ["Add coupons", "Show the total", "Round the sums"]
        .into_iter()
        .enumerate()
    {
        let asked = talk.asks(message);
        for (part, place) in [("first", 10), ("second", 40)] {
            let name = format!("turn {turn} {part}");
            let new = block(&name);
            let event = talk.edits(|text| after(text, &format!("line {place}"), &new));
            let turn = Some(asked);
            wanted.extend(new.lines().map(|line| {
                let source = Source::Edit { event, turn };
                (line.to_owned(), source)
            }));
        }
        talk.rests();
    }
    let story = talk.story();
    assert_eq!(wanted.len(), 30);
    for (line, source) in &wanted {
        assert_eq!(talk.source(&story, line), *source, "{line}");
    }
    assert_eq!(talk.source(&story, "line 1"), Source::Before);
}

#[test]
fn an_edit_over_an_edit_belongs_to_the_later_one_and_repeated_lines_are_told_apart() {
    let mut talk = Talk::about("fn a() {\n}\n\nfn b() {\n}\n");
    let first = talk.asks("Fill a");
    let one = talk.edits(|text| text.replacen("fn a() {\n", "fn a() {\n    go();\n", 1));
    talk.rests();
    let second = talk.asks("Fill b");
    let two = talk.edits(|text| text.replacen("fn b() {\n", "fn b() {\n    go();\n", 1));
    talk.rests();
    let story = talk.story();
    let edit = |event, turn| {
        Some(Source::Edit {
            event,
            turn: Some(turn),
        })
    };
    assert_eq!(story.born(2), edit(one, first));
    assert_eq!(story.born(6), edit(two, second));
    let third = talk.asks("Wait in a");
    let three = talk.edits(|text| text.replacen("    go();\n", "    go_slowly();\n", 1));
    talk.rests();
    let story = talk.story();
    assert_eq!(story.born(2), edit(three, third));
    assert_eq!(story.born(6), edit(two, second));
}

#[test]
fn a_line_of_a_formatter_and_a_line_of_the_person_are_not_put_down_to_an_edit() {
    let mut talk = Talk::about(&lines(20));
    let asked = talk.asks("Add coupons");
    let edit =
        talk.edits(|text| after(text, "line 5", "let coupon=find( code );\nlet kept = true;"));
    talk.runs(|text| text.replace("let coupon=find( code );", "let coupon = find(code);"));
    talk.rests();
    talk.runs(|text| after(text, "line 12", "typed by the person"));
    talk.asks("Thanks");
    talk.rests();
    let story = talk.story();
    let turn = Some(asked);
    let formatted = talk.source(&story, "let coupon = find(code);");
    assert_eq!(
        formatted,
        Source::Meanwhile {
            turn,
            by_hand: false
        }
    );
    let kept = talk.source(&story, "let kept = true;");
    assert_eq!(kept, Source::Edit { event: edit, turn });
    let typed = talk.source(&story, "typed by the person");
    assert_eq!(typed, Source::Person { turn });
    assert_eq!(typed.among_others(), Source::NotKnown);
    assert_eq!(kept.among_others(), kept);
}

#[test]
fn a_block_that_moved_two_hundred_lines_down_keeps_its_message() {
    let mut talk = Talk::about(&lines(300));
    let asked = talk.asks("Add coupons");
    let new = block("the coupon");
    let edit = talk.edits(|text| after(text, "line 20", &new));
    talk.rests();
    talk.asks("Move it down");
    talk.edits(|text| text.replacen(&format!("{new}\n"), "", 1));
    talk.edits(|text| after(text, "line 220", &new));
    talk.rests();
    talk.asks("Format");
    talk.runs(|text| after(text, "line 2", "a line above everything"));
    talk.rests();
    let story = talk.story();
    let wanted = Source::Edit {
        event: edit,
        turn: Some(asked),
    };
    for line in new.lines() {
        assert_eq!(talk.source(&story, line), wanted, "{line}");
    }
}

#[test]
fn a_line_that_went_away_leads_to_who_took_it() {
    let mut talk = Talk::about(&lines(20));
    let asked = talk.asks("Take line 5 out");
    let edit = talk.edits(|text| text.replacen("line 5\n", "", 1));
    talk.rests();
    talk.runs(|text| text.replacen("line 9\n", "", 1));
    let story = talk.story();
    let turn = Some(asked);
    assert_eq!(story.gone(5), Some(Source::Edit { event: edit, turn }));
    assert_eq!(story.gone(9), Some(Source::Person { turn }));
    assert_eq!(story.gone(10), None);
}

#[test]
fn after_a_commit_in_the_middle_the_lines_are_still_known() {
    let mut talk = Talk::about(&lines(20));
    talk.asks("Add coupons");
    talk.edits(|text| after(text, "line 5", "a coupon"));
    talk.rests();
    talk.repo.commit_all("coupons");
    let asked = talk.asks("Take it out again");
    let edit = talk.edits(|text| text.replacen("a coupon\n", "a total\n", 1));
    talk.rests();
    let story = talk.story();
    let wanted = Some(Source::Edit {
        event: edit,
        turn: Some(asked),
    });
    assert_eq!(story.gone(6), wanted);
    assert_eq!(story.born(6), wanted);
}

#[test]
fn without_points_an_edit_is_known_and_the_rest_is_not() {
    let mut talk = Talk::about(&lines(20));
    let edit = talk.edits(|text| after(text, "line 5", "a coupon"));
    talk.runs(|text| after(text, "line 9", "by somebody"));
    let story = talk.story();
    let turn = None;
    assert_eq!(
        talk.source(&story, "a coupon"),
        Source::Edit { event: edit, turn }
    );
    assert_eq!(talk.source(&story, "by somebody"), Source::NotKnown);
}

#[test]
fn every_line_of_the_diff_has_an_answer() {
    let mut talk = Talk::about(&lines(40));
    talk.asks("Change it all");
    talk.edits(|text| text.replace("line 1", "row 1"));
    talk.rests();
    let story = talk.story();
    let files: Vec<FileDiff> = changes(&talk.repo.root).unwrap();
    let hunks = files.iter().flat_map(|file| &file.hunks);
    for line in hunks.flat_map(|hunk| &hunk.lines) {
        let source = match line.kind {
            LineKind::Added => story.born(line.new_line.unwrap()),
            LineKind::Removed => story.gone(line.old_line.unwrap()),
            LineKind::Context => continue,
        };
        assert!(matches!(source, Some(Source::Edit { .. })), "{line:?}");
    }
}

#[test]
fn a_diff_is_told_by_messages_and_no_line_is_lost_or_told_twice() {
    let mut talk = Talk::about(&lines(60));
    talk.asks("Add coupons");
    talk.edits(|text| after(text, "line 10", "a coupon"));
    talk.rests();
    talk.asks("Show the total");
    talk.edits(|text| after(text, "a coupon", "a total"));
    talk.edits(|text| text.replacen("line 50\n", "line fifty\n", 1));
    talk.rests();
    talk.runs(|text| after(text, "line 30", "typed by the person"));
    let files = changes(&talk.repo.root).unwrap();
    let told = vec![told(&talk.kept(), FILE, None, &talk.edits).unwrap()];
    let groups = grouped(&files, &told);
    let named: Vec<(String, u32, u32)> = groups
        .iter()
        .map(|group| {
            let name = match &group.reason {
                Reason::Message(message) => message.note.clone(),
                Reason::Person(message) => {
                    format!("after {}", message.as_ref().unwrap().note)
                }
                other => format!("{other:?}"),
            };
            (name, group.files[0].added, group.files[0].removed)
        })
        .collect();
    let said = |name: &str, added, removed| (name.to_owned(), added, removed);
    let wanted = [
        said("Add coupons", 1, 0),
        said("Show the total", 2, 1),
        said("after Show the total", 1, 0),
    ];
    assert_eq!(named, wanted);
    let total = &groups[1].files[0].hunks;
    assert_eq!(total.len(), 2);
    let coupon = total[0].lines.iter().find(|line| line.text == "a coupon");
    assert_eq!(coupon.unwrap().kind, LineKind::Context);
}

#[test]
fn what_the_person_or_a_command_wrote_in_a_turn_stands_in_a_group_of_its_own() {
    let mut talk = Talk::about(&lines(60));
    let asked = talk.asks("Add coupons");
    talk.edits(|text| after(text, "line 10", "a coupon"));
    talk.runs(|text| after(text, "line 40", "typed while the agent works"));
    let saved = [talk.repo.path(FILE)];
    Checkpoints::are_saved_by_hand(&talk.repo.root, &saved).unwrap();
    talk.rests();
    let story = talk.story();
    let typed = talk.source(&story, "typed while the agent works");
    let turn = Some(asked);
    assert_eq!(
        typed,
        Source::Meanwhile {
            turn,
            by_hand: true
        }
    );
    let files = changes(&talk.repo.root).unwrap();
    let told = vec![told(&talk.kept(), FILE, None, &talk.edits).unwrap()];
    let groups = grouped(&files, &told);
    assert!(matches!(&groups[0].reason, Reason::Message(message) if message.note == "Add coupons"));
    assert!(
        matches!(&groups[1].reason, Reason::Meanwhile(message) if message.note == "Add coupons")
    );
    let added: Vec<u32> = groups.iter().map(|group| group.files[0].added).collect();
    assert_eq!(added, [1, 1], "the agent answers for one line only");
}

#[test]
fn a_file_of_ten_thousand_lines_is_told_in_time() {
    let mut talk = Talk::about(&lines(10_000));
    for turn in 0..12 {
        talk.asks("Go on");
        let line = format!("line {}", 700 * (turn + 1));
        talk.edits(|text| after(text, &line, &format!("a word of turn {turn}")));
        talk.rests();
    }
    let begun = std::time::Instant::now();
    let story = talk.story();
    assert!(begun.elapsed().as_secs() < 10, "{:?}", begun.elapsed());
    let last = talk.source(&story, "a word of turn 11");
    assert_eq!(last.turn(), Some(11));
}

#[test]
fn a_file_is_known_by_its_place_in_the_project() {
    let repo = Repo::new();
    let whole = repo.path(FILE).display().to_string();
    assert!(is_the_file(&repo.root, FILE, &whole));
    assert!(is_the_file(&repo.root, FILE, FILE));
    assert!(!is_the_file(&repo.root, "cart.rs", &whole));
    assert_eq!(git(&repo.root, &["status", "--porcelain"]), "");
}
