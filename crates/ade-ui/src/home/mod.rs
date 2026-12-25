mod answering;
mod ask;
mod away;
mod choice;
mod cut;
mod flow;
mod granting;
mod held;
mod keys;
pub(crate) mod leaf;
mod line;
mod opening;
mod queue;
mod quiet;
mod row;
mod sections;
mod stand;
#[cfg(test)]
mod tests;
mod turn;
mod waiting;
mod wants;
pub(crate) mod welcome;

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentStatus, TaskSession, time};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, FocusHandle, TestSupportExt, Window, div};

use self::ask::Ask;
use self::away::Away;
use self::flow::Flow;
use self::keys::{Keys, Spot};
use self::leaf::Columns;
use self::quiet::Quiet;
use self::sections::Item;
use self::stand::Stand;
use crate::cockpit::{Cockpit, HomeKey};
use crate::queue::morning::{Night, When};
use crate::signal::{self, Line, Sign};
use crate::tokens::{Type, home as measure, size, space};
use crate::{ids, page};

pub use crate::tokens::leaf::PAGE;

const PLACE: &str = "home";

#[derive(Clone)]
struct Entry {
    session: Arc<TaskSession>,
    section: HomeKey,
    line: Rc<Line>,
    has_its_change: bool,
    asked: Option<String>,
    way_to_the_pr: Option<&'static str>,
}

impl Entry {
    fn of(
        session: &Arc<TaskSession>,
        is_alone: bool,
        cockpit: &Cockpit,
        now: DateTime<Utc>,
    ) -> Self {
        let line = signal::of(session, cockpit, now);
        let section = HomeKey::told_by(line.sign, session);
        let has_edited = cockpit.has_edited(session);
        let is_its_own = match has_edited {
            Some(true) => true,
            Some(false) => session.slot.is_some() || (is_alone && section != HomeKey::Idle),
            None => session.slot.is_some() || is_alone,
        };
        let (works, was_begun) = (section == HomeKey::Working, line.sign != Sign::NotStarted);
        Self {
            session: Arc::clone(session),
            section,
            line: Rc::new(line),
            has_its_change: session.diff.files > 0 && was_begun && is_its_own,
            asked: works.then(|| cockpit.last_request(session)).flatten(),
            way_to_the_pr: cockpit.way_to_the_pr(session.id),
        }
    }

    fn can_be_reviewed(&self) -> bool {
        self.line.sign == Sign::Ready && self.has_its_change
    }

    fn waits_for_an_answer(&self) -> bool {
        self.session.agent_status == AgentStatus::NeedsYou && self.session.trouble.is_none()
    }

    fn way(&self) -> &'static str {
        match self.waits_for_an_answer() {
            true => say::home::answer(),
            false => self.way_to_the_pr.unwrap_or(say::home::open()),
        }
    }
}

fn still_reading(is_copying: bool, cx: &App) -> AnyElement {
    let words = div()
        .id(ids::HISTORY_COPIED)
        .type_prose()
        .text_color(cx.theme().muted_foreground)
        .child(say::home::copying())
        .test_support();
    h_flex()
        .size_full()
        .justify_center()
        .pb(size::HEAD)
        .when(is_copying, |page| page.child(words))
        .into_any_element()
}

fn takes_the_keyboard(
    cockpit: &Entity<Cockpit>,
    is_free: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let mut has_just_opened = false;
    window.use_keyed_state(ids::HOME_ROOT, cx, |_, _| has_just_opened = true);
    let root = cockpit.read(cx).page_focus().clone();
    if has_just_opened && is_free {
        let opened = root.clone();
        window.defer(cx, move |window, cx| {
            if !window.has_active_dialog(cx) {
                window.focus(&opened, cx);
            }
        });
    }
    root
}

