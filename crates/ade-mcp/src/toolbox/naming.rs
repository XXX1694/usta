use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use ade_bridge::Asked;
use ade_core::deeds::{self, Named};
use ade_devices::Node;
use serde_json::Value;

use super::bench::Bench;
use super::handle::word;
use super::listed::Listed;
use super::machine::WEB;
use super::screen::{Focus, Screen};
use super::words::{self, Field};
use crate::catalog;

const APPLICATION: &str = "application";
const PAGE: &str = "the web page";
const TAP: &str = "Tap ";
const KEPT: usize = 64;

#[derive(Default)]
pub(crate) struct Calls {
    told: Mutex<VecDeque<(String, Option<Named>)>>,
}

impl Calls {
    fn told(&self) -> MutexGuard<'_, VecDeque<(String, Option<Named>)>> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn keep(&self, id: &str, named: Option<Named>) {
        let mut told = self.told();
        if told.len() == KEPT {
            told.pop_front();
        }
        told.push_back((id.to_owned(), named));
    }

    fn of(&self, id: &str) -> Option<Option<Named>> {
        let told = self.told();
        let known = told.iter().rev().find(|(call, _)| call == id);
        known.map(|(_, named)| named.clone())
    }
}

pub(super) fn begins(bench: &Bench, asked: &Asked) {
    if let Some(id) = asked.tool_use.as_deref() {
        bench.calls.keep(id, named(bench, asked));
    }
}

pub(super) fn told(bench: &Bench, asked: &Asked) -> Option<Named> {
    let kept = asked.tool_use.as_deref().and_then(|id| bench.calls.of(id));
    kept.unwrap_or_else(|| named(bench, asked))
}

#[derive(Default)]
pub(crate) struct Names {
    known: Mutex<HashMap<String, String>>,
}

impl Names {
    fn known(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn learn(&self, listed: &[Listed]) {
        let phones = listed.iter().filter(|listed| listed.id != WEB);
        let mut known = self.known();
        for listed in phones.filter(|listed| listed.ready) {
            let name = deeds::spoken_device(&listed.name);
            known.insert(listed.id.clone(), name);
        }
    }

    pub(super) fn of(&self, id: &str) -> Option<String> {
        self.known().get(id).cloned()
    }
}

impl Screen {
    pub(crate) fn name(&self) -> String {
        let given = self.given_name().map(str::to_owned);
        given.unwrap_or_else(|| match self.platform {
            WEB => PAGE.to_owned(),
            _ => deeds::device(&self.id),
        })
    }

    pub(super) fn app(&self) -> Option<String> {
        let shown = self.tree().and_then(|tree| application(&tree));
        shown.or_else(|| self.opened())
    }
}

fn application(tree: &Node) -> Option<String> {
    let is_named = tree.role == APPLICATION && !tree.name.trim().is_empty();
    if is_named {
        return Some(tree.name.trim().to_owned());
    }
    tree.children.iter().find_map(|child| {
        (child.role == APPLICATION && !child.name.trim().is_empty())
            .then(|| child.name.trim().to_owned())
    })
}

pub(super) fn element(node: Option<&Node>) -> Option<String> {
    let said = words::tap(node);
    said.strip_prefix(TAP).map(str::to_owned)
}

fn field(screen: &Screen, arguments: &Value) -> Option<String> {
    let into = word(arguments, "ref");
    let on = into.map_or_else(|| screen.focus(), |into| Focus::On(into.to_owned()));
    let node = screen.field(&on)?;
    let is_a_name = !node.name.trim().is_empty() && node.name != node.value;
    let is_sure = words::field(Some(&node), false) != Field::Unknown;
    (is_a_name && is_sure).then(|| format!("into {}", words::short("", &node.name)))
}

fn named(bench: &Bench, asked: &Asked) -> Option<Named> {
    let (tool, arguments) = (asked.tool.as_str(), &asked.arguments);
    if tool == catalog::DEVICE_START {
        return bench.names.of(word(arguments, "device")?).map(Named::from);
    }
    let (screen, is_one_of_many) = {
        let work = bench.work();
        let screen = work.chosen(word(arguments, "device")).ok()?.clone();
        (screen, work.screens.len() > 1)
    };
    let (what, joint) = match tool {
        catalog::DEVICE_STOP => return Some(screen.name().into()),
        catalog::GET_TREE => ("the screen".to_owned(), "of"),
        catalog::WEB_CONSOLE => ("the console".to_owned(), "of"),
        catalog::DEVICE_SCREENSHOT => ("a screenshot".to_owned(), "of"),
        catalog::DEVICE_STEPS => (screen.app().unwrap_or_else(|| "the app".to_owned()), "on"),
        catalog::DEVICE_TAP => {
            let node = word(arguments, "ref").and_then(|on| screen.element(on));
            let named = element(node.as_ref());
            (named.unwrap_or_else(|| "the screen".to_owned()), "on")
        }
        catalog::DEVICE_TYPE => {
            let into = field(&screen, arguments);
            (into.unwrap_or_else(|| "text".to_owned()), "on")
        }
        catalog::OPEN_APP | catalog::DEVICE_KEY | catalog::DEVICE_SWIPE => {
            let tool = format!("{}: {tool}", catalog::SERVER);
            (deeds::named(&tool, arguments)?, "on")
        }
        _ => return None,
    };
    let what = Named::from(screen.covered(what));
    Some(match is_one_of_many {
        true => what.on(joint, screen.name()),
        false => what,
    })
}
