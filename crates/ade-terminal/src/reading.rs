mod draft;

const LEAST_RULE: usize = 8;
const RULES: [char; 4] = ['─', '▔', '━', '═'];
const CORNERS: [char; 8] = ['╭', '╮', '╰', '╯', '├', '┤', '┌', '┐'];
const SIDES: [char; 2] = ['│', '┃'];
const POINTERS: [char; 5] = ['❯', '›', '▸', '➤', '►'];
const SIGNS: [char; 6] = ['❯', '>', '›', '!', '#', '&'];
const MARKS: [char; 6] = ['✔', '✓', '●', '○', '◉', '◯'];
const WAYS_OUT: [&str; 2] = ["esctocancel", "entertoconfirm"];
const LINES_OF_A_FOOT: usize = 4;
const ROWS_AFTER_A_LIST: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    Rests,
    Asks,
    Unclear,
}

fn without_gaps(text: &str) -> String {
    text.to_lowercase().split_whitespace().collect()
}

fn is_full_rule(line: &str) -> bool {
    let inner = line.trim_start().trim_start_matches(CORNERS);
    let ruled = inner.chars().take_while(|sign| RULES.contains(sign));
    ruled.count() >= LEAST_RULE
}

fn closes_a_box(line: &str) -> bool {
    line.trim_start().starts_with(['╰', '└'])
}

fn length(line: &str) -> usize {
    line.trim_end().chars().count()
}

fn rules(lines: &[String]) -> Vec<usize> {
    let full: Vec<usize> = lines
        .iter()
        .filter(|line| is_full_rule(line))
        .map(|line| length(line))
        .collect();
    let is_named = |line: &str| line.trim_end().ends_with(RULES) && full.contains(&length(line));
    let is_rule = |line: &str| is_full_rule(line) || is_named(line);
    (0..lines.len()).filter(|at| is_rule(&lines[*at])).collect()
}

fn unboxed(line: &str) -> String {
    let line = line.trim_end();
    match line.trim_start().strip_prefix(SIDES) {
        Some(inner) => inner.trim_end_matches(SIDES).trim_end().to_owned(),
        None => line.to_owned(),
    }
}

struct Row<'a> {
    indent: usize,
    text: &'a str,
}

impl<'a> Row<'a> {
    fn of(line: &'a str) -> Option<Self> {
        let text = line.trim_start();
        let indent = line.chars().count() - text.chars().count();
        (!text.is_empty()).then_some(Self { indent, text })
    }

    fn pointed_by(&self, pointer: char) -> Option<Self> {
        let text = self.text.strip_prefix(pointer)?.strip_prefix(' ')?;
        let inner = Row::of(text)?;
        Some(Self {
            indent: self.indent + 2 + inner.indent,
            text: inner.text,
        })
    }

    fn is_pointed_by(&self, pointer: char) -> bool {
        self.pointed_by(pointer).is_some()
    }

    fn begins_beside(&self, pointed: &Self, pointer: char) -> bool {
        let is_marked = pointed.text.starts_with(MARKS);
        let beside =
            self.indent == pointed.indent || is_marked && self.indent == pointed.indent + 2;
        beside && !self.text.starts_with(pointer)
    }
}

fn rows_after_a_list(lines: &[String]) -> Option<usize> {
    let rows: Vec<Row<'_>> = lines.iter().filter_map(|line| Row::of(line)).collect();
    POINTERS.iter().find_map(|pointer| {
        let mut pointed = rows.iter().filter_map(|row| row.pointed_by(*pointer));
        let (Some(only), None) = (pointed.next(), pointed.next()) else {
            return None;
        };
        let last = rows
            .iter()
            .rposition(|row| row.begins_beside(&only, *pointer) || row.is_pointed_by(*pointer))?;
        let is_a_list = rows.iter().any(|row| row.begins_beside(&only, *pointer));
        is_a_list.then(|| rows.len() - 1 - last)
    })
}

fn holds_a_list(lines: &[String]) -> bool {
    rows_after_a_list(lines).is_some()
}

