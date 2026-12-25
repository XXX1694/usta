use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

use super::facts;
use super::{Choices, Kind, Param, Piece, Said, Word};

const TONGUES: [&str; 3] = ["English", "Russian", "Kazakh"];
const PLURALS: [&str; 3] = ["english", "russian", "kazakh"];
const RUSSIAN: usize = 1;

pub fn rust(words: &[Word], choices: &Choices) -> String {
    let mut out = String::new();
    let mut areas: BTreeMap<&str, Vec<&Word>> = BTreeMap::new();
    for word in words {
        areas.entry(&word.area).or_default().push(word);
    }
    let written = choices
        .iter()
        .try_for_each(|(name, variants)| choice(&mut out, name, variants))
        .and_then(|()| {
            areas
                .iter()
                .try_for_each(|(area, words)| module(&mut out, area, words))
        })
        .and_then(|()| match areas.get(facts::AREA) {
            Some(words) => facts::told(&mut out, words),
            None => Ok(()),
        })
        .and_then(|()| listed(&mut out, words));
    match written {
        Ok(()) => out,
        Err(_) => String::new(),
    }
}

pub(super) fn camel(name: &str) -> String {
    let parts = name.split('_').map(|part| {
        let mut letters = part.chars();
        let first = letters.next().map(|first| first.to_ascii_uppercase());
        first.into_iter().chain(letters).collect::<String>()
    });
    parts.collect()
}

fn choice(out: &mut String, name: &str, variants: &[String]) -> fmt::Result {
    writeln!(out, "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]")?;
    writeln!(out, "pub enum {} {{", camel(name))?;
    for variant in variants {
        writeln!(out, "    {},", camel(variant))?;
    }
    writeln!(out, "}}")
}

fn module(out: &mut String, area: &str, words: &[&Word]) -> fmt::Result {
    writeln!(out, "pub mod {area} {{")?;
    for word in words {
        function(out, word)?;
    }
    writeln!(out, "}}")
}

fn argument(param: &Param) -> String {
    let kind = match &param.kind {
        Kind::Text => "impl ::std::fmt::Display".to_owned(),
        Kind::Count | Kind::Spelled => "usize".to_owned(),
        Kind::Choice(name) => format!("crate::{}", camel(name)),
    };
    format!("{}: {kind}", param.name)
}

fn said_in(word: &Word, at: usize) -> Option<&Said> {
    word.said[at].as_ref().or(word.said[RUSSIAN].as_ref())
}

fn function(out: &mut String, word: &Word) -> fmt::Result {
    let key = &word.key;
    if word.with.is_empty() {
        let mut texts = (0..TONGUES.len()).map(|at| match said_in(word, at) {
            Some(Said::Plain(pieces)) => shown(pieces),
            _ => String::new(),
        });
        let [english, russian, kazakh] = std::array::from_fn(|_| texts.next().unwrap_or_default());
        writeln!(out, "    pub fn {key}() -> &'static str {{")?;
        writeln!(
            out,
            "        crate::tongue::pick([{english:?}, {russian:?}, {kazakh:?}])"
        )?;
        return writeln!(out, "    }}");
    }
    let arguments: Vec<String> = word.with.iter().map(argument).collect();
    let arguments = arguments.join(", ");
    let given = if is_still(word) {
        "&'static str"
    } else {
        "String"
    };
    writeln!(out, "    pub fn {key}({arguments}) -> {given} {{")?;
    writeln!(out, "        match crate::tongue() {{")?;
    for (at, tongue) in TONGUES.iter().enumerate() {
        let own = word.said[at].is_some();
        let plural = PLURALS[if own { at } else { RUSSIAN }];
        let said = said_in(word, at).map(|said| spoken(word, said, plural));
        writeln!(
            out,
            "            crate::Tongue::{tongue} => {},",
            said.unwrap_or_default()
        )?;
    }
    writeln!(out, "        }}")?;
    writeln!(out, "    }}")
}

