use std::hash::{DefaultHasher, Hash, Hasher};

use ade_devices::Node;

use crate::aim::{Aim, short};
use crate::scenario::Expect;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Seen {
    pub role: String,
    pub name: String,
    pub value: String,
}

pub(crate) fn seen_in(node: &Node) -> Seen {
    let shown = |text: &str| {
        if node.secret {
            String::new()
        } else {
            short(text)
        }
    };
    Seen {
        role: node.role.clone(),
        name: short(&node.name),
        value: shown(&node.value),
    }
}

pub(crate) fn compare(
    aim: &Aim,
    expect: &Expect,
    node: Option<&Node>,
    page: &Node,
) -> Result<(), String> {
    let disabled = |node: &Node| node.states.iter().any(|state| state == "disabled");
    let there = || node.ok_or_else(|| aim.missed(page));
    let says = |what: &str, wanted: &str, given: &str| {
        if short(wanted) == short(given) {
            return Ok(());
        }
        let given = if given.trim().is_empty() {
            "nothing".to_owned()
        } else {
            format!("\"{}\"", short(given))
        };
        let words = aim.words();
        let wanted = short(wanted);
        Err(format!(
            "the {what} of {words} should be \"{wanted}\" and is {given}"
        ))
    };
    match expect {
        Expect::There => there().map(drop),
        Expect::Gone => match node {
            Some(_) => Err(format!("{} should be gone and is still there", aim.words())),
            None => Ok(()),
        },
        Expect::Enabled if disabled(there()?) => {
            Err(format!("{} should be enabled and is disabled", aim.words()))
        }
        Expect::Disabled if !disabled(there()?) => {
            Err(format!("{} should be disabled and is enabled", aim.words()))
        }
        Expect::Enabled | Expect::Disabled => Ok(()),
        Expect::Text(wanted) => says("text", wanted, &there()?.name),
        Expect::Value(wanted) => says("value", wanted, &there()?.value),
    }
}

pub(crate) fn fingerprint(page: &Node) -> u64 {
    fn add(node: &Node, hasher: &mut DefaultHasher) {
        node.role.hash(hasher);
        node.name.hash(hasher);
        node.value.hash(hasher);
        node.states.hash(hasher);
        if let Some(bounds) = node.bounds {
            (bounds.x, bounds.y, bounds.width, bounds.height).hash(hasher);
        }
        node.children.len().hash(hasher);
        for child in &node.children {
            add(child, hasher);
        }
    }
    let mut hasher = DefaultHasher::new();
    add(page, &mut hasher);
    hasher.finish()
}
