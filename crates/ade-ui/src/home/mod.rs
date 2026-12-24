mod ask;
mod choice;
mod flow;
mod fold;
mod held;
mod keys;
pub(crate) mod leaf;
mod line;
mod look;
mod opening;
mod quiet;
mod rows;
#[cfg(test)]
mod tests;
mod turn;
mod wants;
pub(crate) mod welcome;

use std::sync::Arc;

use ade_core::{AgentStatus, TaskSession, time};
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Window, div};

use self::ask::Ask;
use self::flow::Flow;
use self::keys::{Keys, Spot};
use self::leaf::Leaf;
use self::look::Look;
use self::quiet::Quiet;
use crate::cockpit::{Cockpit, HomeKey, home_sections};
use crate::tokens::{home as measure, leaf as paper, space};
use crate::{ids, page};

pub use crate::tokens::leaf::PAGE;

const PLACE: &str = "home";

#[derive(Clone)]
struct Entry {
    session: Arc<TaskSession>,
    section: HomeKey,
}

impl Entry {
    fn waits_for_an_answer(&self) -> bool {
        self.session.agent_status == AgentStatus::NeedsYou && self.session.trouble.is_none()
    }
}

pub fn home(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    if cockpit.read(cx).is_reading_the_store() {
        return div().into_any_element();
    }
    if cockpit.read(cx).is_arriving() {
        return welcome::welcome(cockpit, window, cx);
    }
    let now = time::now();
    let look = Look::current(cx);
    let leaf = Leaf::of(center_width(cockpit, cx));
    let entries = entries(cockpit, cx);
    let is_empty = entries.is_empty();
    let quiet = Quiet::of(cockpit, is_empty, window, cx);
    let (asks, entries) = asked_first(cockpit, entries, look, window, cx);
    let asked = asks.as_ref().and_then(Ask::session);
    let listed = entries.iter().map(|entry| entry.session.id);
    let order = asked.into_iter().chain(listed).map(Spot::Session);
    let order = order.chain(quiet.spots(cx)).collect();
    let keys = Keys::of(order, window, cx);
    let sentence = opening::headline(cockpit, leaf, window, cx);
    let begin = is_empty.then(|| h_flex().pt(space::S5).child(opening::begin(cockpit, cx)));
    let question = asks.and_then(|asks| asks.drawn(cockpit, &keys, window, cx));
    let flow = Flow {
        cockpit,
        keys: &keys,
        look,
        leaf,
        now,
    };
    let rows = flow.rows(entries, window, cx);
    let projects = quiet.drawn(cockpit, &keys, now, window, cx);
    let above = match look {
        Look::Calm => paper::SECTION,
        Look::Question | Look::Lines => measure::OVER_THE_LINES,
    };
    let body = match look {
        Look::Calm => leaf
            .column()
            .child(leaf.row(None, div().w_full().child(sentence).children(begin)))
            .children(rows)
            .children(projects.map(|rows| leaf.row(None, div().pt(above).child(rows)))),
        Look::Question | Look::Lines => leaf
            .column()
            .child(sentence)
            .children(begin)
            .children(question)
            .child(div().w_full().pt(above).children(rows).children(projects)),
    };
    let scroll = keys.scroll(cx);
    div()
        .size_full()
        .on_key_down(move |event, window, cx| keys.walked(event, window, cx))
        .child(page::scrolled(ids::HOME_SCROLL, &scroll, body, cx))
        .into_any_element()
}

fn asked_first(
    cockpit: &Entity<Cockpit>,
    entries: Vec<Entry>,
    look: Look,
    window: &mut Window,
    cx: &mut App,
) -> (Option<Ask>, Vec<Entry>) {
    if look != Look::Question {
        return (None, entries);
    }
    let waits = |entry: &&Entry| entry.section == HomeKey::NeedsYou;
    let waiting: Vec<Entry> = entries.iter().filter(waits).cloned().collect();
    let asks = Ask::of(cockpit, &waiting, window, cx);
    let shown = asks.session();
    let others = entries
        .into_iter()
        .filter(|entry| Some(entry.session.id) != shown);
    (Some(asks), others.collect())
}

pub(crate) fn center_width(cockpit: &Entity<Cockpit>, cx: &App) -> gpui_kit::Pixels {
    let view = cockpit.read(cx);
    let widths = view.fit_widths();
    if view.sidebar_shown() {
        widths.window - widths.sidebar
    } else {
        widths.window
    }
}

fn entries(cockpit: &Entity<Cockpit>, cx: &App) -> Vec<Entry> {
    let sections = home_sections(cockpit.read(cx).state(), false).into_iter();
    let entries = sections.flat_map(|section| {
        let sessions = section.sessions.into_iter();
        sessions.map(move |session| Entry {
            session: session.clone(),
            section: section.key,
        })
    });
    entries.collect()
}
