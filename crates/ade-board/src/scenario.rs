use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::Duration;

use ade_devices::Key;

use crate::aim::{Aim, short};

pub const VERSION: i64 = 1;
const HIDDEN: &str = "••••";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Platform {
    Ios,
    Android,
    Web,
}

impl Platform {
    pub const ALL: [Platform; 3] = [Platform::Ios, Platform::Android, Platform::Web];

    pub fn word(self) -> &'static str {
        match self {
            Platform::Ios => "ios",
            Platform::Android => "android",
            Platform::Web => "web",
        }
    }

    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.word() == word)
    }

    pub fn of_device(id: &str) -> Option<Self> {
        Self::named(id.split_once(':').map_or(id, |(kind, _)| kind))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

impl Way {
    pub const ALL: [Way; 4] = [Way::Up, Way::Down, Way::Left, Way::Right];

    pub fn word(self) -> &'static str {
        match self {
            Way::Up => "up",
            Way::Down => "down",
            Way::Left => "left",
            Way::Right => "right",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expect {
    There,
    Gone,
    Enabled,
    Disabled,
    Text(String),
    Value(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Open(String),
    Tap(Aim),
    Type {
        text: String,
        into: Option<Aim>,
    },
    Press(Key),
    Swipe {
        way: Way,
        by: f32,
        on: Option<Aim>,
    },
    Wait(Duration),
    WaitFor(Aim),
    Check {
        name: String,
        of: Aim,
        expect: Expect,
    },
    Note(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub act: Act,
    pub own: BTreeMap<Platform, Aim>,
}

impl From<Act> for Step {
    fn from(act: Act) -> Self {
        Self {
            act,
            own: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scenario {
    pub name: String,
    pub about: String,
    pub apps: BTreeMap<Platform, String>,
    pub secrets: BTreeMap<String, String>,
    pub steps: Vec<Step>,
}

impl Step {
    pub fn aim_on<'a>(&'a self, platform: Platform, usual: &'a Aim) -> &'a Aim {
        self.own.get(&platform).unwrap_or(usual)
    }

    pub fn has_a_target(&self) -> bool {
        match &self.act {
            Act::Tap(_) | Act::WaitFor(_) | Act::Check { .. } => true,
            Act::Type { into, .. } => into.is_some(),
            Act::Swipe { on, .. } => on.is_some(),
            _ => false,
        }
    }

    pub fn words(&self) -> String {
        match &self.act {
            Act::Open(target) => format!("Open {}", short(target)),
            Act::Tap(aim) => format!("Tap {}", aim.words()),
            Act::Type {
                text,
                into: Some(into),
            } => format!("Type {} into {}", typed(text), into.words()),
            Act::Type { text, into: None } => format!("Type {}", typed(text)),
            Act::Press(key) => format!("Press {}", key.name()),
            Act::Swipe { way, .. } => format!("Swipe {}", way.word()),
            Act::Wait(time) => format!("Wait {} s", time.as_secs_f32()),
            Act::WaitFor(aim) => format!("Wait for {}", aim.words()),
            Act::Check { name, .. } => format!("Check: {name}"),
            Act::Note(name) => format!("Not checked: {name}"),
        }
    }
}

impl Scenario {
    pub fn placeholders(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for step in &self.steps {
            if let Act::Type { text, .. } = &step.act {
                for piece in pieces(text) {
                    if let Piece::Placeholder(name) = piece
                        && !names.contains(&name)
                    {
                        names.push(name);
                    }
                }
            }
        }
        names
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece<'a> {
    Text(&'a str),
    Brace,
    Placeholder(&'a str),
}

fn is_a_name(text: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '_' || letter == '-';
    !text.is_empty() && text.chars().all(plain)
}

fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find('{') {
        let (before, after) = rest.split_at(at);
        if !before.is_empty() {
            found.push(Piece::Text(before));
        }
        let inner = &after[1..];
        if let Some(escaped) = inner.strip_prefix('{') {
            found.push(Piece::Brace);
            rest = escaped;
        } else if let Some((name, tail)) = inner.split_once('}')
            && is_a_name(name)
        {
            found.push(Piece::Placeholder(name));
            rest = tail;
        } else {
            found.push(Piece::Brace);
            rest = inner;
        }
    }
    if !rest.is_empty() {
        found.push(Piece::Text(rest));
    }
    found
}

fn typed(text: &str) -> String {
    let pieces = pieces(text);
    if let [Piece::Placeholder(name)] = pieces[..] {
        return format!("{name} {HIDDEN}");
    }
    let shown: String = pieces
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(text) => Cow::Borrowed(text),
            Piece::Brace => Cow::Borrowed("{"),
            Piece::Placeholder(name) => Cow::Owned(format!("{name} {HIDDEN}")),
        })
        .collect();
    format!("\"{}\"", short(&shown))
}

pub fn filled(text: &str, values: &BTreeMap<String, String>) -> Result<String, String> {
    pieces(text)
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(text) => Ok(text),
            Piece::Brace => Ok("{"),
            Piece::Placeholder(name) => values
                .get(name)
                .map(String::as_str)
                .ok_or_else(|| name.to_owned()),
        })
        .collect()
}

pub fn escaped(text: &str) -> String {
    text.replace('{', "{{")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_names_what_is_hidden_and_shows_no_braces() {
        let said = |text: &str| {
            let text = text.to_owned();
            Step::from(Act::Type { text, into: None }).words()
        };
        assert_eq!(said("{password}"), "Type password ••••");
        assert_eq!(said("My {code}!"), "Type \"My code ••••!\"");
        assert_eq!(said("a {{b} c"), "Type \"a {b} c\"");
    }

    #[test]
    fn a_placeholder_takes_its_value_and_a_plain_brace_stays() {
        let values = BTreeMap::from([("password".to_owned(), "hunter2".to_owned())]);
        let fill = |text: &str| filled(text, &values);
        assert_eq!(fill("{password}!").as_deref(), Ok("hunter2!"));
        assert_eq!(fill("a {{b} { c").as_deref(), Ok("a {b} { c"));
        assert_eq!(fill("{code}"), Err("code".to_owned()));
        let typed = "{\"json\": {password}}";
        assert_eq!(fill(&escaped(typed)).as_deref(), Ok(typed));
    }
}
