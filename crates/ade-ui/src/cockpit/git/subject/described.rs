mod intent;
mod secret;

use ade_core::stays_here::stays_here;

use super::{FEWEST_WORDS, shortened};

const FENCES: [&str; 2] = ["```", "~~~"];
const NOT_PROSE: [char; 3] = ['#', '|', '<'];
const QUOTED: [char; 2] = ['>', ' '];
const ITEMS: [&str; 3] = ["- ", "* ", "+ "];
const NUMBERED: [&str; 2] = [". ", ") "];
const TICKS: [&str; 3] = ["[ ] ", "[x] ", "[X] "];
const CODE: char = '`';
const BOLD: &str = "**";
const STRESSED: [&str; 3] = [BOLD, "__", "~~"];
const STAR: char = '*';
const LOW_LINE: char = '_';
const LINK: char = '[';
const LEADS: &str = "](";
const LED: char = ')';
const PICTURE: char = '!';
const CLOSES: [char; 4] = ['.', '!', '?', '…'];
const INTRODUCES: [&str; 6] = ["e.g.", "i.e.", "vs.", "напр.", "т.е.", "т. е."];
const NUMBERS: [&str; 1] = ["no."];
const AND_SO_ON: [&str; 6] = ["etc.", "т.д.", "т. д.", "т.п.", "т. п.", "т.б."];
const COMMENT: char = '#';
const ORDERS_OF_GIT: [&str; 3] = ["fixup!", "squash!", "amend!"];
const ASKS: char = '?';
const LEADS_IN: char = ':';
const PARTS: [char; 5] = [',', ':', ';', '—', '–'];
const DASH: &str = " - ";
const BEFORE_A_NAME: [char; 3] = ['(', '"', '\''];
const AFTER_A_NAME: [char; 8] = ['.', ',', ':', ';', ')', '"', '\'', '!'];
const FOLDER: char = '/';
const EMPTY_AT_MOST: usize = 3;
const EMPTY: [&str; 66] = [
    "done",
    "all",
    "set",
    "fixed",
    "it",
    "ready",
    "finished",
    "complete",
    "completed",
    "ok",
    "okay",
    "sure",
    "thing",
    "got",
    "great",
    "perfect",
    "of",
    "course",
    "certainly",
    "absolutely",
    "yes",
    "hi",
    "hello",
    "hey",
    "there",
    "good",
    "morning",
    "afternoon",
    "evening",
    "thanks",
    "thank",
    "you",
    "alright",
    "understood",
    "готово",
    "всё",
    "все",
    "сделано",
    "исправлено",
    "ок",
    "окей",
    "хорошо",
    "конечно",
    "отлично",
    "понял",
    "поняла",
    "понятно",
    "да",
    "привет",
    "здравствуйте",
    "добрый",
    "день",
    "доброе",
    "утро",
    "вечер",
    "спасибо",
    "буду",
    "краток",
    "дайын",
    "бәрі",
    "жасалды",
    "орындалды",
    "сәлем",
    "жарайды",
    "әрине",
    "рақмет",
];

fn is_a_heading(line: &str) -> bool {
    let inside = line.strip_prefix(BOLD).and_then(|it| it.strip_suffix(BOLD));
    inside.is_some_and(|inside| !inside.contains(BOLD) && !inside.trim_end().ends_with(CLOSES))
}

fn item(line: &str) -> &str {
    let line = line.trim_start_matches(QUOTED);
    let after_a_number = line.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let numbered = NUMBERED
        .iter()
        .find_map(|sign| after_a_number.strip_prefix(sign))
        .filter(|_| after_a_number.len() < line.len());
    let marked = ITEMS.iter().find_map(|mark| line.strip_prefix(mark));
    let rest = numbered.or(marked).unwrap_or(line).trim_start();
    let ticked = TICKS.iter().find_map(|tick| rest.strip_prefix(tick));
    ticked.unwrap_or(rest)
}

fn without_links(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(LINK) {
        let link = after.split_once(LEADS).and_then(|(words, tail)| {
            let (_, tail) = tail.split_once(LED)?;
            (!words.contains(LINK)).then_some((words, tail))
        });
        match link {
            Some((words, tail)) => {
                plain.push_str(before.strip_suffix(PICTURE).unwrap_or(before));
                plain.push_str(words);
                rest = tail;
            }
            None => {
                plain.push_str(before);
                plain.push(LINK);
                rest = after;
            }
        }
    }
    plain + rest
}

fn without_stress(text: &str) -> String {
    let bare = STRESSED
        .iter()
        .fold(text.to_owned(), |text, mark| text.replace(mark, ""));
    let letters: Vec<char> = bare.chars().collect();
    let beside = |at: usize| {
        let before = at.checked_sub(1).and_then(|at| letters.get(at));
        [before, letters.get(at + 1)]
    };
    let is_in_a_word = |at: usize| {
        let mut sides = beside(at).into_iter();
        sides.all(|side| side.is_some_and(|it| it.is_alphanumeric()))
    };
    let is_between_words = |at: usize| {
        let mut sides = beside(at).into_iter();
        sides.all(|side| side.is_some_and(|it| it.is_whitespace()))
    };
    let kept = letters
        .iter()
        .enumerate()
        .filter(|(at, letter)| match **letter {
            STAR => is_in_a_word(*at) || is_between_words(*at),
            LOW_LINE => is_in_a_word(*at),
            _ => true,
        });
    kept.map(|(_, letter)| letter).collect()
}

