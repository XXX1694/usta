use ade_words as say;

use crate::pointed::words_of;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opened<'a> {
    pub words: &'a str,
    pub files: Vec<&'a str>,
}

const LINES: &str = "#L";

pub fn with_lines(path: &str, first: usize, last: usize) -> String {
    match first == last {
        true => format!("{path}{LINES}{first}"),
        false => format!("{path}{LINES}{first}-{last}"),
    }
}

pub fn parted(path: &str) -> (&str, Option<(usize, usize)>) {
    let Some((file, lines)) = path.rsplit_once(LINES) else {
        return (path, None);
    };
    let (first, last) = lines.split_once('-').unwrap_or((lines, lines));
    match (first.parse(), last.parse()) {
        (Ok(first), Ok(last)) if !file.is_empty() => (file, Some((first, last))),
        _ => (path, None),
    }
}

pub fn mention(path: &str) -> String {
    if path.contains(['"', '\n']) {
        return path.replace('\n', " ");
    }
    format!("@\"{path}\"")
}

fn mentioned(text: &str) -> Option<&str> {
    let path = text.trim().strip_prefix("@\"")?.strip_suffix('"')?;
    (!path.is_empty() && !path.contains('"')).then_some(path)
}

fn mentions<P: AsRef<str>>(files: impl IntoIterator<Item = P>) -> Vec<String> {
    let mut mentions = Vec::new();
    for file in files {
        mentions.extend(words_of(file.as_ref()).map(|words| mention(&words)));
        mentions.push(mention(file.as_ref()));
    }
    mentions
}

fn without_their_words(files: Vec<&str>) -> Vec<&str> {
    let words: Vec<String> = files.iter().filter_map(|file| words_of(file)).collect();
    let is_shown = |file: &&str| !words.iter().any(|words| words == file);
    files.into_iter().filter(is_shown).collect()
}

pub fn in_a_line<P: AsRef<str>>(words: &str, files: impl IntoIterator<Item = P>) -> String {
    let parts: Vec<String> = [words.trim_end().to_owned()]
        .into_iter()
        .chain(mentions(files))
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(" ")
}

pub fn words_of_a_line(text: &str) -> &str {
    let mut words = text.trim_end();
    while let Some(at) = words.rfind(" @\"")
        && mentioned(&words[at..]).is_some()
    {
        words = words[..at].trim_end();
    }
    words
}

pub fn enclose<P: AsRef<str>>(words: &str, files: impl IntoIterator<Item = P>) -> String {
    let words = words.trim_end();
    let mentions = mentions(files);
    match (words.is_empty(), mentions.is_empty()) {
        (_, true) => words.to_owned(),
        (true, false) => mentions.join("\n"),
        (false, false) => format!("{words}\n\n{}", mentions.join("\n")),
    }
}

pub fn opened(text: &str) -> Opened<'_> {
    let whole = Opened {
        words: text,
        files: Vec::new(),
    };
    let mut rest = text.trim_end();
    let mut files = Vec::new();
    loop {
        let start = rest.rfind('\n').map_or(0, |at| at + 1);
        let line = &rest[start..];
        if line.trim().is_empty() && !files.is_empty() {
            break;
        }
        let Some(file) = mentioned(line) else {
            return whole;
        };
        files.push(file);
        if start == 0 {
            rest = "";
            break;
        }
        rest = &rest[..start - 1];
    }
    files.reverse();
    Opened {
        words: rest.trim_end(),
        files: without_their_words(files),
    }
}

pub fn file_name(path: &str) -> &str {
    path.trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(path)
}

pub fn told(text: &str) -> String {
    let Opened { words, files } = opened(text);
    match (words.trim(), files.as_slice()) {
        ("", [only]) => file_name(only).to_owned(),
        ("", [first, others @ ..]) => say::labels::file_and_more(file_name(first), others.len()),
        (words, _) => words.to_owned(),
    }
}

pub fn ends_in_a_mention(text: &str) -> bool {
    let starts = text
        .match_indices('@')
        .filter(|(at, _)| text[..*at].ends_with(char::is_whitespace) || *at == 0);
    starts.into_iter().any(|(at, _)| {
        let rest = &text[at + 1..];
        match rest.strip_prefix('"') {
            Some(quoted) => quoted.find('"').is_none_or(|end| end + 1 == quoted.len()),
            None => !rest.contains(char::is_whitespace),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOT: &str = "/Users/me/Desktop/Screenshot 2026-12-20 at 10.15.02.png";

    #[test]
    fn a_line_keeps_every_letter_of_a_name() {
        let shot = "/me/Shot at 10.15.02\u{202f}AM  2.png";
        let line = in_a_line("/goal it stands still", [shot, "a.png"]);
        assert_eq!(
            line,
            format!("/goal it stands still @\"{shot}\" @\"a.png\"")
        );
        assert_eq!(words_of_a_line(&line), "/goal it stands still");
        assert_eq!(words_of_a_line("/goal say \"hi\""), "/goal say \"hi\"");
        assert_eq!(in_a_line("/goal", [""; 0]), "/goal");
    }

    #[test]
    fn a_file_may_be_given_with_its_lines() {
        let some = with_lines("lib/total.dart", 28, 30);
        assert_eq!(some, "lib/total.dart#L28-30");
        assert_eq!(parted(&some), ("lib/total.dart", Some((28, 30))));
        let one = with_lines("lib/total.dart", 28, 28);
        assert_eq!(parted(&one), ("lib/total.dart", Some((28, 28))));
        for plain in ["lib/total.dart", "a#Lb", "#L3", "notes#L", "a#L3-"] {
            assert_eq!(parted(plain), (plain, None));
        }
        let text = enclose("Why?", [some.as_str()]);
        assert_eq!(opened(&text).files, [some.as_str()]);
    }

    #[test]
    fn what_was_enclosed_is_found_again() {
        let files = [SHOT, "lib/main.dart", "Makefile"];
        for words in ["", "Fix the total", "one\n\ntwo\n@not a file"] {
            let text = enclose(words, files);
            let found = opened(&text);
            assert_eq!(found.words, words);
            assert_eq!(found.files, files);
        }
        assert_eq!(enclose("Fix it \n", [""; 0]), "Fix it");
    }

    #[test]
    fn a_mention_inside_the_words_stays_there() {
        for text in [
            "look at @lib/main.dart",
            "look at\n@lib/main.dart",
            "hand it over\n\n@agent-reviewer",
            "install these\n\n@types/node\n@angular/core",
            "a decorator\n\n@app.route",
            "@src/lib.rs:4 rename this",
            "",
        ] {
            let found = opened(text);
            assert_eq!((found.words, found.files.len()), (text, 0), "{text}");
        }
    }

    #[test]
    fn a_message_of_files_alone_is_called_by_their_names() {
        assert_eq!(told(&enclose("", [SHOT])), file_name(SHOT));
        assert_eq!(told(&enclose("", ["a/b.png", "c.pdf"])), "b.png and 1 more");
        assert_eq!(told(&enclose("Fix the total", [SHOT])), "Fix the total");
    }

    #[test]
    fn a_text_is_known_to_end_in_a_mention() {
        for text in ["@README.md", "see @lib/main.dart", "@\"/a b.png\"", "a @"] {
            assert!(ends_in_a_mention(text), "{text}");
        }
        for text in ["", "me@home.kz", "@README.md please", "@\"/a b.png\" x"] {
            assert!(!ends_in_a_mention(text), "{text}");
        }
    }
}
