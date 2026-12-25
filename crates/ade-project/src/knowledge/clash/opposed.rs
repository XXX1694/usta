use super::super::allows::Allow;
use super::super::lines::code_in;
use super::text::{Said, Text, has};
use super::{About, Clash, Spot};

const NEVER: [&str; 9] = [
    "never",
    "do not",
    "don't",
    "don’t",
    "must not",
    "никогда не",
    "никогда",
    "нельзя",
    "не",
];
const ALWAYS: [&str; 5] = ["always", "must", "всегда", "обязательно", "нужно"];
const VERBS: [&str; 20] = [
    "",
    "run",
    "use",
    "call",
    "execute",
    "commit",
    "edit",
    "touch",
    "import",
    "add",
    "запускай",
    "запускать",
    "используй",
    "использовать",
    "вызывай",
    "вызывать",
    "трогай",
    "трогать",
    "делай",
    "делать",
];
const UNLESS: [&str; 24] = [
    "if ",
    "unless",
    "except",
    "when ",
    "only ",
    "without",
    "but ",
    "until",
    "instead",
    "in ",
    "inside",
    "for ",
    "within",
    "если",
    "кроме",
    "когда",
    "только",
    "без ",
    "пока",
    "вместо",
    "в ",
    "внутри",
    "для ",
    "на ",
];
const NEGATIVE_HEADING: [&str; 9] = [
    "never",
    "don't",
    "don’t",
    "do not",
    "avoid",
    "forbid",
    "нельзя",
    "никогда",
    "не ",
];

struct Ruled {
    what: String,
    is_allowed: bool,
    at: usize,
    part: usize,
    spot: Spot,
}

pub fn opposed(texts: &[&Text]) -> Vec<Clash> {
    let mut told: Vec<Ruled> = Vec::new();
    let mut found: Vec<Clash> = Vec::new();
    for (at, text) in texts.iter().enumerate() {
        for said in &text.said {
            for (what, is_allowed) in ruled(said) {
                let one = Ruled {
                    what: what.to_owned(),
                    is_allowed,
                    at,
                    part: said.part,
                    spot: Spot::of(text.source, said.number, said.text),
                };
                let other = told.iter().find(|known| {
                    known.what == one.what
                        && known.is_allowed != is_allowed
                        && (known.at != at || known.part == one.part)
                });
                let is_told = found.iter().any(
                    |clash| matches!(&clash.about, About::Opposed { what } if *what == one.what),
                );
                if let (Some(other), false) = (other, is_told) {
                    found.push(Clash {
                        about: About::Opposed {
                            what: one.what.clone(),
                        },
                        spots: vec![other.spot.clone(), one.spot.clone()],
                    });
                }
                told.push(one);
            }
        }
    }
    found
}

pub fn allowed(texts: &[&Text], allows: &[Allow]) -> Vec<Clash> {
    let mut found: Vec<Clash> = Vec::new();
    for text in texts {
        for said in &text.said {
            for (what, _) in ruled(said)
                .into_iter()
                .filter(|(_, is_allowed)| !is_allowed)
            {
                let Some(allow) = allows.iter().find(|allow| allow.command == what) else {
                    continue;
                };
                found.push(Clash {
                    about: About::Allowed {
                        command: what.to_owned(),
                    },
                    spots: vec![
                        Spot::of(text.source, said.number, said.text),
                        allow.spot.clone(),
                    ],
                });
            }
        }
    }
    found
}

fn ruled<'a>(said: &Said<'a>) -> Vec<(&'a str, bool)> {
    let is_ruled = !said.code.is_empty() && (said.names(&NEVER) || said.names(&ALWAYS));
    if !is_ruled || said.is_code || said.is_heading() || has(said.heading, &NEGATIVE_HEADING) {
        return Vec::new();
    }
    let mut from = 0;
    let mut found = Vec::new();
    for (at, what) in code_in(said.text) {
        let before = said.text[from..at].to_lowercase();
        let whole = &said.text[at..];
        let end = whole.find(what).map_or(0, |start| start + what.len());
        let after = whole[end..].trim_start_matches('`');
        from = said.text.len() - after.len();
        let clause = after
            .split(['.', ';', '!', '\n'])
            .next()
            .unwrap_or_default();
        if has(clause, &UNLESS) || has(&before, &["if ", "unless", "except", "если", "кроме"])
        {
            continue;
        }
        let ends_here =
            clause.trim().is_empty() || clause.trim_start().starts_with([',', ':', '—', '-', '(']);
        match sign(&before) {
            Some(false) if ends_here => found.push((what, false)),
            Some(true) => found.push((what, true)),
            _ => {}
        }
    }
    found
}

fn sign(before: &str) -> Option<bool> {
    let before = before.trim_end().trim_end_matches(['*', '_']).trim_end();
    VERBS.iter().find_map(|verb| {
        let rest = before.strip_suffix(verb)?;
        let is_a_word = verb.is_empty() || rest.ends_with(' ') || rest.is_empty();
        let rest = rest.trim_end().trim_end_matches(['*', '_']).trim_end();
        let ends_with = |words: &[&str]| {
            words.iter().any(|word| {
                rest.strip_suffix(word).is_some_and(|begun| {
                    let letter = begun.chars().next_back();
                    letter.is_none_or(|letter| !letter.is_alphanumeric())
                })
            })
        };
        match is_a_word {
            true if ends_with(&NEVER) => Some(false),
            true if ends_with(&ALWAYS) => Some(true),
            _ => None,
        }
    })
}
