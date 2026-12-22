use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Duration;

use ade_devices::Key;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::aim::Aim;
use crate::scenario::{Act, Expect, Platform, Scenario, Step, VERSION, Way};

const TOP: [&str; 6] = ["version", "name", "about", "apps", "secrets", "steps"];
const VERBS: [&str; 9] = [
    "open", "tap", "type", "key", "swipe", "wait", "wait_for", "check", "note",
];
const EXPECTS: [&str; 4] = ["there", "gone", "enabled", "disabled"];
const HALF: f32 = 0.5;
const LONGEST_WAIT: f64 = 120.0;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{file}, line {line}: {why}")]
pub struct Unreadable {
    pub file: String,
    pub line: usize,
    pub why: String,
}

type Table<'a> = DeTable<'a>;
type Item<'a> = Spanned<DeValue<'a>>;
type Fault = (Range<usize>, String);

pub fn read(file: &str, text: &str) -> Result<Scenario, Unreadable> {
    let told = |(span, why): Fault| Unreadable {
        file: file.to_owned(),
        line: text[..span.start.min(text.len())].matches('\n').count() + 1,
        why,
    };
    let table = Table::parse(text).map_err(|error| {
        told((
            error.span().unwrap_or_default(),
            error.message().replace('\n', ", "),
        ))
    })?;
    scenario(table.get_ref()).map_err(told)
}

fn scenario(table: &Table) -> Result<Scenario, Fault> {
    let version = table
        .iter()
        .find(|(key, _)| key.get_ref() == "version")
        .ok_or((
            0..0,
            format!("the version is missing, write version = {VERSION}"),
        ))?;
    let given = version.1.get_ref().as_integer().map(ToString::to_string);
    if given.as_deref() != Some(VERSION.to_string().as_str()) {
        let given = given.unwrap_or_else(|| "something else".to_owned());
        return Err((
            version.1.span(),
            format!("this Usta reads version {VERSION}, the file says {given}"),
        ));
    }
    let mut read = Scenario::default();
    for (key, value) in table {
        match key.get_ref().as_ref() {
            "version" => {}
            "name" => read.name = text(value, "name")?,
            "about" => read.about = text(value, "about")?,
            "apps" => read.apps = apps(value)?,
            "secrets" => read.secrets = words(value)?,
            "steps" => read.steps = steps(value)?,
            other => return Err((key.span(), unknown("a scenario", other, &TOP))),
        }
    }
    if read.name.trim().is_empty() {
        return Err((0..0, "the name is missing".to_owned()));
    }
    if read.steps.is_empty() {
        return Err((0..0, "there are no steps".to_owned()));
    }
    let undeclared = read
        .placeholders()
        .into_iter()
        .find(|name| !read.secrets.contains_key(*name))
        .map(|name| format!("{{{name}}} is used but not described under [secrets]"));
    match undeclared {
        Some(why) => Err((0..0, why)),
        None => Ok(read),
    }
}

fn unknown(what: &str, given: &str, known: &[&str]) -> String {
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

fn text(value: &Item, what: &str) -> Result<String, Fault> {
    value
        .get_ref()
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| (value.span(), format!("{what} has to be a text in quotes")))
}

fn number(value: &Item, what: &str) -> Result<f64, Fault> {
    let given = value.get_ref();
    let read = given
        .as_float()
        .map(|float| float.as_str().to_owned())
        .or_else(|| given.as_integer().map(|whole| whole.as_str().to_owned()))
        .and_then(|number| number.replace('_', "").parse::<f64>().ok())
        .filter(|number| number.is_finite());
    read.ok_or_else(|| (value.span(), format!("{what} has to be a number")))
}

fn table<'a, 'b>(value: &'b Item<'a>, what: &str) -> Result<&'b Table<'a>, Fault> {
    value
        .get_ref()
        .as_table()
        .ok_or_else(|| (value.span(), format!("{what} has to be a table")))
}

fn words(value: &Item) -> Result<BTreeMap<String, String>, Fault> {
    table(value, "secrets")?
        .iter()
        .map(|(key, value)| {
            let name = key.get_ref().to_string();
            text(value, &name).map(|words| (name.clone(), words))
        })
        .collect()
}

fn apps(value: &Item) -> Result<BTreeMap<Platform, String>, Fault> {
    let known = Platform::ALL.map(Platform::word);
    table(value, "apps")?
        .iter()
        .map(|(key, value)| {
            let name = key.get_ref();
            let platform = Platform::named(name)
                .ok_or_else(|| (key.span(), unknown("[apps]", name, &known)))?;
            Ok((platform, text(value, name)?))
        })
        .collect()
}

fn steps(value: &Item) -> Result<Vec<Step>, Fault> {
    let list = value
        .get_ref()
        .as_array()
        .ok_or_else(|| (value.span(), "steps are written as [[steps]]".to_owned()))?;
    list.iter().map(step).collect()
}

struct Fields<'a, 'b> {
    span: Range<usize>,
    table: &'b Table<'a>,
}

impl<'a, 'b> Fields<'a, 'b> {
    fn get(&self, name: &str) -> Option<&'b Item<'a>> {
        self.table
            .iter()
            .find(|(key, _)| key.get_ref() == name)
            .map(|(_, value)| value)
    }

    fn aim(&self, name: &str) -> Result<Option<Aim>, Fault> {
        self.get(name).map(|value| aim(value, name)).transpose()
    }

    fn only(&self, verb: &str, more: &[&str]) -> Result<(), Fault> {
        let platforms = Platform::ALL.map(Platform::word);
        for (key, _) in self.table {
            let name = key.get_ref().as_ref();
            if name != verb && !more.contains(&name) && !platforms.contains(&name) {
                let known: Vec<&str> = more.iter().chain(&platforms).copied().collect();
                return Err((
                    key.span(),
                    unknown(&format!("a step with {verb}"), name, &known),
                ));
            }
        }
        Ok(())
    }
}

