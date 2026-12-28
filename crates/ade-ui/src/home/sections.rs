use ade_core::{ProjectId, QueueTaskId, RoutineId, SessionId};
use gpui_kit::{App, Entity, Pixels, SharedString, Window};

use super::Entry;
use super::away::Away;
use super::collide::{self, Part, Piece};
use super::keys::Spot;
use super::leaf::{Columns, Leaf};
use super::night::{self, Rung};
use super::nowhere::{self, NowhereLine};
use super::queue::{self, Over, QueueLine, QueueTop, RoutineLine};
use super::row::height;
use super::unsaved::Unsaved;
use super::waiting::Waiting;
use crate::cockpit::{Both, Cockpit, HomeKey};
use crate::ids;
use crate::names::{Names, Script};
use crate::sidebar::Placed;
use crate::theme::layout;
use crate::tokens::{face, home, night as tokens_night, size, space};

const TOLD_WHOLE: usize = 2;
const SECTIONS: [HomeKey; 4] = [
    HomeKey::Away,
    HomeKey::Working,
    HomeKey::Review,
    HomeKey::Idle,
];

const QUEUE: &str = "queue";
const NIGHT: &str = "night";
const ROUTINES: &str = "routines";
const COLLISIONS: &str = "collisions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Fold {
    Section(HomeKey),
    Queue,
    Night,
    Routines,
    Collisions,
}

impl Fold {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Section(key) => key.name(),
            Self::Queue => QUEUE,
            Self::Night => NIGHT,
            Self::Routines => ROUTINES,
            Self::Collisions => COLLISIONS,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    Session(SessionId, HomeKey),
    Collision(Both, Part),
    Unsaved,
    Nowhere(ProjectId),
    Heading(HomeKey),
    More(Fold),
    QueueTop,
    Task(QueueTaskId),
    Routines,
    Routine(RoutineId),
    AddTask,
    Over(QueueTaskId, HomeKey),
    NightTop,
    Rung(QueueTaskId),
}

#[derive(Clone)]
pub(super) enum Item {
    Waiting(Waiting),
    Collision(Piece),
    Unsaved(Unsaved),
    Nowhere(NowhereLine),
    Row(Entry, SharedString, Leaf),
    Heading(HomeKey),
    More(Fold, Option<usize>),
    QueueTop(QueueTop),
    Task(QueueLine),
    Routines,
    Routine(RoutineLine),
    AddTask,
    Over(Over, HomeKey),
    NightTop(night::Top),
    Rung(Rung),
}

#[derive(Default)]
pub(super) struct Unfolded(Vec<Fold>);

impl Unfolded {
    pub(super) fn kept(window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(ids::HOME_UNFOLDED, cx, |_, _| Self::default())
    }

    pub(super) fn has(&self, key: Fold) -> bool {
        self.0.contains(&key)
    }

    fn opens(&mut self, keys: impl IntoIterator<Item = Fold>) {
        for key in keys {
            if !self.has(key) {
                self.0.push(key);
            }
        }
    }

    pub(super) fn turn(&mut self, key: Fold) {
        match self.0.iter().position(|known| *known == key) {
            Some(at) => {
                self.0.remove(at);
            }
            None => self.0.push(key),
        }
    }
}

impl Item {
    fn entry(&self) -> Option<&Entry> {
        match self {
            Self::Waiting(waiting) => Some(&waiting.entry),
            Self::Row(entry, ..) => Some(entry),
            Self::Heading(_)
            | Self::Collision(_)
            | Self::Unsaved(_)
            | Self::Nowhere(_)
            | Self::More(..)
            | Self::QueueTop(_)
            | Self::Task(_)
            | Self::Routines
            | Self::Routine(_)
            | Self::AddTask
            | Self::NightTop(_)
            | Self::Rung(_)
            | Self::Over(..) => None,
        }
    }

    pub(super) fn session(&self) -> Option<SessionId> {
        self.entry().map(|entry| entry.session.id)
    }

