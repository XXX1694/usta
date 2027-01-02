mod answering;
mod ask;
mod awake;
mod away;
mod capsule;
mod choice;
mod collide;
pub(crate) mod command;
mod cut;
mod entrance;
mod entry;
mod flow;
mod fold;
mod granting;
mod held;
mod keys;
mod lanes;
pub(crate) mod leaf;
mod led;
mod line;
pub(crate) mod night;
mod nowhere;
mod opening;
mod overview;
mod passing;
mod queue;
mod quiet;
mod row;
mod rows;
mod sections;
mod sheeted;
mod shown;
mod stand;
pub(crate) mod summary;
#[cfg(test)]
mod tests;
mod travel;
mod turn;
mod unsaved;
mod waiting;
pub(crate) mod wants;
pub(crate) mod welcome;

use std::collections::HashSet;

use ade_core::time;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, FocusHandle, Pixels, TestSupportExt, Window, div,
};

use self::ask::Ask;
use self::away::Away;
use self::capsule::Head;
use self::entrance::{Entrance, Step};
use self::entry::{Entry, entries};
use self::flow::Flow;
use self::keys::{Keys, Spot};
use self::lanes::{Lane, Lay, with_the_text};
use self::night::Ladder;
pub(crate) use self::overview::limits_now;
use self::quiet::Quiet;
use self::rows::Rows;
use self::sections::Item;
use self::stand::Stand;
use self::turn::coming;
use crate::cockpit::{Cockpit, HomeKey};
use crate::look::Material;
use crate::queue::morning::{Night, When};
use crate::release::count;
use crate::tips::{self, Tip};
use crate::tokens::{Type, home as measure, island, leaf as paper, sheet, size, space};
use crate::{first_tasks, ids, motion, page, surface, toasts, week};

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

pub(crate) fn overview_fits(cockpit: &Cockpit) -> bool {
    let (room, gap) = room(cockpit);
    Lay::of(room, gap).overview.is_some()
}

pub(crate) fn room(view: &Cockpit) -> (Pixels, Pixels) {
    let (fit, widths) = (view.fit(), view.fit_widths());
    let beside = |is_there: bool, width: Pixels| match is_there {
        true => width,
        false => Pixels::ZERO,
    };
    let panel = beside(fit.panel, widths.panel.min(view.widest_panel()));
    let middle = island::Place::Middle {
        alone_right: !fit.panel,
    };
    let around = island::around(middle, widths.window, false).across();
    let room = widths.window - panel - around;
    (room, island::gap(widths.window))
}

pub(crate) fn lies_on_the_window(cockpit: &Cockpit) -> bool {
    !cockpit.is_reading_the_store() && !cockpit.is_arriving()
}