fn ends_with_a_list(lines: &[String]) -> bool {
    let is_typed = lines.iter().any(|line| line.starts_with(POINTERS));
    !is_typed && rows_after_a_list(lines).is_some_and(|after| after <= ROWS_AFTER_A_LIST)
}

fn names_a_way_out(lines: &[String]) -> bool {
    let said: Vec<&String> = lines.iter().filter(|line| !line.is_empty()).collect();
    let foot = &said[said.len().saturating_sub(LINES_OF_A_FOOT)..];
    let foot: String = foot.iter().map(|line| without_gaps(line)).collect();
    WAYS_OUT.iter().any(|way| foot.contains(way))
}

fn takes_a_message(lines: &[String]) -> bool {
    let first = lines.iter().find_map(|line| Row::of(line));
    first.is_some_and(|row| row.text.starts_with(SIGNS))
}

pub struct Screen {
    lines: Vec<String>,
    rules: Vec<usize>,
    width: usize,
    is_a_box: bool,
}

impl Screen {
    pub fn of(lines: &[String]) -> Self {
        let rules = rules(lines);
        Self {
            lines: lines.iter().map(|line| unboxed(line)).collect(),
            width: rules
                .last()
                .map_or(0, |last| draft::width_of(&lines[*last])),
            is_a_box: rules.last().is_some_and(|last| closes_a_box(&lines[*last])),
            rules,
        }
    }

    fn below(&self) -> &[String] {
        match self.rules.last() {
            Some(last) => &self.lines[last + 1..],
            None => &[],
        }
    }

    fn between(&self) -> &[String] {
        match self.rules.as_slice() {
            [.., first, last] => &self.lines[first + 1..*last],
            [only] if self.is_a_box => &self.lines[..*only],
            _ => &[],
        }
    }

    pub fn reading(&self) -> Reading {
        if self.rules.is_empty() {
            return match names_a_way_out(&self.lines) || ends_with_a_list(&self.lines) {
                true => Reading::Asks,
                false => Reading::Unclear,
            };
        }
        let below = self.below();
        if holds_a_list(below) || names_a_way_out(below) {
            return Reading::Asks;
        }
        let between = self.between();
        if takes_a_message(between) {
            return Reading::Rests;
        }
        if holds_a_list(between) || names_a_way_out(between) {
            return Reading::Asks;
        }
        Reading::Unclear
    }

