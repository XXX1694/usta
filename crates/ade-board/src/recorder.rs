use std::collections::BTreeMap;

use ade_devices::{Key, Node};

use crate::aim::{Aim, names_on, short};
use crate::hidden::hide;
use crate::scenario::{Act, Expect, Platform, Scenario, Step, Way, escaped};

const SHORTEST_NAME: usize = 3;
const UNNAMED: &str = "typed";
const NOT_SURE: &str = "typed into a field that could not be named";
const NO_APP: &str = "No app was opened before the run: add the app of each platform under [apps].";

#[derive(Clone, Debug, PartialEq)]
pub enum Claim {
    There(Aim),
    Gone(String),
    Enabled(Aim),
    Disabled(Aim),
    Value(Aim, String),
    Words(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Privacy {
    Open,
    Secret,
    Unknown,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub scenario: Scenario,
    pub remarks: Vec<String>,
}

pub struct Recorder {
    platform: Platform,
    device: String,
    draft: Draft,
    hidden: BTreeMap<String, String>,
    is_open: bool,
}

impl Recorder {
    pub fn on(platform: Platform, device: &str) -> Self {
        Self {
            platform,
            device: device.to_owned(),
            draft: Draft::default(),
            hidden: BTreeMap::new(),
            is_open: false,
        }
    }

    pub fn device(&self) -> &str {
        &self.device
    }

    fn keep(&mut self, act: Act) {
        self.draft.scenario.steps.push(Step::from(act));
    }

    fn remark(&mut self, words: String) {
        self.draft.remarks.push(words);
    }

    pub fn opened(&mut self, target: &str) {
        if self.is_open && !self.draft.scenario.apps.is_empty() {
            self.keep(Act::Open(target.to_owned()));
            return;
        }
        if !self.is_open {
            self.draft = Draft::default();
            self.hidden.clear();
        }
        let apps = &mut self.draft.scenario.apps;
        apps.insert(self.platform, target.to_owned());
    }

    pub fn tapped(&mut self, aim: Aim) {
        if aim.at.is_some() {
            let step = self.draft.scenario.steps.len() + 1;
            self.remark(format!(
                "Step {step} taps {}, because nothing there has a name: it may miss on another \
                 screen.",
                aim.words()
            ));
        }
        self.keep(Act::Tap(aim));
    }

    pub fn typed(&mut self, text: &str, into: Option<Aim>, field: Option<&Node>, how: Privacy) {
        let text = if how == Privacy::Open {
            escaped(text)
        } else {
            let label = field.map(|field| field.name.trim()).unwrap_or_default();
            let words = match (how, label) {
                (Privacy::Unknown, "") => NOT_SURE.to_owned(),
                (Privacy::Secret, "") => "a password".to_owned(),
                (_, label) => format!("for the field {}", short(label)),
            };
            let name = self.placeholder(label, how, text);
            self.hidden.insert(name.clone(), text.to_owned());
            if how == Privacy::Unknown {
                let step = self.draft.scenario.steps.len() + 1;
                self.remark(format!(
                    "Step {step} types {{{name}}}, because the field could not be told from a \
                     password field: write the text into the file if it is no secret."
                ));
            }
            self.draft.scenario.secrets.insert(name.clone(), words);
            format!("{{{name}}}")
        };
        self.keep(Act::Type { text, into });
    }

    fn placeholder(&self, label: &str, how: Privacy, value: &str) -> String {
        let plain: String = label
            .to_lowercase()
            .chars()
            .map(|letter| {
                if letter.is_ascii_alphanumeric() {
                    letter
                } else {
                    '_'
                }
            })
            .collect();
        let plain = plain.trim_matches('_');
        let has_letters = plain.chars().any(|letter| letter.is_ascii_alphabetic());
        let first = match how {
            _ if has_letters => plain,
            Privacy::Secret => "password",
            _ => UNNAMED,
        };
        let is_free = |name: &String| self.hidden.get(name).is_none_or(|known| known == value);
        let numbered = (2..).map(|number| format!("{first}_{number}"));
        std::iter::once(first.to_owned())
            .chain(numbered)
            .find(is_free)
            .unwrap_or_default()
    }

    pub fn pressed(&mut self, key: Key) {
        self.keep(Act::Press(key));
    }

    pub fn swiped(&mut self, from: (i32, i32), to: (i32, i32), size: Option<(i32, i32)>) {
        let (across, down) = (to.0 - from.0, to.1 - from.1);
        let sideways = across.abs() > down.abs();
        let way = match (sideways, across > 0, down > 0) {
            (true, true, _) => Way::Right,
            (true, false, _) => Way::Left,
            (false, _, true) => Way::Down,
            (false, _, false) => Way::Up,
        };
        let by = size.map_or(0.5, |(width, height)| {
            let (moved, side) = if sideways {
                (across, width)
            } else {
                (down, height)
            };
            (moved.abs() as f32 / side.max(1) as f32).clamp(0.05, 1.0)
        });
        let by = (by * 20.0).round() / 20.0;
        self.keep(Act::Swipe { way, by, on: None });
    }

    pub fn begun(&mut self, name: &str) {
        self.is_open = true;
        self.draft.scenario.name = name.trim().to_owned();
    }

    pub fn checked(&mut self, name: &str, passed: bool, claim: Claim, page: Option<&Node>) {
        if !passed {
            self.remark(format!(
                "The check \"{}\" had failed and was left out.",
                short(name)
            ));
            return;
        }
        let (of, expect) = match claim {
            Claim::There(aim) => (aim, Expect::There),
            Claim::Enabled(aim) => (aim, Expect::Enabled),
            Claim::Disabled(aim) => (aim, Expect::Disabled),
            Claim::Value(aim, value) => (aim, Expect::Value(value)),
            Claim::Gone(gone) => (
                Aim {
                    name: Some(gone),
                    ..Aim::default()
                },
                Expect::Gone,
            ),
            Claim::Words(words) => match guessed(&words, page, &self.device) {
                Some(aim) => {
                    self.remark(format!(
                        "The check \"{}\" compares that {} is there, read from its words.",
                        short(name),
                        aim.words()
                    ));
                    (aim, Expect::There)
                }
                None => {
                    self.remark(format!(
                        "The check \"{}\" has nothing to compare with and will not be checked: \
                         pass ref or gone to verify_check, or edit the file.",
                        short(name)
                    ));
                    self.keep(Act::Note(name.to_owned()));
                    return;
                }
            },
        };
        self.keep(Act::Check {
            name: name.to_owned(),
            of,
            expect,
        });
    }

    pub fn plays(&mut self, step: &Step) {
        self.draft.scenario.steps.push(step.clone());
    }

    pub fn so_far(&self) -> Option<Draft> {
        (!self.is_open).then(|| self.written())
    }

    pub fn finished(&mut self) -> Draft {
        self.is_open = false;
        self.written()
    }

    fn written(&self) -> Draft {
        let mut draft = self.draft.clone();
        for step in &mut draft.scenario.steps {
            hide_in_step(step, &self.hidden);
        }
        for remark in &mut draft.remarks {
            *remark = hide(remark, &self.hidden);
        }
        if draft.scenario.apps.is_empty() {
            draft.remarks.insert(0, NO_APP.to_owned());
        }
        draft
    }
}

fn hide_in_step(step: &mut Step, hidden: &BTreeMap<String, String>) {
    let aim_of = |aim: &mut Aim| {
        for text in [&mut aim.name, &mut aim.id].into_iter().flatten() {
            *text = hide(text, hidden);
        }
    };
    match &mut step.act {
        Act::Open(text) | Act::Note(text) => *text = hide(text, hidden),
        Act::Tap(aim) | Act::WaitFor(aim) => aim_of(aim),
        Act::Type { into, .. } => into.iter_mut().for_each(aim_of),
        Act::Swipe { on, .. } => on.iter_mut().for_each(aim_of),
        Act::Check { name, of, expect } => {
            *name = hide(name, hidden);
            aim_of(of);
            if let Expect::Text(text) | Expect::Value(text) = expect {
                *text = hide(text, hidden);
            }
        }
        Act::Press(_) | Act::Wait(_) => {}
    }
}

impl Draft {
    pub fn named(mut self, name: Option<&str>, about: &str) -> Self {
        if let Some(name) = name {
            self.scenario.name = name.trim().to_owned();
        }
        self.scenario.about = about.trim().to_owned();
        self
    }

    pub fn missing_apps(&self) -> BTreeMap<Platform, &'static str> {
        Platform::ALL
            .into_iter()
            .filter(|platform| !self.scenario.apps.contains_key(platform))
            .map(|platform| (platform, platform.word()))
            .collect()
    }
}

fn guessed(words: &str, page: Option<&Node>, device: &str) -> Option<Aim> {
    let page = page?;
    let lower = words.to_lowercase();
    let name = names_on(page)
        .into_iter()
        .filter(|name| name.chars().count() >= SHORTEST_NAME)
        .filter(|name| lower.contains(&name.to_lowercase()))
        .max_by_key(|name| name.chars().count())?;
    let only_the_name = Aim {
        name: Some(name),
        ..Aim::default()
    };
    let found = only_the_name.find(page)?;
    let node = found.node()?;
    Some(Aim::of(node, page, device))
}
