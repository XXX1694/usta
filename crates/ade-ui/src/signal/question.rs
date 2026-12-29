use ade_core::asked::revealed;

const CLOSERS: [char; 10] = ['*', '_', '~', '"', '\'', '»', '”', '’', ')', ']'];
const ASKS: [char; 3] = ['?', '？', '؟'];
const FENCES: [&str; 2] = ["```", "~~~"];
const BULLETS: [&str; 3] = ["- ", "* ", "+ "];
const NUMBERED: [&str; 2] = [". ", ") "];
const HEADING: char = '#';
const STAR: char = '*';
const SLANT: char = '_';
const LONGEST: usize = 240;

fn is_in_a_block_of_code(text: &str) -> bool {
    let is_fence = |line: &&str| {
        FENCES
            .iter()
            .any(|fence| line.trim_start().starts_with(fence))
    };
    text.lines().filter(is_fence).count() % 2 == 1
}

fn is_around(letter: char) -> bool {
    letter.is_whitespace() || CLOSERS.contains(&letter)
}

pub(super) fn ends_with_a_question(text: &str) -> bool {
    let end = text.trim_end_matches(is_around);
    let last = end.lines().next_back().unwrap_or_default();
    let is_quoted = last.trim_start().starts_with('>');
    let is_shell = last.starts_with("    ") || last.starts_with('\t');
    end.ends_with(ASKS) && !is_quoted && !is_shell && !is_in_a_block_of_code(end)
}

fn is_an_item_of_a_list(line: &str) -> bool {
    let after_digits = line.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let is_numbered =
        after_digits.len() < line.len() && NUMBERED.iter().any(|end| after_digits.starts_with(end));
    BULLETS.iter().any(|bullet| line.starts_with(bullet)) || is_numbered
}

fn in_and_out_of_code(line: &str) -> Option<Vec<(char, bool)>> {
    let mut is_code = false;
    let mut letters = Vec::with_capacity(line.len());
    for letter in line.chars() {
        match letter {
            '`' => is_code = !is_code,
            letter => letters.push((letter, is_code)),
        }
    }
    (!is_code).then_some(letters)
}

fn without_marks(line: &str) -> Option<String> {
    let letters = in_and_out_of_code(line)?;
    let is_star = |at: usize| letters.get(at) == Some(&(STAR, false));
    let is_blank = |at: usize| {
        letters
            .get(at)
            .is_none_or(|(letter, _)| letter.is_whitespace())
    };
    let mut plain = String::with_capacity(line.len());
    let (mut at, mut is_bold) = (0, false);
    while let Some((letter, is_code)) = letters.get(at).copied() {
        if is_star(at) && is_star(at + 1) {
            let leans = match is_bold {
                true => at > 0 && !is_blank(at - 1),
                false => !is_blank(at + 2),
            };
            if !leans {
                return None;
            }
            is_bold = !is_bold;
            at += 2;
            continue;
        }
        if letter == STAR && !is_code {
            return None;
        }
        plain.push(letter);
        at += 1;
    }
    (!is_bold).then(|| plain.trim().to_owned())
}

fn without_a_slant(phrase: &str) -> &str {
    let inside = phrase
        .strip_prefix(SLANT)
        .and_then(|rest| rest.strip_suffix(SLANT));
    inside
        .filter(|inside| !inside.contains(SLANT))
        .unwrap_or(phrase)
}

fn without_a_heading(line: &str) -> &str {
    let after = line.trim_start_matches(HEADING);
    let is_a_heading = after.len() < line.len() && after.starts_with(char::is_whitespace);
    match is_a_heading {
        true => after.trim_start(),
        false => line,
    }
}

