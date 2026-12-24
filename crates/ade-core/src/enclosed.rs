const PLAIN: [char; 4] = ['/', '.', '_', '-'];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opened<'a> {
    pub words: &'a str,
    pub files: Vec<&'a str>,
}

fn is_plain(path: &str) -> bool {
    path.chars()
        .all(|letter| letter.is_ascii_alphanumeric() || PLAIN.contains(&letter))
        && path.ends_with(|last: char| last.is_ascii_alphanumeric())
        && path.contains(['/', '.'])
}

pub fn mention(path: &str) -> String {
    if is_plain(path) {
        return format!("@{path}");
    }
    if path.contains(['"', '\n']) {
        return path.replace('\n', " ");
    }
    format!("@\"{path}\"")
}

fn mentioned(line: &str) -> Option<&str> {
    let path = line.trim().strip_prefix('@')?;
    let quoted = path
        .strip_prefix('"')
        .and_then(|path| path.strip_suffix('"'));
    match quoted {
        Some(path) => Some(path).filter(|path| !path.is_empty() && !path.contains('"')),
        None => Some(path).filter(|path| is_plain(path)),
    }
}

pub fn enclose<P: AsRef<str>>(words: &str, files: impl IntoIterator<Item = P>) -> String {
    let words = words.trim_end();
    let mentions: Vec<String> = files
        .into_iter()
        .map(|file| mention(file.as_ref()))
        .collect();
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
        files,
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
        ("", [first, others @ ..]) => {
            format!("{} and {} more", file_name(first), others.len())
        }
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
    fn a_name_that_a_shell_would_trip_over_stands_in_quotes() {
        assert_eq!(mention("lib/main.dart"), "@lib/main.dart");
        assert_eq!(mention(SHOT), format!("@\"{SHOT}\""));
        assert_eq!(mention("/me/фото.png"), "@\"/me/фото.png\"");
        assert_eq!(mention("/me/IMG(1)"), "@\"/me/IMG(1)\"");
        assert_eq!(mention("Makefile"), "@\"Makefile\"");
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