fn is_still(word: &Word) -> bool {
    let is_chosen = matches!(
        word.with.as_slice(),
        [Param {
            kind: Kind::Choice(_),
            ..
        }]
    );
    let is_plain = |pieces: &Vec<Piece>| pieces.iter().all(|piece| matches!(piece, Piece::Text(_)));
    is_chosen
        && word.said.iter().flatten().all(|said| match said {
            Said::Plain(pieces) => is_plain(pieces),
            Said::Forms(forms) => forms.values().all(is_plain),
        })
}

fn spoken(word: &Word, said: &Said, plural: &str) -> String {
    let forms = match said {
        Said::Plain(pieces) => return formatted(word, pieces),
        Said::Forms(forms) => forms,
    };
    let Some(selector) = word.selector() else {
        return String::new();
    };
    let name = &selector.name;
    if let Kind::Choice(choice) = &selector.kind {
        let arms = forms.iter().map(|(form, pieces)| {
            let said = formatted(word, pieces);
            format!("crate::{}::{} => {said}", camel(choice), camel(form))
        });
        return format!("match {name} {{ {} }}", arms.collect::<Vec<_>>().join(", "));
    }
    let last = ["other", "many"]
        .into_iter()
        .find(|form| forms.contains_key(*form));
    let last = last.unwrap_or_default();
    let arms = forms.iter().filter(|(form, _)| *form != last);
    let mut arms: Vec<String> = arms
        .map(|(form, pieces)| {
            format!(
                "crate::plural::Plural::{} => {}",
                camel(form),
                formatted(word, pieces)
            )
        })
        .collect();
    let rest = forms.get(last).map(|pieces| formatted(word, pieces));
    arms.push(format!("_ => {}", rest.unwrap_or_default()));
    format!(
        "match crate::plural::{plural}({name}) {{ {} }}",
        arms.join(", ")
    )
}

fn formatted(word: &Word, pieces: &[Piece]) -> String {
    let mut text = String::new();
    let mut given = BTreeSet::new();
    for piece in pieces {
        match piece {
            Piece::Text(words) => text.push_str(words),
            Piece::Param { name, is_capital } => {
                let is_spelled = word
                    .with
                    .iter()
                    .any(|param| param.name == *name && param.kind == Kind::Spelled);
                let value = if is_spelled {
                    format!("crate::plural::spelled({name})")
                } else {
                    name.clone()
                };
                let shown = if *is_capital {
                    format!("{name}_first")
                } else {
                    name.clone()
                };
                if *is_capital {
                    given.insert(format!("{shown} = crate::capital(&{value})"));
                } else if is_spelled {
                    given.insert(format!("{shown} = {value}"));
                }
                text.push_str(&format!("{{{shown}}}"));
            }
        }
    }
    let given: Vec<String> = given.into_iter().map(|one| format!(", {one}")).collect();
    match pieces
        .iter()
        .any(|piece| matches!(piece, Piece::Param { .. }))
    {
        true => format!("format!({text:?}{})", given.concat()),
        false if is_still(word) => format!("{text:?}"),
        false => format!("{text:?}.to_owned()"),
    }
}

pub(super) fn shown(pieces: &[Piece]) -> String {
    let parts = pieces.iter().map(|piece| match piece {
        Piece::Text(text) => text.clone(),
        Piece::Param { name, .. } => format!("{{{name}}}"),
    });
    parts.collect()
}

fn all_of(said: Option<&Said>) -> Vec<String> {
    match said {
        None => Vec::new(),
        Some(Said::Plain(pieces)) => vec![shown(pieces)],
        Some(Said::Forms(forms)) => forms.values().map(|pieces| shown(pieces)).collect(),
    }
}

fn listed(out: &mut String, words: &[Word]) -> fmt::Result {
    writeln!(out, "pub const ALL: &[Entry] = &[")?;
    for word in words {
        let [english, russian, kazakh] = std::array::from_fn(|at| all_of(word.said[at].as_ref()));
        let room = word.room.as_ref().map(|room| (room.px, room.face.as_str()));
        writeln!(
            out,
            "    Entry {{ name: \"{}::{}\", said: [&{english:?}, &{russian:?}, &{kazakh:?}], room: {room:?} }},",
            word.area, word.key
        )?;
    }
    writeln!(out, "];")
}
