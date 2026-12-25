use ade_words as say;

use crate::editor::spot::{At, Spot};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sign {
    #[default]
    Everything,
    Commands,
    Here,
    Symbols,
    Text,
    Line,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub sign: Sign,
    pub words: String,
    pub spot: Option<Spot>,
}

impl Sign {
    pub const SHOWN: [Sign; 5] = [
        Sign::Commands,
        Sign::Here,
        Sign::Symbols,
        Sign::Text,
        Sign::Line,
    ];

    pub fn letter(self) -> &'static str {
        match self {
            Sign::Everything => "",
            Sign::Commands => ">",
            Sign::Here => "@",
            Sign::Symbols => "#",
            Sign::Text => "%",
            Sign::Line => ":",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Sign::Everything => "",
            Sign::Commands => say::commands::sign_commands(),
            Sign::Here => say::commands::sign_here(),
            Sign::Symbols => say::commands::sign_symbols(),
            Sign::Text => say::commands::sign_text(),
            Sign::Line => say::commands::sign_line(),
        }
    }
}

fn spot(text: &str) -> Option<Spot> {
    let (line, column) = match text.split_once(':') {
        Some((line, column)) => (line, column.trim().parse().ok()),
        None => (text, None),
    };
    let line = line.trim().parse().ok().filter(|line| *line > 0)?;
    let at = column.map_or(At::Start, At::Column);
    Some(Spot { line, at })
}

impl Asked {
    pub fn plainly(words: &str) -> Self {
        Self {
            words: words.to_owned(),
            ..Self::default()
        }
    }

    pub fn of(typed: &str) -> Self {
        let typed = typed.trim_start();
        let signed = Sign::SHOWN
            .into_iter()
            .find_map(|sign| Some((sign, typed.strip_prefix(sign.letter())?)));
        match signed {
            Some((Sign::Line, rest)) => Self {
                sign: Sign::Line,
                words: String::new(),
                spot: spot(rest),
            },
            Some((sign, rest)) => Self {
                sign,
                words: rest.trim().to_owned(),
                spot: None,
            },
            None => Self::of_a_file(typed),
        }
    }

    fn of_a_file(typed: &str) -> Self {
        let Some((words, rest)) = typed.split_once(':') else {
            return Self::plainly(typed);
        };
        match spot(rest) {
            None if !rest.is_empty() => Self::plainly(typed),
            spot => Self {
                spot,
                ..Self::plainly(words)
            },
        }
    }

    pub fn is_nothing(&self) -> bool {
        self.words.trim().is_empty() && self.spot.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_and_a_line_are_read_out_of_what_was_typed() {
        let spot = |line: usize, at: At| Some(Spot { line, at });
        for (typed, sign, words, wanted) in [
            ("split", Sign::Everything, "split", None),
            ("split:", Sign::Everything, "split", None),
            ("split:28", Sign::Everything, "split", spot(28, At::Start)),
            (
                "a.rs:28:5",
                Sign::Everything,
                "a.rs",
                spot(28, At::Column(5)),
            ),
            ("split:0", Sign::Everything, "split:0", None),
            ("http://a", Sign::Everything, "http://a", None),
            ("> commit ", Sign::Commands, "commit", None),
            (" %a: 5", Sign::Text, "a: 5", None),
            ("@weigh", Sign::Here, "weigh", None),
            ("# Split", Sign::Symbols, "Split", None),
            (":", Sign::Line, "", None),
            (":42", Sign::Line, "", spot(42, At::Start)),
            (":42:7", Sign::Line, "", spot(42, At::Column(7))),
        ] {
            let wanted = Asked {
                sign,
                words: words.to_owned(),
                spot: wanted,
            };
            assert_eq!(Asked::of(typed), wanted, "{typed}");
        }
    }
}
