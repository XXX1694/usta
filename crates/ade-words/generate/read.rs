use std::collections::BTreeMap;

use toml::de::{DeTable, DeValue};

use super::{Choices, Kind, Param, Piece, Room, Said, TONGUES, Word};

const KNOWN: [&str; 5] = ["with", "room", "was", "en", "ru"];
const CAPITAL: char = '^';

pub(super) fn line_of(text: &str, at: usize) -> usize {
    text.get(..at).unwrap_or(text).matches('\n').count() + 1
}

pub(super) fn parsed<'a>(area: &str, text: &'a str) -> Result<DeTable<'a>, Vec<String>> {
    DeTable::parse(text)
        .map(|table| table.into_inner())
        .map_err(|error| {
            let line = error.span().map_or(1, |span| line_of(text, span.start));
            let said = error.message().replace('\n', " ");
            vec![format!("words/{area}.toml:{line}: {said}")]
        })
}

pub fn choices(text: &str) -> Result<Choices, Vec<String>> {
    let table = parsed(super::CHOICES, text)?;
    let read = table.iter().map(|(name, value)| {
        let variants = strings(value.get_ref());
        (name.get_ref().to_string(), variants.unwrap_or_default())
    });
    Ok(read.collect())
}

pub fn words(area: &str, text: &str) -> Result<Vec<Word>, Vec<String>> {
    let table = parsed(area, text)?;
    let mut words = Vec::new();
    let mut mistakes = Vec::new();
    for (key, value) in &table {
        let line = line_of(text, key.span().start);
        match word(area, key.get_ref(), line, value.get_ref()) {
            Ok(word) => words.push(word),
            Err(said) => mistakes.push(format!(
                "words/{area}.toml:{line}: {key}: {said}",
                key = key.get_ref()
            )),
        }
    }
    words.sort_by_key(|word| word.line);
    match mistakes.is_empty() {
        true => Ok(words),
        false => Err(mistakes),
    }
}

fn word(area: &str, key: &str, line: usize, value: &DeValue<'_>) -> Result<Word, String> {
    let table = value.as_table().ok_or("a word is a table")?;
    if let Some(odd) = table
        .keys()
        .find(|name| !KNOWN.contains(&name.get_ref().as_ref()))
    {
        return Err(format!("nobody reads “{}”", odd.get_ref()));
    }
    let with = match table.get("with") {
        Some(with) => {
            let with = strings(with.get_ref()).ok_or("“with” is a list of names")?;
            with.iter().map(|param| param_of(param)).collect()
        }
        None => Vec::new(),
    };
    let mut said = [None, None, None];
    for (place, tongue) in said.iter_mut().zip(TONGUES) {
        if let Some(value) = table.get(tongue) {
            *place = Some(said_of(value.get_ref())?);
        }
    }
    let was = match table.get("was") {
        Some(_) if area != super::facts::AREA => {
            return Err("only a fact has sentences of earlier versions".to_owned());
        }
        Some(was) => strings(was.get_ref()).ok_or("“was” is a list of sentences")?,
        None => Vec::new(),
    };
    let was = was
        .iter()
        .map(|text| pieces(text))
        .collect::<Result<_, _>>()?;
    let room = table.get("room").map(|room| room_of(room.get_ref()));
    Ok(Word {
        area: area.to_owned(),
        key: key.to_owned(),
        line,
        kazakh_line: 0,
        with,
        said,
        room: room.transpose()?,
        was,
    })
}

fn strings(value: &DeValue<'_>) -> Option<Vec<String>> {
    let all = value.as_array()?.iter();
    all.map(|one| one.get_ref().as_str().map(str::to_owned))
        .collect()
}

fn param_of(written: &str) -> Param {
    let (name, kind) = written.split_once(':').unwrap_or((written, "text"));
    let kind = match kind.trim() {
        "text" => Kind::Text,
        "count" => Kind::Count,
        "spelled" => Kind::Spelled,
        choice => Kind::Choice(choice.to_owned()),
    };
    Param {
        name: name.trim().to_owned(),
        kind,
    }
}

fn room_of(value: &DeValue<'_>) -> Result<Room, String> {
    let wrong = "“room” is { px = 160, face = \"body\" }";
    let table = value.as_table().ok_or(wrong)?;
    let px = table.get("px").and_then(|px| px.get_ref().as_integer());
    let px = px.and_then(|px| px.as_str().parse().ok()).ok_or(wrong)?;
    let face = table.get("face").and_then(|face| face.get_ref().as_str());
    Ok(Room {
        px,
        face: face.ok_or(wrong)?.to_owned(),
    })
}

pub(super) fn said_of(value: &DeValue<'_>) -> Result<Said, String> {
    if let Some(text) = value.as_str() {
        return pieces(text).map(Said::Plain);
    }
    let table = value
        .as_table()
        .ok_or("a sentence is a text or its forms")?;
    let mut forms = BTreeMap::new();
    for (form, value) in table {
        let text = value.get_ref().as_str().ok_or("a form is a text")?;
        forms.insert(form.get_ref().to_string(), pieces(text)?);
    }
    Ok(Said::Forms(forms))
}

fn pieces(text: &str) -> Result<Vec<Piece>, String> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        let (before, brace) = rest.split_at(at);
        if !before.is_empty() {
            pieces.push(Piece::Text(before.to_owned()));
        }
        let inside = brace
            .strip_prefix('{')
            .and_then(|inside| inside.split_once('}'));
        let (name, after) = inside.ok_or_else(|| format!("a lonely brace in “{text}”"))?;
        let bare = name.strip_prefix(CAPITAL);
        pieces.push(Piece::Param {
            name: bare.unwrap_or(name).to_owned(),
            is_capital: bare.is_some(),
        });
        rest = after;
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest.to_owned()));
    }
    Ok(pieces)
}