pub(super) fn asked(text: &str) -> Option<String> {
    if !ends_with_a_question(text) {
        return None;
    }
    let end = text.trim_end_matches(is_around);
    let closed = text[end.len()..]
        .chars()
        .take_while(|letter| CLOSERS.contains(letter));
    let closed = end.len() + closed.map(char::len_utf8).sum::<usize>();
    let line = without_a_heading(text[..closed].lines().next_back()?.trim_start());
    if is_an_item_of_a_list(line) {
        return None;
    }
    let phrase = without_marks(without_a_slant(line))?;
    let fits = !phrase.is_empty() && phrase.chars().count() <= LONGEST;
    fits.then(|| revealed(&phrase).into_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::*;

    const TALKS: &str = "USTA_TALKS";

    fn answers_that_end_a_turn(talk: &str) -> Vec<String> {
        let (mut answers, mut last) = (Vec::new(), None);
        for said in talk
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
        {
            let said: Value = said;
            let content = &said["message"]["content"];
            let parts = content.as_array().into_iter().flatten();
            let kind_of = |part: &Value| part["type"].as_str().unwrap_or_default().to_owned();
            match said["type"].as_str() {
                _ if said["isSidechain"] == true => {}
                Some("assistant") => {
                    for part in parts {
                        match kind_of(part).as_str() {
                            "text" => last = part["text"].as_str().map(str::to_owned),
                            "tool_use" => last = None,
                            _ => {}
                        }
                    }
                }
                Some("user") => {
                    let mut kinds = parts.map(kind_of);
                    if content.is_string() || kinds.any(|kind| kind == "text") {
                        answers.extend(last.take());
                    }
                }
                _ => {}
            }
        }
        answers.extend(last);
        answers
    }

    fn talks_in(folder: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            match path.is_dir() {
                true => talks_in(&path, found),
                false if path.extension().is_some_and(|kind| kind == "jsonl") => found.push(path),
                false => {}
            }
        }
    }

    #[test]
    fn an_answer_ends_a_turn_when_the_person_writes_next_and_no_tool_ran_after_it() {
        let said = |who: &str, content: Value| {
            json!({ "type": who, "message": { "content": content } }).to_string()
        };
        let text = |text: &str| json!([{ "type": "text", "text": text }]);
        let talk = [
            said("user", json!("Go")),
            said("assistant", text("Shall I look first?")),
            said("assistant", json!([{ "type": "tool_use", "name": "Read" }])),
            said("user", json!([{ "type": "tool_result", "content": "?" }])),
            said("user", json!("Stop")),
            said("assistant", text("It is done.")),
            said("user", text("And the rest")),
            json!({ "type": "assistant", "isSidechain": true, "message": { "content": text("Mine?") } })
                .to_string(),
            said("assistant", text("Which of the two?")),
        ];
        let answers = answers_that_end_a_turn(&talk.join("\n"));
        assert_eq!(answers, ["It is done.", "Which of the two?"]);
    }

    #[test]
    #[ignore = "a meter: it reads the talks of the folder named in USTA_TALKS and judges nothing"]
    fn the_answers_of_real_talks_that_count_as_questions_are_listed() {
        let Some(folder) = std::env::var_os(TALKS) else {
            return;
        };
        let mut talks = Vec::new();
        talks_in(Path::new(&folder), &mut talks);
        let read = talks
            .iter()
            .filter_map(|talk| fs::read_to_string(talk).ok());
        let answers: Vec<String> = read
            .flat_map(|talk| answers_that_end_a_turn(&talk))
            .collect();
        let asking = answers.iter().filter(|answer| ends_with_a_question(answer));
        let lines: Vec<&str> = asking
            .filter_map(|answer| answer.lines().next_back())
            .collect();
        for line in &lines {
            println!("{line}");
        }
        let (asking, all, talks) = (lines.len(), answers.len(), talks.len());
        println!("{asking} of {all} answers that end a turn count as a question, in {talks} talks");
    }

    #[test]
    fn what_is_asked_is_the_last_line_as_it_was_written() {
        for (text, question) in [
            ("Что сделать вместо этого?", "Что сделать вместо этого?"),
            (
                "Не стал. Что сделать **вместо этого?**",
                "Не стал. Что сделать вместо этого?",
            ),
            (
                "I did not run it.\n\nWhat should I do instead?\n",
                "What should I do instead?",
            ),
            ("Done.\n\n**Продолжить?**", "Продолжить?"),
            ("_Продолжить?_", "Продолжить?"),
            ("He asked «Готово?»", "He asked «Готово?»"),
            ("Rename `__init__` too?", "Rename __init__ too?"),
            ("Delete `*.log` files?", "Delete *.log files?"),
            ("Run `rm -rf build/*`?", "Run rm -rf build/*?"),
            ("Use the glob `src/**/*.rs`?", "Use the glob src/**/*.rs?"),
            (
                "Ok to delete the old migrations (e.g. 001_init.sql)?",
                "Ok to delete the old migrations (e.g. 001_init.sql)?",
            ),
            (
                "Run it with Node 20, i.e. the LTS, or with 22?",
                "Run it with Node 20, i.e. the LTS, or with 22?",
            ),
            (
                "## Which one (the first or the second?)",
                "Which one (the first or the second?)",
            ),
            ("#58 merge it?", "#58 merge it?"),
            ("#1 or #2?", "#1 or #2?"),
            ("###   Push it?", "Push it?"),
            ("已完成。继续吗？", "已完成。继续吗？"),
            ("Push to ma\u{202e}in?", "Push to ma⟨U+202E⟩in?"),
        ] {
            assert_eq!(asked(text).as_deref(), Some(question), "{text}");
        }
    }

    #[test]
    fn a_question_that_cannot_be_told_whole_is_not_put_into_other_words() {
        let long = format!("{} or not?", "very ".repeat(60));
        for unsure in [
            "Готово.",
            long.as_str(),
            "Use the glob src/**/*.rs?",
            "Is it 2 ** 3 ** 4?",
            "Is *this* the one?",
            "Push it, or\n- open a PR?",
            "Which one?\n1. Fast\n2. Safe?",
            "Run `npm test?",
        ] {
            assert_eq!(asked(unsure), None, "{unsure}");
        }
    }

    #[test]
    fn only_the_very_end_of_an_answer_asks() {
        for asks in [
            "Что сделать вместо этого?",
            "I did not run it. What should I do instead?\n",
            "**Продолжить?**",
            "Which one (the first or the second?)",
            "He asked «Готово?»",
            "Look at `total?` first. Shall I go on?  \n\n",
            "```sh\nls\n```\nRun it?",
        ] {
            assert!(ends_with_a_question(asks), "{asks}");
        }
        for rests in [
            "",
            "?!",
            "Готово.",
            "Why? Because it was slow.",
            "What should I do?\n\n1. Nothing\n2. Everything",
            "The type is `Option<u8>?`",
            "```\nis it so?\n```",
            "```\nis it so?",
            "They wrote:\n> is it done?",
            "Like this:\n\n    ready?",
        ] {
            assert!(!ends_with_a_question(rests), "{rests}");
        }
    }
}
