use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Duration;

use ade_devices::Key;

use crate::aim::Aim;
use crate::fields::{Fault, Item, Table, aim, number, share, table, text, unknown};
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

pub(crate) fn read_step(text: &str) -> Result<Step, String> {
    let table = Table::parse(text).map_err(|error| error.message().replace('\n', ", "))?;
    let steps = table
        .get_ref()
        .iter()
        .find(|(key, _)| key.get_ref() == "steps");
    let read = steps.map(|(_, value)| self::steps(value));
    let mut read = read.unwrap_or(Ok(Vec::new())).map_err(|(_, why)| why)?;
    read.pop().ok_or_else(|| "the step is empty".to_owned())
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