    pub fn question(&self) -> String {
        [self.between(), self.below()].concat().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    pub(super) fn screens(kind: &str) -> Vec<(String, Vec<String>)> {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../ade-ui/tests/fixtures/cli-screens");
        let mut found: Vec<(String, Vec<String>)> = fs::read_dir(folder.join(kind))
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                let text = fs::read_to_string(path).unwrap();
                (name, text.lines().map(str::to_owned).collect())
            })
            .collect();
        found.sort();
        found
    }

    fn read_as(kind: &str, wanted: Reading) {
        let screens = screens(kind);
        assert!(screens.len() >= 7, "{kind}: {}", screens.len());
        let wrong: Vec<(&str, Reading)> = screens
            .iter()
            .map(|(name, lines)| (name.as_str(), Screen::of(lines).reading()))
            .filter(|(_, reading)| *reading != wanted)
            .collect();
        assert!(wrong.is_empty(), "{kind}: {wrong:?}");
    }

    #[test]
    fn a_question_is_known_by_its_shape() {
        read_as("asks", Reading::Asks);
    }

    #[test]
    fn a_prompt_that_waits_for_a_message_is_no_question() {
        read_as("rests", Reading::Rests);
    }

    #[test]
    fn what_is_neither_is_not_guessed() {
        read_as("unclear", Reading::Unclear);
    }

    fn without_its_top(lines: &[String]) -> Vec<String> {
        let mut rules = rules(lines);
        rules.pop_if(|last| closes_a_box(&lines[*last]));
        let begin = rules.last().map_or(0, |last| last + 1);
        lines[begin..].to_vec()
    }

    const TOO_LONG_A_TAIL: [&str; 2] = ["2.1.351-theme", "2.1.358-theme"];

    #[test]
    fn a_question_whose_top_is_out_of_sight_is_known_by_its_list() {
        let mut missed = Vec::new();
        for (name, lines) in screens("asks") {
            let foot: Vec<String> = without_its_top(&lines)
                .iter()
                .map(|line| in_other_words(line))
                .collect();
            if Screen::of(&foot).reading() != Reading::Asks {
                missed.push(name);
            }
        }
        missed.retain(|name| !ONLY_BY_WORDS.contains(&name.as_str()));
        assert_eq!(missed, TOO_LONG_A_TAIL);
    }

    fn in_other_words(line: &str) -> String {
        line.chars()
            .map(|sign| match sign {
                'a'..='z' => 'ж',
                'A'..='Z' => 'Ж',
                other => other,
            })
            .collect()
    }

    const ONLY_BY_WORDS: [&str; 2] = [
        "composed-1.0-menu-in-the-place-of-the-prompt",
        "composed-menu-in-the-place-of-the-prompt",
    ];

    #[test]
    fn no_word_of_the_screen_is_needed() {
        for (kind, wanted) in [("asks", Reading::Asks), ("rests", Reading::Rests)] {
            for (name, lines) in screens(kind) {
                if ONLY_BY_WORDS.contains(&name.as_str()) {
                    continue;
                }
                let lines: Vec<String> = lines.iter().map(|line| in_other_words(line)).collect();
                assert_eq!(Screen::of(&lines).reading(), wanted, "{name}");
            }
        }
    }

    const FEET: [&str; 5] = [
        "enter to confirm · esc to cancel",
        "s to use this session only · enter to save · esc to cancel",
        "Esc to cancel · Tab to amend · ctrl+e to explain",
        "Enter to select · ↑/↓ to navigate · Esc to cancel",
        "Enter to select · Tab/Arrow keys to navigate · ctrl+g to edit in Vim · Esc to cancel",
    ];

    fn wrapped(text: &str, width: usize) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().unwrap();
            let is_full = last.chars().count() + 1 + word.chars().count() > width;
            match (last.is_empty(), is_full) {
                (true, _) => last.push_str(word),
                (false, false) => *last = format!("{last} {word}"),
                (false, true) => lines.push(word.to_owned()),
            }
        }
        lines
    }

    fn screen(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_owned()).collect()
    }

    #[test]
    fn a_long_message_on_the_screen_is_no_list() {
        let message = [
            "❯ fix the total of the basket and the",
            "  tests that go with it",
            "",
        ];
        let command = ["❯ git status", "  modified: cart.rs"];
        for lines in [message.as_slice(), command.as_slice()] {
            assert_eq!(Screen::of(&screen(lines)).reading(), Reading::Unclear);
        }
    }

    #[test]
    fn a_choice_of_claude_code_is_seen_at_every_width() {
        for foot in FEET {
            for width in 30..100 {
                let mut lines = screen(&["❯ 1. Yes", "2. No"]);
                lines.extend(wrapped(foot, width));
                let reading = Screen::of(&lines).reading();
                assert_eq!(reading, Reading::Asks, "{width}: {lines:?}");
            }
        }
    }

    #[test]
    fn a_prompt_of_claude_code_is_no_choice() {
        for lines in [
            [
                "❯",
                "────────",
                "⏵⏵ auto mode on (shift+tab to cycle) · ← for agents",
            ]
            .as_slice(),
            &["❯ press Esc to cancel", "────────", "⏵⏵ auto mode on"],
            &[
                "❯ press Esc to",
                "cancel",
                "──── harbor ──",
                "⏵⏵ auto mode on (shift+tab to",
                "cycle)",
            ],
            &["│ ❯ press Esc to cancel │", "╰────────╯", "? for shortcuts"],
            &[
                "✻ Thinking… (esc to interrupt)",
                "❯",
                "Opus 5.6 · 40% context",
            ],
            &["/model   Switch model (currently Opus 5.6)"],
        ] {
            let reading = Screen::of(&screen(lines)).reading();
            assert_ne!(reading, Reading::Asks, "{lines:?}");
        }
    }
}
