use std::ops::Range;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::aim::Aim;

pub(crate) type Table<'a> = DeTable<'a>;
pub(crate) type Item<'a> = Spanned<DeValue<'a>>;
pub(crate) type Fault = (Range<usize>, String);

pub(crate) fn unknown(what: &str, given: &str, known: &[&str]) -> String {
    let near = known
        .iter()
        .find(|word| word.starts_with(given) || given.starts_with(**word) || near(word, given));
    let hint = near.map_or_else(
        || format!("It knows {}.", known.join(", ")),
        |word| format!("Did you mean {word}?"),
    );
    format!("{what} has no field {given}. {hint}")
}

fn near(one: &str, other: &str) -> bool {
    let (mut one, mut other): (Vec<char>, Vec<char>) =
        (one.chars().collect(), other.chars().collect());
    if one.len().abs_diff(other.len()) > 1 {
        return false;
    }
    one.sort_unstable();
    other.sort_unstable();
    let differs = one.iter().filter(|letter| !other.contains(letter)).count()
        + other.iter().filter(|letter| !one.contains(letter)).count();
    differs <= 1
}

pub(crate) fn text(value: &Item, what: &str) -> Result<String, Fault> {
    value
        .get_ref()
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| (value.span(), format!("{what} has to be a text in quotes")))
}

pub(crate) fn number(value: &Item, what: &str) -> Result<f64, Fault> {
    let given = value.get_ref();
    let read = given
        .as_float()
        .map(|float| float.as_str().to_owned())
        .or_else(|| given.as_integer().map(|whole| whole.as_str().to_owned()))
        .and_then(|number| number.replace('_', "").parse::<f64>().ok())
        .filter(|number| number.is_finite());
    read.ok_or_else(|| (value.span(), format!("{what} has to be a number")))
}

pub(crate) fn table<'a, 'b>(value: &'b Item<'a>, what: &str) -> Result<&'b Table<'a>, Fault> {
    value
        .get_ref()
        .as_table()
        .ok_or_else(|| (value.span(), format!("{what} has to be a table")))
}

pub(crate) fn share(value: &Item, what: &str) -> Result<f32, Fault> {
    let share = number(value, what)?;
    if (0.0..=1.0).contains(&share) {
        Ok(share as f32)
    } else {
        let why = format!("{what} is a share of the screen, from 0 to 1");
        Err((value.span(), why))
    }
}

pub(crate) fn aim(value: &Item, what: &str) -> Result<Aim, Fault> {
    const KNOWN: [&str; 6] = ["role", "name", "id", "nth", "at", "from"];
    if let Some(name) = value.get_ref().as_str() {
        return Ok(Aim {
            name: Some(name.to_owned()),
            ..Aim::default()
        });
    }
    let mut aim = Aim::default();
    for (key, value) in table(value, what)? {
        match key.get_ref().as_ref() {
            "role" => aim.role = Some(text(value, "role")?),
            "name" => aim.name = Some(text(value, "name")?),
            "id" => aim.id = Some(text(value, "id")?),
            "from" => aim.from = Some(text(value, "from")?),
            "nth" => {
                let nth = number(value, "nth")?;
                if nth < 1.0 || nth.fract() != 0.0 {
                    return Err((value.span(), "nth counts from 1".to_owned()));
                }
                aim.nth = Some(nth as usize);
            }
            "at" => {
                let pair = value.get_ref().as_array().filter(|pair| pair.len() == 2);
                let pair = pair.ok_or_else(|| {
                    (value.span(), "at is [across, down], from 0 to 1".to_owned())
                })?;
                let mut sides = pair.iter().map(|side| share(side, "at"));
                if let (Some(across), Some(down)) = (sides.next(), sides.next()) {
                    aim.at = Some((across?, down?));
                }
            }
            other => return Err((key.span(), unknown("a target", other, &KNOWN))),
        }
    }
    if aim.is_empty() {
        let why = "a target needs a role, a name, an id or a place";
        return Err((value.span(), why.to_owned()));
    }
    Ok(aim)
}