    fn stands_off(&mut self) {
        match self {
            Self::Unsaved(unsaved) => unsaved.is_under_a_card = true,
            Self::Nowhere(line) => line.is_under_a_card = true,
            _ => {}
        }
    }

    pub(super) fn spot(&self) -> Option<Spot> {
        match self {
            Self::More(key, _) => Some(Spot::More(*key)),
            Self::Collision(piece) => piece.spot(),
            Self::Unsaved(_) => Some(Spot::Unsaved),
            Self::Nowhere(line) => Some(Spot::Nowhere(line.project)),
            Self::Task(line) => Some(Spot::Task(line.id)),
            Self::Routine(line) => Some(Spot::Routine(line.id)),
            Self::AddTask => Some(Spot::AddTask),
            Self::Over(over, _) => Some(Spot::Over(over.id)),
            Self::Rung(rung) => Some(Spot::Over(rung.id)),
            _ => self.session().map(Spot::Session),
        }
    }
}

impl Placed for Item {
    type Place = Place;

    fn place(&self) -> Place {
        match self {
            Self::Waiting(Waiting { entry, .. }) | Self::Row(entry, ..) => {
                Place::Session(entry.session.id, entry.section)
            }
            Self::Collision(piece) => Place::Collision(piece.both(), piece.part()),
            Self::Unsaved(_) => Place::Unsaved,
            Self::Nowhere(line) => Place::Nowhere(line.project),
            Self::Heading(key) => Place::Heading(*key),
            Self::More(key, _) => Place::More(*key),
            Self::QueueTop(_) => Place::QueueTop,
            Self::Task(line) => Place::Task(line.id),
            Self::Routines => Place::Routines,
            Self::Routine(line) => Place::Routine(line.id),
            Self::AddTask => Place::AddTask,
            Self::Over(over, key) => Place::Over(over.id, *key),
            Self::NightTop(_) => Place::NightTop,
            Self::Rung(rung) => Place::Rung(rung.id),
        }
    }

    fn is_another_kind(&self, was: &Self) -> bool {
        let is_whole = |item: &Self| match item {
            Self::Waiting(_) => true,
            Self::Rung(rung) => rung.is_open,
            _ => false,
        };
        is_whole(self) != is_whole(was)
    }

    fn room(&self) -> Pixels {
        match self {
            Self::Waiting(waiting) => waiting.height(),
            Self::Collision(piece) => piece.room(),
            Self::Unsaved(unsaved) => unsaved.room(),
            Self::Nowhere(line) => line.height(),
            Self::Row(_, _, leaf) => height(*leaf),
            Self::Heading(_) | Self::Routines => {
                home::OVER_A_SECTION + size::META_LINE + home::UNDER_A_SECTION + layout::HAIRLINE
            }
            Self::More(Fold::Night, _) => tokens_night::ROW_NARROW.px(),
            Self::More(..) | Self::AddTask => size::ROW_LG.px(),
            Self::QueueTop(top) => top.height(),
            Self::Task(line) => line.height(),
            Self::Routine(line) => line.height(),
            Self::Over(over, _) => over.height(),
            Self::NightTop(_) => night::Top::height(),
            Self::Rung(rung) => rung.height(),
        }
    }
}

fn room_for_a_name(columns: Columns) -> Pixels {
    match columns.leaf {
        Leaf::Annotated => home::NAME.px(),
        Leaf::Plain => {
            let state = size::ICON.px() + space::S2;
            columns.text - space::S4 * 3. - home::PROGRESS - home::AGE - state
        }
    }
}