fn lane(lane: Lane, width: Pixels) -> Div {
    let seen = div()
        .id(ids::home_lane(lane.key().name()))
        .absolute()
        .inset_0();
    v_flex()
        .relative()
        .flex_none()
        .w(width)
        .child(seen.test_support())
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
    let away = Away::of(cockpit, window, cx);
    let entries = entries(cockpit, &away, cx);
    let in_the_queue = in_the_queue(cockpit.read(cx));
    let is_empty = entries.is_empty()
        && in_the_queue == 0
        && Night::of(cockpit.read(cx).state().queue()).is_none();
    let (room, gap) = room(cockpit.read(cx));
    let fits = Lay::of(room, gap);
    let wish = cockpit.read(cx).overview_wish();
    let (lay, called) = match (wish, fits.overview) {
        _ if is_empty => (Lay::alone(room.min(paper::LINE.px()), gap), None),
        (Some(false), Some(_)) => (Lay::lanes_alone(room, gap), None),
        (Some(true), None) => (fits, Some(with_the_text(island::OVERVIEW_LEAST).min(room))),
        _ => (fits, None),
    };
    let band = lay.band(window);
    let first = cockpit.read(cx).project_before_any_session().cloned();
    let begins = first.as_ref().filter(|_| is_empty).map(|first| first.id);
    let begins = begins.filter(|id| !quiet::has_a_fault(cockpit.read(cx), *id));
    let of_the_ready = lay.columns(Lane::Ready, window);
    let quiet = Quiet::of(cockpit, of_the_ready, (is_empty, begins), window, cx);
    let stand = Stand::of(&entries, in_the_queue, night(cockpit, &away, cx));
    let stand = stand.begins_in(first.as_deref());
    let ladder = Ladder::of(cockpit, &away, band, window, cx);
    let waits = |entry: &&Entry| entry.section == HomeKey::NeedsYou;
    let waiting: Vec<Entry> = entries.iter().filter(waits).cloned().collect();
    let rooms = flow::rooms(ids::HOME_ROOMS, window, cx);
    let night_rooms = flow::rooms(ids::HOME_NIGHT_ROOMS, window, cx);
    let away_rooms = flow::rooms(ids::HOME_AWAY_ROOMS, window, cx);
    let ask = Ask::of(cockpit, &waiting, (Pixels::ZERO, &rooms), window, cx);
    let asked = ask.session();
    let aside = lay.overview.or(called).map(|width| {
        let overview = overview::of(cockpit, &entries, window, cx);
        (overview, width)
    });
    let is_told = |entry: &Entry| {
        let id = entry.session.id;
        let is_in_the_night = ladder.as_ref().is_some_and(|ladder| ladder.tells_of(id));
        Some(id) == asked || (is_in_the_night && !waits(&entry))
    };
    let others = entries.into_iter().filter(|entry| !is_told(entry));
    let others: Vec<Entry> = others.collect();
    let night_is_told = ladder.is_some();
    let told = (asked.is_some(), &away, night_is_told, !is_empty);
    let items = sections::items(cockpit, others, told, &lay, window, cx);
    let lifted = |item: &Item| sections::is_lifted(item, &lay);
    let (meanwhile, items): (Vec<Item>, Vec<Item>) = items.into_iter().partition(lifted);
    let night = ladder.map(|ladder| ladder.items(window, cx));
    let night = night.unwrap_or_default();
    let in_its_lane = |item: &Item| item.spot().map(|spot| (spot, item.lane()));
    let order = night.iter().chain(&meanwhile).filter_map(Item::spot);
    let order = order.chain(asked.map(Spot::Session));
    let order = order.map(|spot| (spot, Lane::Needs));
    let order = order.chain(items.iter().filter_map(in_its_lane));
    let of_the_quiet = quiet.spots(cx).into_iter();
    let order = order.chain(of_the_quiet.map(|spot| (spot, Lane::Ready)));
    let keys = Keys::of(order.collect(), window, cx);
    let next = ask.held.update(cx, |held, _| held.goes_on_to(asked));
    if let Some((from, to)) = next {
        keys.go_on(Spot::Session(from), Spot::Session(to), cx);
    }
    let reach = match lay.overview {
        Some(width) => width - measure::OVERVIEW_PAD * 2.,
        None => lay.whole.min(paper::LINE.px()) - island::PAD * 2.,
    };
    let said = (lay.overview.is_some(), reach);
    let sentence = opening::headline(&stand, said, window, cx);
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
    let of_the_needs = lay.columns(Lane::Needs, window).text;
    let questions = ask.drawn(cockpit, &keys, of_the_needs, window, cx);
    let flow = Flow {
        cockpit,
        held: &ask.held,
        keys: &keys,
        band,
        away: &away,
        rows: &Rows::kept(window, cx),
        night_is_told,
        steps,
        lay,
    };
    let empty = HashSet::new();
    let night = flow.rows(night, &night_rooms, &empty, window, cx).whole();
    let meanwhile = flow
        .rows(meanwhile, &away_rooms, &empty, window, cx)
        .whole();
    let travelling = flow.travelling(&items, window, cx);
    let laid = flow.rows(items.clone(), &rooms, &travelling, window, cx);
    let travellers = flow.travellers(&items, &travelling, window, cx);
    flow.forgets_who_left(&rooms, cx);
    let projects = quiet.drawn(cockpit, &keys, now, window, cx);
    let shown = |step: Step, window: &Window, cx: &App| coming(step.shown(steps, window, cx));
    let projects = projects.map(|projects| shown(Step::projects(), window, cx).child(projects));
    let questions = shown(Step::question(night_is_told), window, cx).children(questions);
    let sentence = shown(Step::SENTENCE, window, cx).child(sentence);
    let needs_you = (!is_empty).then(|| {
        let under = stand.lies_under_the_capsule(night_is_told);
        let head = Head::of(HomeKey::NeedsYou, under, cx);
        let head = match under == stand.waiting {
            true => head,
            false => head.uncounted(),
        };
        div().pb(island::GAP).child(head.drawn(None::<Div>, cx))
    });
    let needs = lane(Lane::Needs, lay.width(Lane::Needs))
        .children(needs_you)
        .child(questions)
        .children(laid.needs);
    let working = lane(Lane::Working, lay.width(Lane::Working)).children(laid.working);
    let ready = lane(Lane::Ready, lay.width(Lane::Ready))
        .relative()
        .children(keys.leads_to_the_queue(cx))
        .children(laid.ready)
        .children(projects);
    let lanes = h_flex().relative().w_full().items_start();
    let lanes = match lay.across {
        3 => lanes.gap(lay.gap).child(needs).child(working).child(ready),
        2 => lanes
            .gap(lay.gap)
            .child(needs)
            .child(v_flex().flex_none().child(working).child(ready)),
        _ => lanes.flex_col().child(needs).child(working).child(ready),
    };
    let lanes = lanes.children(travellers);
    let (sentence, aside) = match aside {
        Some((overview, width)) if called.is_none() => {
            let sentence = Some(sentence.into_any_element());
            let overview = overview.drawn(sentence, width, Material::Card, cx);
            (None, Some(overview))
        }
        Some((overview, width)) => {
            let over = overview.drawn(None, width, Material::Overlay, cx);
            let over = div().absolute().top_0().right_0().bottom_0().child(over);
            (Some(sentence), Some(over.into_any_element()))
        }
        None => (Some(sentence), None),
    };
    let top = sentence.map(|sentence| {
        let top = surface::island(Material::Card, cx)
            .id(ids::HOME_TOP)
            .w_full()
            .p(island::PAD)
            .child(sentence)
            .children(begin);
        let top = match is_empty {
            true => top.max_w(paper::LINE).pb(space::S5),
            false => top,
        };
        div().w_full().pb(island::GAP).child(top.test_support())
    });
    let above = night::sheet(night, window, cx).into_iter().chain(meanwhile);
    let body = v_flex()
        .w_full()
        .children(top)
        .children(count::say_it_on_home(window, cx))
        .children(above)
        .child(lanes)
        .children(week::card(cockpit, window, cx));
    let (scroll, held, answers) = (keys.scroll(cx), ask.held.clone(), cockpit.clone());
    let root = takes_the_keyboard(cockpit, is_free, window, cx);
    let goes_on = page::cut_where_it_goes_on(ids::HOME_GOES_ON, &scroll, island::GAP, cx);
    let scrolled = page::scrolled_on_the_window(ids::HOME_SCROLL, &scroll, body, cx).child(goes_on);
    let columns = v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(toasts::at_the_foot_of(
            scrolled,
            called.unwrap_or_default(),
            cx,
        ))
        .child(command::island(cockpit, lay.gap, window, cx))
        .children(tip_line(cockpit, cx));
    let is_called = called.is_some();
    h_flex()
        .relative()
        .size_full()
        .gap(lay.gap)
        .track_focus(&root)
        .on_key_down(move |event, window, cx| {
            if is_called && event.keystroke.key == "escape" {
                answers.update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
                cx.stop_propagation();
            } else if choice::walked((&held, &answers, &keys), event, window, cx) {
                cx.stop_propagation();
            } else {
                keys.walked(event, window, cx);
            }
        })
        .child(columns)
        .children(aside)
        .into_any_element()
}

fn tip_line(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Div> {
    let tip = tips::line(Tip::NextNeedsYou, cockpit, cx)?;
    let sheet = surface::island(Material::Chrome, cx)
        .id(ids::HOME_TIP)
        .max_w(paper::LINE)
        .px(island::PAD)
        .child(tip);
    Some(
        div()
            .flex_none()
            .w_full()
            .pt(island::GAP)
            .child(sheet.test_support()),
    )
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
    cockpit.read(cx).fit_widths().window
}