pub fn home(
    cockpit: &Entity<Cockpit>,
    is_free: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if cockpit.read(cx).is_reading_the_store() {
        return still_reading(cockpit.read(cx).is_copying_the_store(), cx);
    }
    if cockpit.read(cx).is_arriving() {
        return welcome::welcome(cockpit, window, cx);
    }
    let now = time::now();
    let columns = Columns::of(center_width(cockpit, cx));
    let leaf = columns.leaf;
    let away = Away::of(cockpit, window, cx);
    let entries = entries(cockpit, &away, cx);
    let in_the_queue = in_the_queue(cockpit.read(cx));
    let is_empty = entries.is_empty()
        && in_the_queue == 0
        && Night::of(cockpit.read(cx).state().queue()).is_none();
    let quiet = Quiet::of(cockpit, columns, is_empty, window, cx);
    let stand = Stand::of(&entries, in_the_queue, night(cockpit, &away, cx));
    let waits = |entry: &&Entry| entry.section == HomeKey::NeedsYou;
    let waiting: Vec<Entry> = entries.iter().filter(waits).cloned().collect();
    let ask = Ask::of(cockpit, &waiting, opening::grows(leaf), window, cx);
    let asked = ask.session();
    let others = entries.into_iter();
    let others: Vec<Entry> = others
        .filter(|entry| Some(entry.session.id) != asked)
        .collect();
    let items = sections::items(
        cockpit,
        others,
        (asked.is_some(), &away),
        columns,
        window,
        cx,
    );
    let listed = items.iter().filter_map(Item::spot);
    let order = asked.into_iter().map(Spot::Session).chain(listed);
    let order = order.chain(quiet.spots(cx)).collect();
    let keys = Keys::of(order, window, cx);
    let next = ask.held.update(cx, |held, _| held.goes_on_to(asked));
    if let Some((from, to)) = next {
        keys.go_on(Spot::Session(from), Spot::Session(to), cx);
    }
    let sentence = opening::headline(&stand, columns, &ask, window, cx);
    let begin = is_empty.then(|| h_flex().pt(space::S5).child(opening::begin(cockpit, cx)));
    let question = ask.drawn(cockpit, &keys, columns.text, window, cx);
    let flow = Flow {
        cockpit,
        held: &ask.held,
        keys: &keys,
        columns,
        away: &away,
    };
    let rows = flow.rows(items, window, cx);
    let projects = quiet.drawn(cockpit, &keys, now, window, cx);
    let rows = div()
        .w_full()
        .pt(measure::OVER_THE_LINES)
        .children(rows)
        .children(projects.map(|projects| div().pt(measure::OVER_THE_PROJECTS).child(projects)));
    let body = leaf
        .column()
        .px(columns.side)
        .child(sentence)
        .children(begin)
        .children(question)
        .child(rows);
    let (scroll, held, answers) = (keys.scroll(cx), ask.held.clone(), cockpit.clone());
    let root = takes_the_keyboard(cockpit, is_free, window, cx);
    div()
        .size_full()
        .track_focus(&root)
        .on_key_down(move |event, window, cx| {
            if choice::walked((&held, &answers, &keys), event, window, cx) {
                cx.stop_propagation();
            } else {
                keys.walked(event, window, cx);
            }
        })
        .child(page::scrolled(ids::HOME_SCROLL, &scroll, body, cx))
        .into_any_element()
}

fn night(cockpit: &Entity<Cockpit>, away: &Away, cx: &App) -> Option<(Night, When)> {
    let night = Night::of(cockpit.read(cx).state().queue())?;
    Some((night, away.when()))
}

pub(crate) fn in_the_queue(cockpit: &Cockpit) -> usize {
    queue::listed(cockpit).len()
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

fn entries(cockpit: &Entity<Cockpit>, away: &Away, cx: &App) -> Vec<Entry> {
    let (cockpit, now) = (cockpit.read(cx), time::now());
    let shown = cockpit.state().on_home();
    let mut folders: HashMap<&Path, usize> = HashMap::new();
    for session in &shown {
        *folders.entry(&session.project_root).or_default() += 1;
    }
    let is_alone = |session: &TaskSession| folders.get(&*session.project_root) == Some(&1);
    let mut entries: Vec<Entry> = shown
        .iter()
        .filter(|session| !queue::tells_of(session.id, cockpit))
        .map(|session| away.places(Entry::of(session, is_alone(session), cockpit, now)))
        .collect();
    entries.sort_by_key(|entry| {
        let section = HomeKey::ORDER.iter().position(|key| *key == entry.section);
        let is_fine = entry.section == HomeKey::Away && entry.line.sign != Sign::Failed;
        (section, is_fine)
    });
    entries
}
