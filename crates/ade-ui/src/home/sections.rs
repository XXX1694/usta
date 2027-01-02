use ade_core::{ProjectId, QueueTaskId, RoutineId, SessionId};
use gpui_kit::{App, Entity, Pixels, SharedString, Window};

use super::Entry;
use super::away::Away;
use super::collide::{self, Part, Piece};
use super::keys::Spot;
use super::lanes::{Lane, Lay};
use super::leaf::Columns;
use super::night::{self, Rung};
use super::nowhere::{self, NowhereLine};
use super::queue::{self, Over, QueueLine, QueueTop, RoutineLine};
use super::row::island_high;
use super::unsaved::Unsaved;
use super::waiting::Waiting;
use crate::cockpit::{Both, Cockpit, HomeKey};
use crate::ids;
use crate::names::{Names, Script};
use crate::sidebar::Placed;
use crate::surface::Joint;
use crate::tokens::{face, home, island, night as tokens_night, size};

const TOLD_WHOLE: usize = 2;
const SECTIONS: [HomeKey; 4] = [
    HomeKey::Working,
    HomeKey::Review,
    HomeKey::Away,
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
    Session(SessionId),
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
    Row(Entry, SharedString),
    Heading(HomeKey, usize),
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
            Self::Heading(..)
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

    pub(super) fn lane(&self) -> Lane {
        match self {
            Self::Waiting(_) | Self::Collision(_) | Self::Unsaved(_) | Self::Nowhere(_) => {
                Lane::Needs
            }
            Self::More(Fold::Collisions, _) => Lane::Needs,
            Self::Row(entry, ..) if entry.fell_meanwhile() => Lane::Needs,
            Self::Row(entry, ..) => Lane::of(entry.section),
            Self::Heading(key, _) | Self::Over(_, key) => Lane::of(*key),
            Self::More(Fold::Section(key), _) => Lane::of(*key),
            Self::More(..)
            | Self::QueueTop(_)
            | Self::Task(_)
            | Self::Routines
            | Self::Routine(_)
            | Self::AddTask
            | Self::NightTop(_)
            | Self::Rung(_) => Lane::Ready,
        }
    }

    pub(super) fn tells_the_absence(&self) -> bool {
        match self {
            Self::Row(entry, ..) => entry.section == HomeKey::Away && !entry.fell_meanwhile(),
            Self::Heading(key, _) | Self::Over(_, key) => *key == HomeKey::Away,
            Self::More(Fold::Section(key), _) => *key == HomeKey::Away,
            _ => false,
        }
    }

    pub(super) fn joint(&self) -> Joint {
        match self {
            Self::Collision(piece) => piece.joint(),
            Self::NightTop(_) | Self::QueueTop(_) => Joint::Top,
            Self::Rung(rung) => rung.joint,
            Self::Routine(line) => line.joint,
            Self::Task(_) | Self::More(Fold::Queue, _) => Joint::Middle,
            Self::AddTask | Self::More(Fold::Night | Fold::Routines, _) => Joint::Bottom,
            _ => Joint::Alone,
        }
    }

    pub(super) fn tall(&self) -> Pixels {
        match self {
            Self::Waiting(waiting) => waiting.height(),
            Self::Collision(piece) => piece.room(),
            Self::Unsaved(unsaved) => unsaved.room(),
            Self::Nowhere(line) => line.height(),
            Self::Row(..) => island_high(),
            Self::Heading(key, _) => match Lane::of(*key).key() == *key {
                true => home::CAPSULE.px(),
                false => home::OVER_A_CAPSULE + home::CAPSULE.px(),
            },
            Self::Routines => home::OVER_A_CAPSULE + home::CAPSULE.px(),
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
                Place::Session(entry.session.id)
            }
            Self::Collision(piece) => Place::Collision(piece.both(), piece.part()),
            Self::Unsaved(_) => Place::Unsaved,
            Self::Nowhere(line) => Place::Nowhere(line.project),
            Self::Heading(key, _) => Place::Heading(*key),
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
        let tall = self.tall().round();
        match self.joint().ends() {
            true => tall + island::GAP,
            false => tall,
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
        names.of(asked, script, columns.text, window, cx).to_vec()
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
    (has_asked, away, night_is_told, heads): (bool, &Away, bool, bool),
    lay: &Lay,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Item> {
    let kept = Unfolded::kept(window, cx);
    if cockpit.update(cx, |cockpit, _| cockpit.takes_the_unfolding()) {
        kept.update(cx, |kept, _| kept.opens([Fold::Queue, Fold::Routines]));
    }
    let unfolded = Unfolded(kept.read(cx).0.clone());
    let needs = lay.columns(Lane::Needs, window);
    let ready = lay.columns(Lane::Ready, window);
    let mut sections = named(entries, lay.narrowest(window), window, cx);
    let mut taken = |key: HomeKey| -> Vec<(Entry, SharedString)> {
        let all = std::mem::take(&mut sections).into_iter();
        let (these, others) = all.partition(|(entry, _)| entry.section == key);
        sections = others;
        these
    };
    let row = |(entry, name)| Item::Row(entry, name);
    let waiting = taken(HomeKey::NeedsYou);
    let is_told_whole = waiting.len() + usize::from(has_asked) <= TOLD_WHOLE;
    let mut items: Vec<Item> = Vec::new();
    for (entry, name) in waiting {
        items.push(match is_told_whole {
            true => Item::Waiting(Waiting::of(entry, cockpit, needs.text, window, cx)),
            false => row((entry, name)),
        });
    }
    let (fell, mut meanwhile): (Vec<_>, Vec<_>) = taken(HomeKey::Away)
        .into_iter()
        .partition(|(entry, _)| entry.fell_meanwhile());
    let has_fallen = !fell.is_empty();
    items.extend(fell.into_iter().map(row));
    items.extend(Unsaved::of(cockpit.read(cx)).map(Item::Unsaved));
    items.extend(collisions(cockpit, needs, &unfolded, window, cx));
    items.extend(
        nowhere::lines(cockpit.read(cx), needs.text, window, cx)
            .into_iter()
            .map(Item::Nowhere),
    );
    for key in SECTIONS {
        let these = match key {
            HomeKey::Away => std::mem::take(&mut meanwhile),
            _ => taken(key),
        };
        let over = queue::over(cockpit, away, key, cx);
        let is_told = night_is_told && key == HomeKey::Away;
        let mut over = over.filter(|_| !is_told).peekable();
        let heads_a_lane = heads && Lane::of(key).key() == key;
        let names_the_absence = key == HomeKey::Away && has_fallen && !is_told;
        if !these.is_empty() || over.peek().is_some() || heads_a_lane || names_the_absence {
            let fold = Fold::Section(key);
            let rest = these.len().saturating_sub(home::ROWS_AT_ONCE);
            let is_open = unfolded.has(fold);
            let shown = match is_open {
                true => these.len(),
                false => home::ROWS_AT_ONCE,
            };
            let lane = lay.columns(Lane::of(key), window).text;
            let over = over.map(|over| Item::Over(over.within(lane, window, cx), key));
            let over: Vec<Item> = over.collect();
            items.push(Item::Heading(key, these.len() + over.len()));
            items.extend(over);
            items.extend(these.into_iter().take(shown).map(row));
            items.extend((rest > 0).then(|| Item::More(fold, (!is_open).then_some(rest))));
        }
        if key == HomeKey::Review {
            let is_open = |fold| unfolded.has(fold);
            items.extend(queue::items(cockpit, ready, is_open, window, cx));
        }
    }
    items
}
