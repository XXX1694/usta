use std::collections::BTreeMap;

use ade_devices::{Key, Node};

use crate::aim::{Aim, names_on, short};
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
    is_open: bool,
}

impl Recorder {
    pub fn on(platform: Platform, device: &str) -> Self {
        Self {
            platform,
            device: device.to_owned(),
            draft: Draft::default(),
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
            let name = self.placeholder(label, how);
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

    fn placeholder(&self, label: &str, how: Privacy) -> String {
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
        match how {
            _ if has_letters => plain.to_owned(),
            Privacy::Secret => "password".to_owned(),
            _ => UNNAMED.to_owned(),
        }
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

    pub fn finished(&mut self) -> Draft {
        self.is_open = false;
        let mut draft = self.draft.clone();
        if draft.scenario.apps.is_empty() {
            draft.remarks.insert(0, NO_APP.to_owned());
        }
        draft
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

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Node {
        let named = |role: &str, name: &str, reference: &str| Node {
            name: name.to_owned(),
            reference: reference.to_owned(),
            ..Node::new(role)
        };
        Node {
            children: vec![
                named("heading", "Cart", "e2"),
                named("text", "Cart is ready", "e3"),
                named("textbox", "PIN code", "e4"),
            ],
            ..Node::new("screen")
        }
    }

    fn phone() -> Recorder {
        Recorder::on(Platform::Android, "Pixel 9")
    }

    #[test]
    fn a_run_is_recorded_from_the_last_opening_of_the_app() {
        let mut recorder = phone();
        recorder.opened("com.old");
        recorder.tapped(Aim::named("button", "Old"));
        recorder.opened("com.shop");
        recorder.tapped(Aim::named("button", "Sign in"));
        recorder.begun("Sign in");
        recorder.opened("com.shop/.Cart");
        recorder.swiped((200, 700), (210, 300), Some((400, 800)));
        recorder.pressed(Key::Back);
        let there = Claim::There(Aim::named("text", "1 item"));
        recorder.checked("One item", true, there, None);
        let draft = recorder.finished();
        assert_eq!(draft.scenario.name, "Sign in");
        assert_eq!(draft.scenario.apps[&Platform::Android], "com.shop");
        let words: Vec<String> = draft.scenario.steps.iter().map(Step::words).collect();
        assert_eq!(
            words,
            [
                "Tap the button \"Sign in\"",
                "Open com.shop/.Cart",
                "Swipe up",
                "Press back",
                "Check: One item",
            ]
        );
        let Act::Swipe { by, .. } = draft.scenario.steps[2].act else {
            panic!("not a swipe");
        };
        assert_eq!((by, draft.remarks.len()), (0.5, 0));
        let named = draft.named(Some("Two"), "");
        assert_eq!(named.scenario.name, "Two");
        assert_eq!(named.missing_apps().len(), 2);
    }

    #[test]
    fn only_what_is_surely_no_secret_is_written_down() {
        let mut recorder = phone();
        recorder.opened("com.shop");
        let page = page();
        recorder.typed("a {b}", None, None, Privacy::Open);
        recorder.typed("1234", None, page.children.last(), Privacy::Secret);
        recorder.typed("hunter2", None, None, Privacy::Secret);
        recorder.typed("maybe", None, None, Privacy::Unknown);
        let draft = recorder.finished();
        let written = crate::write(&draft.scenario);
        for secret in ["1234", "hunter2", "maybe"] {
            assert!(!written.contains(secret), "{written}");
        }
        assert!(written.contains("type = \"a {{b}\""), "{written}");
        assert_eq!(
            draft.scenario.placeholders(),
            ["pin_code", "password", "typed"]
        );
        assert!(draft.remarks[0].contains("Step 4 types {typed}"));
        assert!(
            crate::read("a.toml", &format!("{written}\n")).is_err(),
            "it has no name yet"
        );
    }

    #[test]
    fn a_check_without_a_target_is_read_from_its_words_or_said_to_compare_nothing() {
        let mut recorder = phone();
        recorder.opened("com.shop");
        recorder.begun("Cart");
        let page = page();
        let words = |text: &str| Claim::Words(text.to_owned());
        recorder.checked("Ready", true, words("The cart is ready now"), Some(&page));
        recorder.checked("Pretty", true, words("It looks good"), Some(&page));
        recorder.checked("Broken", false, words("The cart is empty"), Some(&page));
        let draft = recorder.finished();
        assert_eq!(
            draft.scenario.steps[0].act,
            Act::Check {
                name: "Ready".to_owned(),
                of: Aim::named("text", "Cart is ready"),
                expect: Expect::There,
            }
        );
        assert_eq!(draft.scenario.steps[1].act, Act::Note("Pretty".to_owned()));
        assert_eq!(draft.scenario.steps.len(), 2);
        assert!(draft.remarks[1].contains("nothing to compare with"));
        assert!(draft.remarks[2].contains("had failed and was left out"));
    }

    #[test]
    fn a_run_without_an_opened_app_says_so() {
        let mut recorder = phone();
        recorder.begun("Cart");
        assert_eq!(recorder.finished().remarks, [NO_APP]);
    }
}
