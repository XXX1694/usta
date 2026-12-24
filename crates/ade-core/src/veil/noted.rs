use std::env;
use std::sync::OnceLock;

use super::scrubbed;

const LONGEST: usize = 240;
const LONGEST_NAME: usize = 40;
const SHORTEST_PERSON: usize = 3;
const HIDDEN: &str = "…";
const PLACE: &str = "<path>";
const PERSON: &str = "<name>";
const BRANCH: &str = "<branch>";
const ARROW: &str = " -> ";
const QUOTES: [char; 3] = ['"', '\'', '`'];
const BEFORE_A_QUOTE: [char; 8] = ['(', '[', '{', '<', '=', ':', ',', '|'];
const ENDS_OF_A_PLACE: [&str; 3] = [": ", ", ", " ("];
const WORDS_OF_RUST: [&str; 4] = ["Err", "Ok", "None", "Some"];

pub fn noted(text: &str) -> String {
    clean(text, is_a_plain_name)
}

pub fn panicked(text: &str) -> String {
    clean(text, is_of_rust)
}

fn clean(text: &str, may_stay: fn(&str) -> bool) -> String {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let first = lines.next().unwrap_or_default();
    let first = first.replace(char::is_control, " ");
    let quiet = without_quotes(without_a_body(&first), may_stay);
    let quiet = without_branches(&without_places(&quiet));
    let quiet = without_people(&scrubbed(&quiet), people());
    let mut told: String = quiet.chars().take(LONGEST).collect();
    if told.len() < quiet.len() {
        told.push_str(HIDDEN);
    }
    match lines.count() {
        0 => told,
        1 => format!("{told} (1 more line)"),
        more => format!("{told} ({more} more lines)"),
    }
}

fn is_of_rust(quoted: &str) -> bool {
    WORDS_OF_RUST.contains(&quoted) || (quoted.contains("::") && is_a_plain_name(quoted))
}

fn is_a_plain_name(quoted: &str) -> bool {
    let is_plain = |letter: char| letter.is_ascii_alphanumeric() || "_.:<>()-".contains(letter);
    quoted.len() <= LONGEST_NAME && quoted.chars().all(is_plain)
}

fn without_a_body(line: &str) -> &str {
    let body = ["{\"", "[{", "<html", "<!"];
    let starts = body.iter().filter_map(|start| line.find(start)).min();
    starts.map_or(line, |at| &line[..at])
}

fn without_quotes(line: &str, may_stay: fn(&str) -> bool) -> String {
    let mut told = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(QUOTES) {
        let before = rest[..at].chars().last().or(told.chars().last());
        let opens = before.is_none_or(|it| it.is_whitespace() || BEFORE_A_QUOTE.contains(&it));
        let quote = &rest[at..=at];
        let inside = &rest[at + 1..];
        told.push_str(&rest[..=at]);
        rest = inside;
        if !opens {
            continue;
        }
        let end = closing(inside, quote);
        let quoted = &inside[..end.unwrap_or(inside.len())];
        let is_a_value = before.is_some_and(|it| it == '=' || it == ':');
        told.push_str(match may_stay(quoted) && !is_a_value {
            true => quoted,
            false => HIDDEN,
        });
        told.push_str(if end.is_some() { quote } else { "" });
        rest = end.map_or("", |end| &inside[end + 1..]);
    }
    told.push_str(rest);
    told
}

fn closing(inside: &str, quote: &str) -> Option<usize> {
    let mut found = inside.match_indices(quote).map(|(at, _)| at);
    found.find(|at| !inside[..*at].ends_with('\\'))
}

fn without_places(line: &str) -> String {
    let mut told = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = starts_a_place(rest, told.chars().last()) {
        told.push_str(&rest[..at]);
        told.push_str(PLACE);
        let place = &rest[at..];
        let ends = ENDS_OF_A_PLACE.iter().filter_map(|end| place.find(end));
        rest = ends.min().map_or("", |end| &place[end..]);
    }
    told.push_str(rest);
    told
}

fn starts_a_place(line: &str, before: Option<char>) -> Option<usize> {
    let is_apart = |it: char| it.is_whitespace() || QUOTES.contains(&it) || "(=[".contains(it);
    line.match_indices('/').find_map(|(slash, _)| {
        let at = match line[..slash].ends_with('~') {
            true => slash - 1,
            false => slash,
        };
        let word = line[at..].split(char::is_whitespace).next()?;
        let deep = word.matches('/').count() > 1 || at < slash;
        let before = line[..at].chars().last().or(before);
        (deep && before.is_none_or(is_apart)).then_some(at)
    })
}