fn unmarked(line: &str) -> String {
    let is_paired = line.matches(CODE).count().is_multiple_of(2);
    let parts = line.split(CODE).enumerate();
    let parts = parts.map(|(at, part)| match is_paired && !at.is_multiple_of(2) {
        true => part.to_owned(),
        false => without_stress(&without_links(part)),
    });
    parts.collect()
}

fn prose(answer: &str) -> Vec<String> {
    let mut fenced = false;
    let lines = answer.lines().filter_map(|line| {
        let line = line.trim();
        if FENCES.iter().any(|fence| line.starts_with(fence)) {
            fenced = !fenced;
            return None;
        }
        let is_read = !fenced && !line.starts_with(NOT_PROSE) && !is_a_heading(line);
        is_read.then(|| unmarked(item(line)))
    });
    lines.collect()
}

fn is_cut_short(before: &str, shorts: &[&str]) -> bool {
    let closes = |short: &&str| {
        let earlier = before.strip_suffix(*short);
        earlier.is_some_and(|earlier| !earlier.ends_with(char::is_alphanumeric))
    };
    shorts.iter().any(closes)
}

fn ends_a_sentence(before: &str, after: &str) -> bool {
    let before = before.to_lowercase();
    let next = after.trim_start();
    if next.is_empty() {
        true
    } else if is_cut_short(&before, &INTRODUCES) {
        false
    } else if is_cut_short(&before, &NUMBERS) {
        !next.starts_with(|letter: char| letter.is_ascii_digit())
    } else if is_cut_short(&before, &AND_SO_ON) {
        next.starts_with(char::is_uppercase)
    } else {
        !next.starts_with(char::is_lowercase)
    }
}

fn close_of(text: &str) -> usize {
    let closes = text.char_indices().filter(|(_, it)| CLOSES.contains(it));
    let mut ends = closes.map(|(at, letter)| at + letter.len_utf8());
    let is_an_end = |end: &usize| {
        let (before, after) = text.split_at(*end);
        let is_apart = after.is_empty() || after.starts_with(char::is_whitespace);
        is_apart && ends_a_sentence(before, after)
    };
    ends.find(is_an_end).unwrap_or(text.len())
}

fn sentences(line: &str) -> impl Iterator<Item = &str> {
    let mut rest = line;
    std::iter::from_fn(move || {
        let text = rest.trim_start();
        let (sentence, after) = text.split_at(close_of(text));
        rest = after;
        (!sentence.is_empty()).then_some(sentence)
    })
}

fn says_nothing(clause: &str) -> bool {
    let plain = clause.to_lowercase();
    let words = plain.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.len() <= EMPTY_AT_MOST && words.iter().all(|word| EMPTY.contains(word))
}

fn parted(text: &str) -> Option<(&str, &str)> {
    match (text.split_once(PARTS), text.split_once(DASH)) {
        (Some(sign), Some(dash)) if dash.0.len() < sign.0.len() => Some(dash),
        (sign, dash) => sign.or(dash),
    }
}

fn telling(sentence: &str) -> Option<&str> {
    let sentence = sentence.trim_end();
    if sentence.ends_with([ASKS, LEADS_IN]) {
        return None;
    }
    let mut rest = sentence.trim_end_matches(CLOSES).trim_end();
    while let Some((clause, after)) = parted(rest) {
        if !says_nothing(clause) {
            break;
        }
        rest = after.trim_start();
    }
    let tells = rest.split_whitespace().count() >= FEWEST_WORDS && !says_nothing(rest);
    tells.then_some(rest)
}

fn is_of_the_commit(word: &str, changed: &[&str]) -> bool {
    let name = word.trim_start_matches(BEFORE_A_NAME);
    let name = name.trim_end_matches(AFTER_A_NAME);
    let is_it = |path: &&str| *path == name || path.rsplit(FOLDER).next() == Some(name);
    changed.iter().any(is_it)
}

fn beside_its_own_files(told: &str, changed: &[&str]) -> String {
    let words = told.split_whitespace();
    let others = words.filter(|word| !is_of_the_commit(word, changed));
    others.collect::<Vec<_>>().join(" ")
}

fn is_read_by_git(line: &str) -> bool {
    let plain = line.to_lowercase();
    line.starts_with(COMMENT) || ORDERS_OF_GIT.iter().any(|order| plain.starts_with(order))
}

fn may_leave(told: &str, changed: &[&str]) -> bool {
    let others = beside_its_own_files(told, changed);
    !stays_here(&others) && !secret::may_be_in(&others)
}

pub(super) fn described(answer: &str, changed: &[&str]) -> Option<String> {
    let lines = prose(answer);
    let mut all = lines.iter().flat_map(|line| sentences(line));
    let told = all.find_map(telling)?;
    let is_done = !intent::is_an_intention_or_an_offer(told);
    if !is_done || is_read_by_git(told) || !may_leave(told, changed) {
        return None;
    }
    let words: Vec<&str> = told.split_whitespace().collect();
    shortened(&words)
}

#[cfg(test)]
mod tests;
