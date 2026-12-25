use ade_words::{self as say, Told, Tongue, said_in, tongue, turned};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::deeds::{self, Tense};
use crate::letter;
use crate::session::PermissionMode;
use crate::toil::Toil;
use crate::wish::Wish;

const IS: &str = "is";
const DEED: &str = "deed";
const TOOL: &str = "tool";
const NAMED: &str = "named";
const RUNS: &str = "runs";
const WANTS: &str = "wants";
const WISH: &str = "wish";
const CUT: char = '…';

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact {
    Told(Told),
    Deed { tool: String, named: Option<String> },
    Runs(Wish),
    Wants(Wish),
}

impl From<Told> for Fact {
    fn from(told: Told) -> Self {
        Self::Told(told)
    }
}

impl Fact {
    pub fn say(&self) -> String {
        match self {
            Fact::Told(Told::NotResumed { why }) => {
                let why = turned(why).to_owned();
                Told::NotResumed { why }.say()
            }
            Fact::Told(Told::WritingTo { who }) => {
                let who = letter::shown(who).to_owned();
                Told::WritingTo { who }.say()
            }
            Fact::Told(Told::InAnotherMode { now, wanted }) => {
                let (now, wanted) = (PermissionMode::shown(now), PermissionMode::shown(wanted));
                Told::InAnotherMode { now, wanted }.say()
            }
            Fact::Told(told) => told.say(),
            Fact::Deed { tool, named } => deeds::say(tool, Tense::Running, named.as_deref()),
            Fact::Runs(wish) => wish.doing(),
            Fact::Wants(wish) => wish.wants(),
        }
    }

    pub fn of_claude(&self) -> String {
        let said = self.say();
        let is_an_act = match self {
            Fact::Runs(_) => true,
            Fact::Wants(_) => false,
            Fact::Deed { tool, .. } => tongue() == Tongue::English && deeds::is_known(tool),
            Fact::Told(told) => matches!(
                told,
                Told::Reading { .. }
                    | Told::Editing { .. }
                    | Told::Writing { .. }
                    | Told::WritingTo { .. }
                    | Told::SearchingTheProject
                    | Told::SearchingTheWeb
                    | Told::AskingYou
                    | Told::UpdatingTasks
                    | Told::GettingTools
                    | Told::Thinking
                    | Told::Working
                    | Told::FixingChecks
                    | Told::Compacting
            ),
        };
        match is_an_act {
            true => say::crew::claude_does(say::small(&said)),
            false => said,
        }
    }

    pub fn in_english(&self) -> String {
        said_in(Tongue::English, || self.say())
    }

    pub fn recalled(text: &str) -> Option<Self> {
        let told = Told::recalled(text).map(Self::of_old);
        told.or_else(|| {
            let (tool, named) = deeds::recalled(text)?;
            Some(Self::Deed { tool, named })
        })
    }

    fn of_old(told: Told) -> Self {
        match told {
            Told::Running { command } => Self::Runs(Wish::of_request(deeds::SHELL_TOOL, &command)),
            Told::AllowTool { tool, what } => Self::Wants(Wish::of_request(&tool, &what)),
            told => Self::Told(told),
        }
    }

    pub fn is(&self, told: &Told) -> bool {
        matches!(self, Fact::Told(own) if own == told)
    }

    pub(crate) fn is_told_by(&self, text: &str) -> bool {
        let tells = |own: &str| {
            own == text
                || text
                    .strip_suffix(CUT)
                    .is_some_and(|text| own.starts_with(text))
        };
        match self {
            Fact::Told(told) => {
                tells(&told.in_english()) || Told::once_said(text).as_ref() == Some(told)
            }
            Fact::Runs(_) | Fact::Wants(_) => tells(&self.in_english()),
            Fact::Deed { tool, named } => {
                let say = |tense| deeds::say(tool, tense, named.as_deref());
                let said = |tense| said_in(Tongue::English, || say(tense));
                [Tense::Running, Tense::Done, Tense::Asked]
                    .into_iter()
                    .any(|tense| tells(&said(tense)))
            }
        }
    }

