use regex::{Regex, RegexBuilder};

const ALWAYS: &str = "[]\\^$.*~/";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Magic {
    Usual,
    Very,
    Never,
}

fn is_lone_in_rust(letter: char) -> bool {
    "(){}|+?".contains(letter)
}

pub(crate) fn pattern(written: &str) -> Option<Regex> {
    let (mut made, mut magic) = (String::new(), Magic::Usual);
    let (mut is_case_blind, mut is_in_a_set, mut is_counting) = (false, false, false);
    let mut letters = written.chars().peekable();
    while let Some(letter) = letters.next() {
        if is_in_a_set {
            is_in_a_set = letter != ']';
            made.push(letter);
            if letter == '\\'
                && let Some(next) = letters.next()
            {
                made.push(next);
            }
            continue;
        }
        if letter != '\\' {
            match magic {
                Magic::Never => made.push_str(&regex::escape(&letter.to_string())),
                Magic::Very if matches!(letter, '<' | '>') => made.push_str(r"\b"),
                Magic::Very if letter == '=' => made.push('?'),
                Magic::Usual if letter == '}' && is_counting => {
                    is_counting = false;
                    made.push(letter);
                }
                Magic::Usual if is_lone_in_rust(letter) => {
                    made.push('\\');
                    made.push(letter);
                }
                _ => {
                    is_in_a_set = letter == '[' && letters.clone().any(|next| next == ']');
                    match letter == '[' && !is_in_a_set {
                        true => made.push_str(r"\["),
                        false => made.push(letter),
                    }
                }
            }
            continue;
        }
        let next = letters.next()?;
        match next {
            'v' => magic = Magic::Very,
            'V' => magic = Magic::Never,
            'm' => magic = Magic::Usual,
            'c' => is_case_blind = true,
            'C' => is_case_blind = false,
            '<' | '>' => made.push_str(r"\b"),
            '=' => made.push('?'),
            'h' => made.push_str("[A-Za-z_]"),
            'a' => made.push_str("[A-Za-z]"),
            'l' => made.push_str("[a-z]"),
            'u' => made.push_str("[A-Z]"),
            'x' => made.push_str("[0-9A-Fa-f]"),
            'd' | 'D' | 's' | 'S' | 'w' | 'W' | 'n' | 't' | 'r' => {
                made.push('\\');
                made.push(next);
            }
            next if is_lone_in_rust(next) && magic == Magic::Usual => {
                is_counting = next == '{';
                made.push(next);
            }
            next => made.push_str(&regex::escape(&next.to_string())),
        }
    }
    let mut builder = RegexBuilder::new(&made);
    builder.multi_line(true).case_insensitive(is_case_blind);
    builder.build().ok()
}

pub(crate) fn of_a_word(word: &str) -> String {
    let mut made = String::from(r"\<");
    for letter in word.chars() {
        if ALWAYS.contains(letter) {
            made.push('\\');
        }
        made.push(letter);
    }
    made + r"\>"
}

pub(crate) fn split_by(written: &str, mark: char) -> Vec<String> {
    let (mut parts, mut part) = (Vec::new(), String::new());
    let mut letters = written.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\\' => match letters.next() {
                Some(next) if next == mark => part.push(mark),
                Some(next) => part.extend(['\\', next]),
                None => part.push('\\'),
            },
            letter if letter == mark => parts.push(std::mem::take(&mut part)),
            letter => part.push(letter),
        }
    }
    parts.push(part);
    parts
}

pub(crate) fn put_instead(found: &regex::Captures<'_>, with: &str) -> String {
    let group = |number: usize| found.get(number).map_or("", |group| group.as_str());
    let mut made = String::new();
    let mut letters = with.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '&' => made.push_str(group(0)),
            '\\' => match letters.next() {
                Some('r' | 'n') => made.push('\n'),
                Some('t') => made.push('\t'),
                Some(next) => match next.to_digit(10) {
                    Some(number) => made.push_str(group(number as usize)),
                    None => made.push(next),
                },
                None => made.push('\\'),
            },
            letter => made.push(letter),
        }
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_of_vim_finds_what_vim_finds() {
        for (written, text, wanted) in [
            ("one", "a one b", Some("one")),
            (r"\<on\>", "one on", Some("on")),
            ("f(x)", "f(x)", Some("f(x)")),
            (r"\(ab\)\+", "ababc", Some("abab")),
            (r"a\|b", "xb", Some("b")),
            ("a|b", "xa|b", Some("a|b")),
            (r"\v(ab)+", "ababc", Some("abab")),
            (r"\v<on>", "one on", Some("on")),
            (r"colou\=r", "color", Some("color")),
            (r"[0-9]\{2}", "a1b23", Some("23")),
            (r"\V[a]", "xa[a]", Some("[a]")),
            ("[", "a[b", Some("[")),
            (r"\cone", "ONE", Some("ONE")),
            ("one", "ONE", None),
            ("^b", "a\nb", Some("b")),
            (
                "\u{446}\u{435}\\w*",
                "\u{446}\u{435}\u{43d}\u{430}!",
                Some("\u{446}\u{435}\u{43d}\u{430}"),
            ),
        ] {
            let found = pattern(written).unwrap();
            let found = found.find(text).map(|found| found.as_str());
            assert_eq!(found, wanted, "{written}");
        }
        assert!(pattern(r"\(a").is_none());
    }

    #[test]
    fn a_word_is_sought_as_it_is() {
        assert_eq!(of_a_word("a.b"), r"\<a\.b\>");
        assert_eq!(split_by(r"a\/b/c/g", '/'), ["a/b", "c", "g"]);
    }
}
