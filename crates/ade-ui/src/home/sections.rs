use ade_core::SessionId;
use gpui_kit::{App, Entity, Pixels, SharedString, Window};

use super::Entry;
use super::keys::Spot;
use super::leaf::{Columns, Leaf};
use super::row::height;
use super::waiting::Waiting;
use crate::cockpit::{Cockpit, HomeKey};
use crate::ids;
use crate::names::{Names, Script};
use crate::sidebar::Placed;
use crate::theme::layout;
use crate::tokens::{face, home, size, space};

const TOLD_WHOLE: usize = 2;
const SECTIONS: [HomeKey; 4] = [
    HomeKey::Away,
    HomeKey::Working,
    HomeKey::Review,
    HomeKey::Idle,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    Session(SessionId, HomeKey),
    Heading(HomeKey),
    More(HomeKey),
}

#[derive(Clone)]
pub(super) enum Item {
    Waiting(Waiting),
    Row(Entry, SharedString, Leaf),
    Heading(HomeKey),
    More(HomeKey, Option<usize>),
}

#[derive(Default)]
pub(super) struct Unfolded(Vec<HomeKey>);

impl Unfolded {
    pub(super) fn kept(window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(ids::HOME_UNFOLDED, cx, |_, _| Self::default())
    }

    pub(super) fn turn(&mut self, key: HomeKey) {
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
            Self::Heading(_) | Self::More(..) => None,
        }
    }

    pub(super) fn session(&self) -> Option<SessionId> {
        self.entry().map(|entry| entry.session.id)
    }

    pub(super) fn spot(&self) -> Option<Spot> {
        match self {
            Self::More(key, _) => Some(Spot::More(*key)),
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
            Self::Heading(key) => Place::Heading(*key),
            Self::More(key, _) => Place::More(*key),
        }
    }

    fn room(&self) -> Pixels {
        match self {
            Self::Waiting(waiting) => waiting.height(),
            Self::Row(_, _, leaf) => height(*leaf),
            Self::Heading(_) => {
                home::OVER_A_SECTION + size::META_LINE + home::UNDER_A_SECTION + layout::HAIRLINE
            }
            Self::More(..) => size::ROW_LG.px(),
        }
    }
}

fn room_for_a_name(columns: Columns) -> Pixels {
    match columns.leaf {
        Leaf::Annotated => home::NAME.px(),
        Leaf::Plain => columns.text - space::S4 * 3. - home::STEPS - home::LINES - home::AGE,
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

pub(super) fn items(
    cockpit: &Entity<Cockpit>,
    entries: Vec<Entry>,
    has_asked: bool,
    columns: Columns,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Item> {
    let unfolded = Unfolded::kept(window, cx).read(cx).0.clone();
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
    for key in SECTIONS {
        let these = taken(key);
        if these.is_empty() {
            continue;
        }
        let rest = these.len().saturating_sub(home::ROWS_AT_ONCE);
        let is_open = unfolded.contains(&key);
        let shown = match is_open {
            true => these.len(),
            false => home::ROWS_AT_ONCE,
        };
        items.push(Item::Heading(key));
        items.extend(these.into_iter().take(shown).map(row));
        items.extend((rest > 0).then(|| Item::More(key, (!is_open).then_some(rest))));
    }
    items
}
