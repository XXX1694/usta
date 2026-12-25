use serde::Deserialize;
use serde_json::{Value, json};

use crate::may::Decision;
use crate::said::{Call, seen_line, unless_odd};

const ALLOWS: &str = "allow_once";
const ALLOWS_FOR_EVER: &str = "allow_always";
const REFUSES: &str = "reject";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Choice {
    option_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    kind: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Choices(Vec<Choice>);

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Asked {
    pub(crate) session_id: String,
    pub(crate) tool_call: Call,
    #[serde(default, deserialize_with = "unless_odd")]
    options: Option<Vec<Choice>>,
}

impl Asked {
    pub(crate) fn choices(&self) -> Choices {
        let options = self.options.iter().flatten();
        let options = options.filter(|choice| choice.kind != ALLOWS_FOR_EVER);
        Choices(options.cloned().collect())
    }
}

pub(crate) fn cancelled() -> Value {
    json!({ "outcome": { "outcome": "cancelled" } })
}

impl Choices {
    fn of_kind(&self, begins: &str) -> Option<&Choice> {
        self.0.iter().find(|choice| choice.kind.starts_with(begins))
    }

    pub(crate) fn offers(&self) -> Vec<String> {
        if self.of_kind(ALLOWS).is_some() {
            return Vec::new();
        }
        let named = self.0.iter().map(|choice| match choice.name.is_empty() {
            true => seen_line(&choice.option_id),
            false => seen_line(&choice.name),
        });
        named.collect()
    }

    pub(crate) fn is_a_yes(&self, decision: &Decision) -> bool {
        match decision {
            Decision::Yes { .. } => true,
            Decision::Picked(at) => {
                let picked = self.0.get(*at);
                picked.is_some_and(|choice| !choice.kind.starts_with(REFUSES))
            }
            Decision::No(_) | Decision::Refused(_) | Decision::Dropped => false,
        }
    }

    pub(crate) fn outcome(&self, decision: &Decision) -> Value {
        let choice = match decision {
            Decision::Yes { .. } => self.of_kind(ALLOWS),
            Decision::No(_) | Decision::Refused(_) => self.of_kind(REFUSES),
            Decision::Picked(at) => self.0.get(*at),
            Decision::Dropped => None,
        };
        choice.map_or_else(
            cancelled,
            |choice| json!({ "outcome": { "outcome": "selected", "optionId": choice.option_id } }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YES: Decision = Decision::Yes { for_good: true };

    fn choices(kinds: &[&str]) -> Choices {
        let options = kinds
            .iter()
            .map(|kind| json!({ "optionId": format!("o-{kind}"), "name": kind, "kind": kind }));
        let options: Vec<Value> = options.collect();
        let asked = json!({ "sessionId": "x", "toolCall": {}, "options": options });
        serde_json::from_value::<Asked>(asked).unwrap().choices()
    }

    fn picked(choices: &Choices, decision: &Decision) -> Value {
        choices.outcome(decision)["outcome"]["optionId"].clone()
    }

    #[test]
    fn a_yes_is_for_once_and_a_lasting_yes_is_never_given() {
        let all = choices(&["allow_always", "allow_once", "reject_once"]);
        assert!(all.offers().is_empty(), "the card of Usta is enough");
        assert_eq!(picked(&all, &YES), "o-allow_once");
        assert_eq!(picked(&all, &Decision::No(None)), "o-reject_once");
        assert_eq!(all.outcome(&Decision::Dropped), cancelled());
        let only_for_ever = choices(&["allow_always"]);
        assert_eq!(only_for_ever.outcome(&YES), cancelled());
        assert!(only_for_ever.offers().is_empty());
    }

    #[test]
    fn an_agent_with_offers_of_its_own_has_them_on_the_card() {
        let own = choices(&["", "reject_once", "allow_always"]);
        assert_eq!(own.offers(), ["o-", "reject_once"]);
        assert_eq!(picked(&own, &Decision::Picked(0)), "o-");
        assert!(own.is_a_yes(&Decision::Picked(0)));
        assert!(!own.is_a_yes(&Decision::Picked(1)) && !own.is_a_yes(&Decision::Picked(7)));
    }
}