    pub fn toil(&self) -> Toil {
        let told = match self {
            Fact::Deed { tool, .. } => return deeds::toil(tool),
            Fact::Runs(wish) | Fact::Wants(wish) => return wish.toil(),
            Fact::Told(told) => told,
        };
        match told {
            Told::Reading { .. }
            | Told::SearchingTheProject
            | Told::SearchingTheWeb
            | Told::CheckRuns { .. } => Toil::Reads,
            Told::Editing { .. }
            | Told::Writing { .. }
            | Told::WritingTo { .. }
            | Told::UpdatingTasks
            | Told::Working
            | Told::FixingChecks => Toil::Writes,
            Told::Checking { .. } => Toil::Checks,
            Told::SubagentsWorking { .. } | Told::WorkflowWorking | Told::SentASubagent { .. } => {
                Toil::Waits
            }
            _ => Toil::Thinks,
        }
    }

    fn written(&self) -> Map<String, Value> {
        let mut written = Map::new();
        let mut put = |name: &str, value: String| {
            written.insert(name.to_owned(), Value::String(value));
        };
        match self {
            Fact::Told(told) => {
                put(IS, told.key().to_owned());
                for (name, value) in told.parts() {
                    put(name, value);
                }
            }
            Fact::Deed { tool, named } => {
                put(IS, DEED.to_owned());
                put(TOOL, tool.clone());
                if let Some(named) = named {
                    put(NAMED, named.clone());
                }
            }
            Fact::Runs(wish) => {
                put(IS, RUNS.to_owned());
                written.extend(kept(wish));
            }
            Fact::Wants(wish) => {
                put(IS, WANTS.to_owned());
                written.extend(kept(wish));
            }
        }
        written
    }

    fn read(written: &Map<String, Value>) -> Option<Self> {
        let part = |name: &str| written.get(name)?.as_str().map(str::to_owned);
        let wish = || Wish::deserialize(written.get(WISH)?).ok();
        let key = part(IS)?;
        match key.as_str() {
            DEED => Some(Fact::Deed {
                tool: part(TOOL)?,
                named: part(NAMED),
            }),
            RUNS => wish().map(Fact::Runs),
            WANTS => wish().map(Fact::Wants),
            _ => Told::of(&key, part).map(Self::Told),
        }
    }
}

fn kept(wish: &Wish) -> Option<(String, Value)> {
    let wish = serde_json::to_value(wish).ok()?;
    Some((WISH.to_owned(), wish))
}

impl Serialize for Fact {
    fn serialize<S: Serializer>(&self, into: S) -> Result<S::Ok, S::Error> {
        self.written().serialize(into)
    }
}

impl<'de> Deserialize<'de> for Fact {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let written = Map::deserialize(from)?;
        Fact::read(&written).ok_or_else(|| D::Error::custom("a fact this Usta does not know"))
    }
}

pub(crate) fn if_known<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Fact>, D::Error> {
    let written = Value::deserialize(from)?;
    Ok(written.as_object().and_then(Fact::read))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub(crate) text: String,
    pub(crate) fact: Option<Fact>,
}

impl Line {
    pub fn told(fact: impl Into<Fact>, text: String) -> Self {
        Self {
            text,
            fact: Some(fact.into()),
        }
    }

