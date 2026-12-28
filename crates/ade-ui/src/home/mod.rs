mod answering;
mod ask;
mod awake;
mod away;
mod choice;
mod collide;
mod cut;
mod entrance;
mod entry;
mod flow;
mod granting;
mod held;
mod keys;
pub(crate) mod leaf;
mod line;
mod night;
mod nowhere;
mod opening;
mod passing;
mod queue;
mod quiet;
mod row;
mod rows;
mod sections;
mod shown;
mod stand;
#[cfg(test)]
mod tests;
mod turn;
mod unsaved;
mod waiting;
mod wants;
pub(crate) mod welcome;

use ade_core::time;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, Pixels, TestSupportExt, Window, div,
};

use self::ask::Ask;
use self::away::Away;
use self::entrance::{Entrance, Step};
use self::entry::{Entry, entries};
use self::flow::Flow;
use self::keys::{Keys, Spot};
use self::leaf::Columns;
use self::night::Ladder;
use self::quiet::Quiet;
use self::rows::Rows;
use self::sections::Item;
use self::stand::Stand;
use self::turn::coming;
use crate::cockpit::{Cockpit, HomeKey};
use crate::queue::morning::{Night, When};
use crate::tokens::{Type, home as measure, sheet, size, space};
use crate::{first_tasks, ids, motion, page};

pub use crate::tokens::leaf::PAGE;

const PLACE: &str = "home";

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

pub struct Home {
    cockpit: Entity<Cockpit>,
    is_free: bool,
    entrance: Entrance,
}

impl Home {
    pub fn new(cockpit: Entity<Cockpit>) -> Self {
        Self {
            cockpit,
            is_free: false,
            entrance: Entrance::default(),
        }
    }
}

pub(crate) fn placed(home: &Entity<Home>, is_free: bool, cx: &mut App) -> AnyElement {
    home.update(cx, |home, _| home.is_free = is_free);
    home.clone().into_any_element()
}

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_free = self.is_free;
        home(&self.cockpit, is_free, &mut self.entrance, window, cx)
    }
}

fn home(
    cockpit: &Entity<Cockpit>,
    is_free: bool,
    entrance: &mut Entrance,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if cockpit.read(cx).is_reading_the_store() {
        return still_reading(cockpit.read(cx).is_copying_the_store(), cx);
    }
    if cockpit.read(cx).is_arriving() {
        return welcome::welcome(cockpit, window, cx);
    }
    let steps = entrance.steps(cockpit.read(cx).absence(), motion::now(cx));
    let now = time::now();
    let columns = Columns::of(center_width(cockpit, cx), window);
    let leaf = columns.leaf;
    let away = Away::of(cockpit, window, cx);
    let entries = entries(cockpit, &away, cx);
    let in_the_queue = in_the_queue(cockpit.read(cx));
    let is_empty = entries.is_empty()
        && in_the_queue == 0
        && Night::of(cockpit.read(cx).state().queue()).is_none();
    let first = cockpit.read(cx).project_before_any_session().cloned();
    let begins = first.as_ref().filter(|_| is_empty).map(|first| first.id);
    let begins = begins.filter(|id| !quiet::has_a_fault(cockpit.read(cx), *id));
    let quiet = Quiet::of(cockpit, columns, (is_empty, begins), window, cx);
    let stand = Stand::of(&entries, in_the_queue, night(cockpit, &away, cx));
    let stand = stand.begins_in(first.as_deref());
    let ladder = Ladder::of(cockpit, &away, columns, window, cx);
    let waits = |entry: &&Entry| entry.section == HomeKey::NeedsYou;
    let waiting: Vec<Entry> = entries.iter().filter(waits).cloned().collect();
    let rooms = flow::rooms(ids::HOME_ROOMS, window, cx);
    let night_rooms = flow::rooms(ids::HOME_NIGHT_ROOMS, window, cx);
    let grows = match ladder {
        Some(_) => Pixels::ZERO,
        None => opening::grows(leaf),
    };
    let ask = Ask::of(cockpit, &waiting, (grows, &rooms), window, cx);
    let asked = ask.session();
    let is_told = |entry: &Entry| {
        let id = entry.session.id;
        let is_in_the_night = ladder.as_ref().is_some_and(|ladder| ladder.tells_of(id));
        Some(id) == asked || (is_in_the_night && !waits(&entry))
    };
    let others = entries.into_iter().filter(|entry| !is_told(entry));
    let others: Vec<Entry> = others.collect();
    let night_is_told = ladder.is_some();
    let items = sections::items(
        cockpit,
        others,
        (asked.is_some(), &away, night_is_told),
        columns,
        window,
        cx,
    );
    let night = ladder.map(|ladder| ladder.items(window, cx));
    let night = night.unwrap_or_default();
    let order = night.iter().filter_map(Item::spot);
    let order = order.chain(asked.map(Spot::Session));
    let order = order.chain(items.iter().filter_map(Item::spot));
    let order = order.chain(quiet.spots(cx)).collect();
    let keys = Keys::of(order, window, cx);
    let next = ask.held.update(cx, |held, _| held.goes_on_to(asked));
    if let Some((from, to)) = next {
        keys.go_on(Spot::Session(from), Spot::Session(to), cx);
    }
    let steps_back = match night_is_told {
        true => columns.is_low,
        false => asked.is_some(),
    };
    let sentence = opening::headline(&stand, columns, (&ask, steps_back), window, cx);
    let begin = is_empty.then(|| {
        let examples = begins.map(|project| {
            let examples = first_tasks::before_a_session(cockpit, project, cx);
            div()
                .w_full()
                .max_w(sheet::MEASURE)
                .pt(space::S5)
                .child(examples)
        });
        v_flex()
            .pt(space::S5)
            .child(h_flex().child(opening::begin(cockpit, first, cx)))
            .children(examples)
    });
    let questions = ask.drawn(cockpit, &keys, columns.text, window, cx);
    let flow = Flow {
        cockpit,
        held: &ask.held,
        keys: &keys,
        columns,
        away: &away,
        rows: &Rows::kept(window, cx),
        night_is_told,
        steps,
    };
    let night = flow.rows(night, &night_rooms, window, cx);
    let rows = flow.rows(items, &rooms, window, cx);
    flow.forgets_who_left(&rooms, cx);
    let projects = quiet.drawn(cockpit, &keys, now, window, cx);
    let shown = |step: Step, window: &Window, cx: &App| coming(step.shown(steps, window, cx));
    let projects = projects.map(|projects| {
        let place = shown(Step::projects(), window, cx);
        place.pt(measure::OVER_THE_PROJECTS).child(projects)
    });
    let rows = div()
        .w_full()
        .pt(measure::OVER_THE_LINES)
        .children(rows)
        .children(projects);
    let questions = shown(Step::question(night_is_told), window, cx).children(questions);
    let body = leaf
        .column()
        .px(columns.side)
        .child(shown(Step::SENTENCE, window, cx).child(sentence))
        .children(begin)
        .children(night)
        .child(questions)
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
    let view = cockpit.read(cx);
    let night = Night::of_with(view.state().queue(), |task| view.changed_since_night(task))?;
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