fn step(value: &Item) -> Result<Step, Fault> {
    let fields = Fields {
        span: value.span(),
        table: table(value, "a step")?,
    };
    let verbs: Vec<&str> = VERBS
        .into_iter()
        .filter(|verb| fields.get(verb).is_some())
        .collect();
    let verb = match verbs.as_slice() {
        [verb] => *verb,
        [] => {
            let platforms = Platform::ALL.map(Platform::word);
            let stray = fields
                .table
                .iter()
                .filter(|(key, _)| !platforms.contains(&key.get_ref().as_ref()))
                .min_by_key(|(key, _)| key.span().start);
            return Err(stray.map_or_else(
                || (fields.span.clone(), "the step is empty".to_owned()),
                |(key, _)| (key.span(), unknown("a step", key.get_ref(), &VERBS)),
            ));
        }
        [one, other, ..] => {
            return Err((
                fields.span.clone(),
                format!("one step does one thing, this one says {one} and {other}"),
            ));
        }
    };
    let Some(given) = fields.get(verb) else {
        return Err((fields.span.clone(), "the step is empty".to_owned()));
    };
    let act = act(&fields, verb, given)?;
    let mut own = BTreeMap::new();
    for platform in Platform::ALL {
        if let Some(aim) = fields.aim(platform.word())? {
            own.insert(platform, aim);
        }
    }
    let step = Step { act, own };
    if !step.own.is_empty() && !step.has_a_target() {
        return Err((
            fields.span.clone(),
            format!("a step with {verb} looks for nothing, so a platform has no target of its own"),
        ));
    }
    Ok(step)
}

fn act(fields: &Fields, verb: &str, given: &Item) -> Result<Act, Fault> {
    match verb {
        "open" => {
            fields.only(verb, &[])?;
            Ok(Act::Open(text(given, verb)?))
        }
        "tap" => {
            fields.only(verb, &[])?;
            Ok(Act::Tap(aim(given, verb)?))
        }
        "type" => {
            fields.only(verb, &["into"])?;
            Ok(Act::Type {
                text: text(given, verb)?,
                into: fields.aim("into")?,
            })
        }
        "key" => {
            fields.only(verb, &[])?;
            let name = text(given, verb)?;
            Key::named(&name).map(Act::Press).ok_or_else(|| {
                let known = Key::ALL.map(Key::name).join(", ");
                (
                    given.span(),
                    format!("there is no key {name}. Known: {known}"),
                )
            })
        }
        "swipe" => {
            fields.only(verb, &["by", "on"])?;
            let named = text(given, verb)?;
            let way = Way::ALL.into_iter().find(|way| way.word() == named);
            let way = way.ok_or_else(|| {
                (
                    given.span(),
                    "a swipe goes up, down, left or right".to_owned(),
                )
            })?;
            let by = match fields.get("by") {
                Some(by) => share(by, "by")?,
                None => HALF,
            };
            Ok(Act::Swipe {
                way,
                by,
                on: fields.aim("on")?,
            })
        }
        "wait" => {
            fields.only(verb, &[])?;
            let seconds = number(given, "wait, in seconds,")?;
            if !(0.0..=LONGEST_WAIT).contains(&seconds) {
                let why = format!("wait takes 0 to {LONGEST_WAIT} seconds");
                return Err((given.span(), why));
            }
            Ok(Act::Wait(Duration::from_secs_f64(seconds)))
        }
        "wait_for" => {
            fields.only(verb, &[])?;
            Ok(Act::WaitFor(aim(given, verb)?))
        }
        "note" => {
            fields.only(verb, &[])?;
            Ok(Act::Note(text(given, verb)?))
        }
        _ => check(fields, given),
    }
}

fn check(fields: &Fields, given: &Item) -> Result<Act, Fault> {
    fields.only(
        "check",
        &[
            "there", "gone", "enabled", "disabled", "of", "text", "value",
        ],
    )?;
    let name = text(given, "check")?;
    let mut found: Vec<(Aim, Expect)> = Vec::new();
    for word in EXPECTS {
        if let Some(aim) = fields.aim(word)? {
            let expect = match word {
                "there" => Expect::There,
                "gone" => Expect::Gone,
                "enabled" => Expect::Enabled,
                _ => Expect::Disabled,
            };
            found.push((aim, expect));
        }
    }
    if let Some(of) = fields.aim("of")? {
        let expect = match (fields.get("text"), fields.get("value")) {
            (Some(wanted), None) => Expect::Text(text(wanted, "text")?),
            (None, Some(wanted)) => Expect::Value(text(wanted, "value")?),
            _ => {
                let why = "a check with of needs either text or value";
                return Err((fields.span.clone(), why.to_owned()));
            }
        };
        found.push((of, expect));
    }
    match (found.pop(), found.is_empty()) {
        (Some((of, expect)), true) => Ok(Act::Check { name, of, expect }),
        _ => Err((
            fields.span.clone(),
            "a check compares one thing: there, gone, enabled, disabled, or of with text or value"
                .to_owned(),
        )),
    }
}

fn share(value: &Item, what: &str) -> Result<f32, Fault> {
    let share = number(value, what)?;
    if (0.0..=1.0).contains(&share) {
        Ok(share as f32)
    } else {
        let why = format!("{what} is a share of the screen, from 0 to 1");
        Err((value.span(), why))
    }
}

fn aim(value: &Item, what: &str) -> Result<Aim, Fault> {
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