    pub fn recalled(text: impl Into<String>) -> Self {
        let text = text.into();
        match Fact::recalled(&text) {
            Some(fact @ (Fact::Runs(_) | Fact::Wants(_))) => fact.into(),
            fact => Self { text, fact },
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn fact(&self) -> Option<&Fact> {
        self.fact.as_ref()
    }

    pub fn map(self, change: impl FnOnce(&str) -> String) -> Self {
        Self {
            text: change(&self.text),
            fact: self.fact,
        }
    }
}

impl From<Fact> for Line {
    fn from(fact: Fact) -> Self {
        Self {
            text: fact.in_english(),
            fact: Some(fact),
        }
    }
}

impl From<Told> for Line {
    fn from(told: Told) -> Self {
        Fact::Told(told).into()
    }
}

impl From<String> for Line {
    fn from(text: String) -> Self {
        Self { text, fact: None }
    }
}

impl From<&str> for Line {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

impl From<&String> for Line {
    fn from(text: &String) -> Self {
        text.clone().into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Memory {
    Nothing,
    WholeSentences,
    AnySentence,
}

pub(crate) fn fact_of(text: &str, fact: Option<&Fact>, memory: Memory) -> Option<Fact> {
    if let Some(fact) = fact.filter(|fact| fact.is_told_by(text)) {
        return Some(fact.clone());
    }
    match memory {
        Memory::Nothing => None,
        Memory::WholeSentences => Told::exactly(text).map(Fact::Told),
        Memory::AnySentence => Fact::recalled(text),
    }
}

pub(crate) fn said(text: &str, fact: Option<&Fact>, memory: Memory) -> String {
    if tongue() == Tongue::English {
        return text.to_owned();
    }
    fact_of(text, fact, memory).map_or_else(|| text.to_owned(), |fact| fact.say())
}

#[cfg(test)]
mod tests {
    use ade_words::here;

    use super::*;
    use crate::wish;

    fn reading() -> Fact {
        Told::Reading {
            file: "split.rs".to_owned(),
        }
        .into()
    }

    #[test]
    fn a_fact_is_kept_as_its_key_and_its_parts() {
        let deed = Fact::Deed {
            tool: "device_tap".to_owned(),
            named: Some("Sign in".to_owned()),
        };
        let runs = Fact::Runs(wish::of("npm run build"));
        let wants = Fact::Wants(wish::of("sudo rm -rf x; ./y"));
        for fact in [reading(), Told::Interrupted.into(), deed, runs, wants] {
            let kept = serde_json::to_string(&fact).unwrap();
            assert_eq!(serde_json::from_str::<Fact>(&kept).unwrap(), fact, "{kept}");
        }
        assert_eq!(
            serde_json::to_string(&reading()).unwrap(),
            r#"{"is":"reading","file":"split.rs"}"#
        );
        assert!(serde_json::from_str::<Fact>(r#"{"is":"from_later"}"#).is_err());
    }

    #[test]
    fn a_sentence_that_was_written_over_a_fact_wins() {
        let fact = reading();
        let shown = |text: &str| said(text, Some(&fact), Memory::WholeSentences);
        let _here = here(Tongue::Russian);
        assert_eq!(shown("Reading split.rs"), "Читает split.rs");
        assert_eq!(shown("Reading sp…"), "Читает split.rs");
        assert_eq!(shown("All tests pass"), "All tests pass");
        assert_eq!(shown("Interrupted"), "Прервано");
        assert_eq!(shown("Editing a.rs"), "Editing a.rs");
        let any = said("Editing a.rs", None, Memory::AnySentence);
        assert_eq!(any, "Правит a.rs");
    }

    #[test]
    fn who_does_it_is_named_only_with_a_verb() {
        let runs = Fact::Runs(wish::of("npm test"));
        let checks = Fact::from(Told::Checking {
            name: "tests".to_owned(),
        });
        let tapping = Fact::recalled("Tapping Wait").unwrap();
        for (fact, english, russian) in [
            (
                reading(),
                "Claude is reading split.rs",
                "Claude читает split.rs",
            ),
            (runs, "Claude is running tests", "Claude прогоняет тесты"),
            (tapping, "Claude is tapping Wait", "Tapping Wait"),
            (checks, "Checking: tests", "Проверяет: tests"),
        ] {
            assert_eq!(fact.of_claude(), english);
            let _here = here(Tongue::Russian);
            assert_eq!(fact.of_claude(), russian);
        }
    }

    #[test]
    fn an_old_command_is_told_by_what_it_does() {
        let told = |text: &str| Line::recalled(text).text().to_owned();
        assert_eq!(told("Running npm test"), "Running tests");
        assert_eq!(told("Running npm test && cu…"), "Running a command");
        assert_eq!(told("Allow Bash: npm test"), "Wants to run the tests");
        assert_eq!(told("Allow Edit: lib/a.dart"), "Wants to edit a.dart");
        assert_eq!(told("Running in the terminal"), "Running in the terminal");
    }
}