fn named(
    entries: Vec<Entry>,
    columns: Columns,
    window: &mut Window,
    cx: &mut App,
) -> Vec<(Entry, SharedString)> {
    let names = window.use_keyed_state(ids::HOME_NAMES, cx, |_, _| Names::default());
    let asked = entries.iter().map(|entry| {
        let session = &entry.session;
        (
            session.shown_title().to_owned(),
            session.given_title.is_some(),
        )
    });
    let asked: Vec<(String, bool)> = asked.collect();
    let script = Script::name(face::BODY.px());
    let named = names.update(cx, |names, cx| {
        let width = room_for_a_name(columns);
        names.of(asked, script, width, window, cx).to_vec()
    });
    entries.into_iter().zip(named).collect()
}

fn collisions(
    cockpit: &Entity<Cockpit>,
    columns: Columns,
    unfolded: &Unfolded,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Item> {
    let all = collide::pieces(cockpit, columns, window, cx);
    let rest = all.len().saturating_sub(home::COLLISIONS_AT_ONCE);
    let is_open = unfolded.has(Fold::Collisions);
    let shown = match is_open {
        true => all.len(),
        false => home::COLLISIONS_AT_ONCE,
    };
    let pieces = all.into_iter().take(shown).flatten();
    let more = || Item::More(Fold::Collisions, (!is_open).then_some(rest));
    let more = (rest > 0).then(more);
    pieces.map(Item::Collision).chain(more).collect()
}

pub(super) fn items(
    cockpit: &Entity<Cockpit>,
    entries: Vec<Entry>,
    (has_asked, away, night_is_told): (bool, &Away, bool),
    columns: Columns,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Item> {
    let kept = Unfolded::kept(window, cx);
    if cockpit.update(cx, |cockpit, _| cockpit.takes_the_unfolding()) {
        kept.update(cx, |kept, _| kept.opens([Fold::Queue, Fold::Routines]));
    }
    let unfolded = Unfolded(kept.read(cx).0.clone());
    let mut sections = named(entries, columns, window, cx);
    let mut taken = |key: HomeKey| -> Vec<(Entry, SharedString)> {
        let all = std::mem::take(&mut sections).into_iter();
        let (these, others) = all.partition(|(entry, _)| entry.section == key);
        sections = others;
        these
    };
    let row = |(entry, name)| Item::Row(entry, name, columns.leaf);
    let waiting = taken(HomeKey::NeedsYou);
    let is_told_whole = waiting.len() + usize::from(has_asked) <= TOLD_WHOLE;
    let mut items: Vec<Item> = Vec::new();
    for (entry, name) in waiting {
        items.push(match is_told_whole {
            true => Item::Waiting(Waiting::of(entry, cockpit, columns.text, window, cx)),
            false => row((entry, name)),
        });
    }
    let cards = items.len();
    items.extend(Unsaved::of(cockpit.read(cx)).map(Item::Unsaved));
    items.extend(collisions(cockpit, columns, &unfolded, window, cx));
    items.extend(
        nowhere::lines(cockpit.read(cx))
            .into_iter()
            .map(Item::Nowhere),
    );
    if is_told_whole && cards > 0 {
        items[cards..].iter_mut().take(1).for_each(Item::stands_off);
    }
    for key in SECTIONS {
        let these = taken(key);
        if key == HomeKey::Review {
            let is_open = |fold| unfolded.has(fold);
            items.extend(queue::items(cockpit, columns, is_open, window, cx));
        }
        let over = queue::over(cockpit, away, key, columns.leaf, cx);
        let is_told = night_is_told && key == HomeKey::Away;
        let mut over = over.filter(|_| !is_told).peekable();
        if these.is_empty() && over.peek().is_none() {
            continue;
        }
        let fold = Fold::Section(key);
        let rest = these.len().saturating_sub(home::ROWS_AT_ONCE);
        let is_open = unfolded.has(fold);
        let shown = match is_open {
            true => these.len(),
            false => home::ROWS_AT_ONCE,
        };
        items.push(Item::Heading(key));
        items.extend(over.map(|over| Item::Over(over, key)));
        items.extend(these.into_iter().take(shown).map(row));
        items.extend((rest > 0).then(|| Item::More(fold, (!is_open).then_some(rest))));
    }
    items
}
