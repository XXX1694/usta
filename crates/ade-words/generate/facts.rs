use std::fmt::{self, Write as _};

use super::write::{camel, shown};
use super::{Kind, Param, Piece, Said, Word};

pub const AREA: &str = "facts";

fn held(param: &Param) -> &'static str {
    match param.kind {
        Kind::Count | Kind::Spelled => "usize",
        _ => "String",
    }
}

fn english(word: &Word) -> Vec<&Vec<Piece>> {
    match word.said[0].as_ref() {
        Some(Said::Plain(pieces)) => vec![pieces],
        Some(Said::Forms(forms)) => forms.values().collect(),
        None => Vec::new(),
    }
}

fn own_letters(pieces: &[Piece]) -> usize {
    let texts = pieces.iter().map(|piece| match piece {
        Piece::Text(text) => text.trim().len(),
        Piece::Param { .. } => 0,
    });
    texts.sum()
}

pub fn told(out: &mut String, words: &[&Word]) -> fmt::Result {
    writeln!(
        out,
        "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Told {{"
    )?;
    for word in words {
        let fields: Vec<String> = word
            .with
            .iter()
            .map(|param| format!("{}: {}", param.name, held(param)))
            .collect();
        match fields.is_empty() {
            true => writeln!(out, "    {},", camel(&word.key))?,
            false => writeln!(out, "    {} {{ {} }},", camel(&word.key), fields.join(", "))?,
        }
    }
    writeln!(out, "}}\nimpl Told {{")?;
    arms(out, words, "pub fn say(&self) -> String", |word, names| {
        let given: Vec<String> = word
            .with
            .iter()
            .map(|param| match held(param) {
                "usize" => format!("*{}", param.name),
                _ => param.name.clone(),
            })
            .collect();
        let owned = if names.is_empty() { ".to_owned()" } else { "" };
        format!("{AREA}::{}({}){owned}", word.key, given.join(", "))
    })?;
    arms(
        out,
        words,
        "pub fn key(&self) -> &'static str",
        |word, _| format!("{:?}", word.key),
    )?;
    arms(
        out,
        words,
        "pub fn parts(&self) -> Vec<(&'static str, String)>",
        |_, names| {
            let parts = names
                .iter()
                .map(|name| format!("({name:?}, {name}.to_string())"));
            format!("vec![{}]", parts.collect::<Vec<_>>().join(", "))
        },
    )?;
    writeln!(
        out,
        "    pub fn of(key: &str, part: impl Fn(&str) -> Option<String>) -> Option<Self> {{"
    )?;
    writeln!(out, "        match key {{")?;
    for word in words {
        let parts = word.with.iter().map(|param| match held(param) {
            "usize" => format!("{0}: part({0:?})?.parse().ok()?", param.name),
            _ => format!("{0}: part({0:?})?", param.name),
        });
        let parts: Vec<String> = parts.collect();
        let made = match parts.is_empty() {
            true => String::new(),
            false => format!(" {{ {} }}", parts.join(", ")),
        };
        writeln!(
            out,
            "            {:?} => Some(Self::{}{made}),",
            word.key,
            camel(&word.key)
        )?;
    }
    writeln!(
        out,
        "            _ => {{ let _ = part; None }}\n        }}\n    }}"
    )?;
    writeln!(
        out,
        "    pub const ENGLISH: &'static [(&'static str, &'static str)] = &["
    )?;
    let mut known: Vec<(usize, &str, String)> = Vec::new();
    for word in words {
        let forms = english(word).into_iter();
        known.extend(forms.map(|pieces| (own_letters(pieces), word.key.as_str(), shown(pieces))));
    }
    known.sort_by(|one, other| other.0.cmp(&one.0).then(one.2.cmp(&other.2)));
    for (_, key, text) in known.iter().filter(|(letters, _, _)| *letters > 0) {
        writeln!(out, "        ({key:?}, {text:?}),")?;
    }
    writeln!(out, "    ];")?;
    writeln!(
        out,
        "    pub const WAS: &'static [(&'static str, &'static str)] = &["
    )?;
    for word in words {
        for text in word.was.iter().map(|pieces| shown(pieces)) {
            writeln!(out, "        ({:?}, {text:?}),", word.key)?;
        }
    }
    writeln!(out, "    ];\n}}")
}

fn arms(
    out: &mut String,
    words: &[&Word],
    signature: &str,
    body: impl Fn(&Word, &[&str]) -> String,
) -> fmt::Result {
    writeln!(out, "    {signature} {{\n        match self {{")?;
    for word in words {
        let names: Vec<&str> = word.with.iter().map(|param| param.name.as_str()).collect();
        let said = body(word, &names);
        let used: Vec<String> = names
            .iter()
            .map(
                |name| match said.contains(*name) && !said.starts_with('"') {
                    true => (*name).to_owned(),
                    false => format!("{name}: _"),
                },
            )
            .collect();
        let taken = match names.is_empty() {
            true => String::new(),
            false => format!(" {{ {} }}", used.join(", ")),
        };
        writeln!(
            out,
            "            Self::{}{taken} => {said},",
            camel(&word.key)
        )?;
    }
    writeln!(out, "        }}\n    }}")
}
