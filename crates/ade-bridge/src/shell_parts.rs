use std::iter::Peekable;
use std::str::Chars;

pub(crate) const UNKNOWN: &str = "$()";
const DEEPEST: usize = 24;
const SHELLS: [&str; 4] = ["sh", "bash", "zsh", "dash"];

pub(crate) fn name_of(word: &str) -> String {
    let name = word.rsplit('/').next().unwrap_or(word);
    name.to_lowercase()
}

pub(crate) fn is_a_shell(word: &str) -> bool {
    SHELLS.contains(&name_of(word).as_str())
}

pub(crate) fn assignment(word: &str) -> Option<(&str, &str)> {
    let (name, value) = word.split_once('=')?;
    let is_a_name = name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
        && name
            .chars()
            .all(|it| it.is_ascii_alphanumeric() || it == '_');
    is_a_name.then_some((name, value))
}

pub(crate) fn is_a_number(word: &str) -> bool {
    word.starts_with(|first: char| first.is_ascii_digit())
        && word
            .chars()
            .all(|it| it.is_ascii_digit() || matches!(it, '.' | 's' | 'm'))
}

pub(crate) fn parts(command: &str) -> Vec<Vec<String>> {
    let mut parts = Vec::new();
    Reader::default().reads(&mut command.chars().peekable(), None, 0, &mut parts);
    parts
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Next {
    #[default]
    Counts,
    IsAPlace,
    EndsAText,
}

#[derive(Default)]
struct Reader {
    words: Vec<String>,
    word: Option<String>,
    next: Next,
    texts: Vec<String>,
    feeds_a_shell: bool,
}

type Letters<'a, 'b> = &'a mut Peekable<Chars<'b>>;

impl Reader {
    fn adds(&mut self, text: &str) {
        self.word.get_or_insert_default().push_str(text);
    }

    fn ends_a_word(&mut self) {
        let Some(word) = self.word.take() else {
            return;
        };
        match std::mem::take(&mut self.next) {
            Next::Counts => self.words.push(word),
            Next::IsAPlace => {}
            Next::EndsAText => self.texts.push(word),
        }
    }

    fn ends_a_part(&mut self, parts: &mut Vec<Vec<String>>) {
        self.ends_a_word();
        self.next = Next::Counts;
        if !self.words.is_empty() {
            self.feeds_a_shell |= self.words.iter().any(|word| is_a_shell(word));
            parts.push(std::mem::take(&mut self.words));
        }
    }

    fn reads(
        mut self,
        letters: Letters<'_, '_>,
        until: Option<char>,
        depth: usize,
        parts: &mut Vec<Vec<String>>,
    ) {
        while let Some(letter) = letters.next() {
            if Some(letter) == until {
                break;
            }
            match letter {
                '\\' => match letters.next() {
                    Some('\n') | None => {}
                    Some(letter) => self.adds(letter.encode_utf8(&mut [0; 4])),
                },
                '\'' => {
                    let quoted: String = letters.by_ref().take_while(|it| *it != '\'').collect();
                    self.adds(&quoted);
                }
                '"' => self.reads_a_quote(letters, depth, parts),
                '$' if letters.peek() == Some(&'(') => {
                    letters.next();
                    self.runs_inside(letters, ')', depth, parts);
                }
                '`' => self.runs_inside(letters, '`', depth, parts),
                '#' if self.word.is_none() => while letters.next_if(|it| *it != '\n').is_some() {},
                '<' | '>' => self.leads_elsewhere(letter, letters, depth, parts),
                '&' if letters.peek() == Some(&'>') => self.ends_a_word(),
                '(' if depth < DEEPEST => {
                    self.ends_a_part(parts);
                    Self::default().reads(letters, Some(')'), depth + 1, parts);
                }
                ';' | '&' | '|' | '(' | ')' => self.ends_a_part(parts),
                '\n' => {
                    self.ends_a_part(parts);
                    self.passes_the_texts(letters, depth, parts);
                }
                letter if letter.is_whitespace() => self.ends_a_word(),
                letter => self.adds(letter.encode_utf8(&mut [0; 4])),
            }
        }
        self.ends_a_part(parts);
    }

    fn runs_inside(
        &mut self,
        letters: Letters<'_, '_>,
        until: char,
        depth: usize,
        parts: &mut Vec<Vec<String>>,
    ) {
        self.adds(UNKNOWN);
        if depth < DEEPEST {
            Self::default().reads(letters, Some(until), depth + 1, parts);
        }
    }

    fn reads_a_quote(
        &mut self,
        letters: Letters<'_, '_>,
        depth: usize,
        parts: &mut Vec<Vec<String>>,
    ) {
        self.adds("");
        while let Some(letter) = letters.next() {
            match letter {
                '"' => return,
                '\\' => {
                    if let Some(letter) = letters.next() {
                        self.adds(letter.encode_utf8(&mut [0; 4]));
                    }
                }
                '$' if letters.peek() == Some(&'(') => {
                    letters.next();
                    self.runs_inside(letters, ')', depth, parts);
                }
                '`' => self.runs_inside(letters, '`', depth, parts),
                letter => self.adds(letter.encode_utf8(&mut [0; 4])),
            }
        }
    }

    fn leads_elsewhere(
        &mut self,
        sign: char,
        letters: Letters<'_, '_>,
        depth: usize,
        parts: &mut Vec<Vec<String>>,
    ) {
        let is_a_handle = |word: &String| word.bytes().all(|it| it.is_ascii_digit());
        if self.word.as_ref().is_some_and(is_a_handle) {
            self.word = None;
        }
        self.ends_a_word();
        if letters.next_if_eq(&'(').is_some() {
            return self.runs_inside(letters, ')', depth, parts);
        }
        self.next = Next::IsAPlace;
        if sign == '<' && letters.next_if_eq(&'<').is_some() {
            if letters.next_if_eq(&'<').is_none() {
                letters.next_if_eq(&'-');
                self.next = Next::EndsAText;
            }
            return;
        }
        while letters
            .next_if(|it| matches!(it, '>' | '|' | '&'))
            .is_some()
        {}
    }

    fn passes_the_texts(
        &mut self,
        letters: Letters<'_, '_>,
        depth: usize,
        parts: &mut Vec<Vec<String>>,
    ) {
        let is_run = std::mem::take(&mut self.feeds_a_shell) && depth < DEEPEST;
        for end in std::mem::take(&mut self.texts) {
            let mut text = String::new();
            while letters.peek().is_some() {
                let line: String = letters.by_ref().take_while(|it| *it != '\n').collect();
                if line.trim_start_matches('\t') == end {
                    break;
                }
                text.push_str(&line);
                text.push('\n');
            }
            if is_run {
                let mut letters = text.chars().peekable();
                Self::default().reads(&mut letters, None, depth + 1, parts);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(command: &str) -> Vec<String> {
        parts(command).iter().map(|part| part.join("·")).collect()
    }

    #[test]
    fn a_command_falls_into_its_parts_and_quotes_stay_whole() {
        for (command, wanted) in [
            ("a b; c && d | e", vec!["a·b", "c", "d", "e"]),
            (
                "git commit -m \"fix; adb install\"",
                vec!["git·commit·-m·fix; adb install"],
            ),
            ("a 'b c' d\\ e", vec!["a·b c·d e"]),
            ("a > out.txt 2>&1 b", vec!["a·b"]),
            ("a &> out.txt; b", vec!["a", "b"]),
            ("a -s \"$(b c)\" d", vec!["b·c", "a·-s·$()·d"]),
            ("a `b` c", vec!["b", "a·$()·c"]),
            ("(cd x && a)", vec!["cd·x", "a"]),
            ("a # b; c\nd", vec!["a", "d"]),
            ("cat > a.md <<'EOF'\nadb install\nEOF\nb", vec!["cat", "b"]),
            ("bash <<EOF\nadb install\nEOF", vec!["bash", "adb·install"]),
            ("a <<< text b", vec!["a·b"]),
            ("a \"b", vec!["a·b"]),
        ] {
            assert_eq!(told(command), wanted, "{command}");
        }
    }

    #[test]
    fn a_very_deep_command_ends() {
        assert!(told(&"(".repeat(100_000)).is_empty());
        assert!(!told(&"$(".repeat(100_000)).is_empty());
    }
}
