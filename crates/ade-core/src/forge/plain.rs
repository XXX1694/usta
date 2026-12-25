use crate::asked::is_plain;

pub const LONGEST_NAME: usize = 200;
const CUT: char = '…';
const NOTE_BEGINS: &str = "<!--";
const NOTE_ENDS: &str = "-->";
const LEADS_NOWHERE: [&str; 2] = ["#", "<>"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Uncovered {
    pub text: String,
    pub hid_something: bool,
}

pub fn plain(text: &str) -> String {
    text.chars().filter(|mark| is_plain(*mark)).collect()
}

pub fn named(text: &str) -> String {
    let words: Vec<String> = text
        .split_whitespace()
        .map(plain)
        .filter(|word| !word.is_empty())
        .collect();
    let name = words.join(" ");
    if name.chars().count() <= LONGEST_NAME {
        return name;
    }
    let mut short: String = name.chars().take(LONGEST_NAME - 1).collect();
    short.push(CUT);
    short
}

fn without_notes(text: &str) -> String {
    let mut seen = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, hidden)) = rest.split_once(NOTE_BEGINS) {
        seen.push_str(before);
        rest = hidden.split_once(NOTE_ENDS).map_or("", |(_, after)| after);
    }
    seen.push_str(rest);
    seen
}

fn is_a_hidden_line(line: &str) -> bool {
    let line = line.trim_start();
    let target = line
        .strip_prefix('[')
        .and_then(|rest| rest.split_once("]:"))
        .map(|(_, target)| target.trim_start());
    target.is_some_and(|target| {
        let mut after = LEADS_NOWHERE
            .iter()
            .filter_map(|it| target.strip_prefix(it));
        after.any(|after| after.is_empty() || after.starts_with(char::is_whitespace))
    })
}

pub fn uncovered(text: &str) -> Uncovered {
    let text = text.replace("\r\n", "\n");
    let shown = plain(&without_notes(&text));
    let lines: Vec<&str> = shown
        .lines()
        .filter(|line| !is_a_hidden_line(line))
        .collect();
    let shown = lines.join("\n");
    Uncovered {
        hid_something: shown.trim_end() != text.trim_end(),
        text: shown.trim().to_owned(),
    }
}