fn without_branches(line: &str) -> String {
    let Some((before, after)) = line.split_once(ARROW) else {
        return line.to_owned();
    };
    let kept = before.trim_end().rsplit_once(char::is_whitespace);
    let rest = after.trim_start().split_once(char::is_whitespace);
    format!(
        "{} {BRANCH}{ARROW}{BRANCH} {}",
        kept.map_or("", |found| found.0),
        rest.map_or("", |found| found.1)
    )
}

fn people() -> &'static [String] {
    static PEOPLE: OnceLock<Vec<String>> = OnceLock::new();
    PEOPLE.get_or_init(|| {
        let home = env::home_dir();
        let home = home.as_deref().and_then(|home| home.file_name());
        let user = env::var_os("USER");
        let names = [home.map(ToOwned::to_owned), user, computer()];
        names
            .into_iter()
            .flatten()
            .filter_map(|name| name.into_string().ok())
            .map(|name| name.trim_end_matches(".local").to_owned())
            .filter(|name| name.chars().count() >= SHORTEST_PERSON)
            .collect()
    })
}

fn computer() -> Option<std::ffi::OsString> {
    use std::os::unix::ffi::OsStringExt as _;

    let mut name = vec![0_u8; 256];
    let read = unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len()) };
    let end = name.iter().position(|byte| *byte == 0)?;
    name.truncate(end);
    (read == 0).then(|| std::ffi::OsString::from_vec(name))
}

fn without_people(line: &str, people: &[String]) -> String {
    people.iter().fold(line.to_owned(), |line, name| {
        let mut told = String::with_capacity(line.len());
        let mut rest = line.as_str();
        while let Some(at) = rest.find(name.as_str()) {
            let (before, after) = (&rest[..at], &rest[at + name.len()..]);
            let is_a_word = !before.ends_with(char::is_alphanumeric)
                && !after.starts_with(char::is_alphanumeric);
            told.push_str(before);
            told.push_str(if is_a_word { PERSON } else { name });
            rest = after;
        }
        told.push_str(rest);
        told
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_the_journal_keeps_what_happened_and_nothing_of_the_person() {
        for (said, clean) in [
            (
                "opening /Users/anna/My Secret Shop/usta.db: sqlite: disk I/O error",
                "opening <path>: sqlite: disk I/O error",
            ),
            ("/Volumes/work/Тайный проект", "<path>"),
            ("~/shop", "<path>"),
            (
                "Os { code: 2, kind: NotFound, message: \"No such file\" }",
                "Os { code: 2, kind: NotFound, message: \"…\" }",
            ),
            (
                "error: pathspec 'plan for anna.md' did not match",
                "error: pathspec '…' did not match",
            ),
            ("unknown field `colour`", "unknown field `colour`"),
            (
                "the server said {\"text\":\"my words\"}",
                "the server said ",
            ),
            ("it's the agents' turn", "it's the agents' turn"),
            ("an open 'quote of my words", "an open '…"),
            (
                "! [rejected] payroll -> payroll (fetch first)",
                "! [rejected] <branch> -> <branch> (fetch first)",
            ),
            ("red \u{1b}[31mwords\u{7}", "red  [31mwords "),
            ("first\nlet total = 42;\nlet b = 1;", "first (2 more lines)"),
            (
                "/compact or /clear, 3/4 done",
                "/compact or /clear, 3/4 done",
            ),
        ] {
            assert_eq!(noted(said), clean);
        }
        assert_eq!(noted(&"я ".repeat(400)).chars().count(), LONGEST + 1);
    }

    #[test]
    fn a_panic_does_not_quote_the_text_it_was_about() {
        for (said, clean) in [
            (
                "called `Option::unwrap()` on a `None` value",
                "called `Option::unwrap()` on a `None` value",
            ),
            (
                "byte index 3 is out of bounds of `hunter2`",
                "byte index 3 is out of bounds of `…`",
            ),
            (
                "end byte index 5 is not a char boundary; it is inside 'я' (bytes 4..6) of `моё слово`",
                "end byte index 5 is not a char boundary; it is inside '…' (bytes 4..6) of `…`",
            ),
        ] {
            assert_eq!(panicked(said), clean);
        }
    }

    #[test]
    fn the_name_of_the_person_is_hidden_only_as_a_word() {
        let people = ["dev".to_owned(), "Annas-Mac".to_owned()];
        assert_eq!(
            without_people("dev on Annas-Mac started a device", &people),
            "<name> on <name> started a device"
        );
    }
}
