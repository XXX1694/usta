use ade_core::SessionId;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Pixels, Window, div};

use super::Entry;
use super::held::Held;
use super::keys::Keys;
use super::leaf::Columns;
use super::line::{height, session_line};
use super::waiting::Waiting;
use crate::cockpit::{Cockpit, HomeKey};
use crate::ids;
use crate::motion::{Reveal, now};
use crate::sidebar::{Block, Placed, Rooms, Stay};
use crate::tokens::{home, leaf as paper, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    Session(SessionId, HomeKey),
    Air,
}

#[derive(Clone)]
pub(super) enum Item {
    Waiting(Waiting),
    Line(Entry, Pixels),
    Air,
}

impl Item {
    fn entry(&self) -> Option<&Entry> {
        match self {
            Self::Waiting(waiting) => Some(&waiting.entry),
            Self::Line(entry, _) => Some(entry),
            Self::Air => None,
        }
    }

    fn session(&self) -> Option<SessionId> {
        self.entry().map(|entry| entry.session.id)
    }

    fn height(&self) -> Pixels {
        match self {
            Self::Waiting(waiting) => waiting.height(),
            Self::Line(_, height) => *height,
            Self::Air => home::APART,
        }
    }
}

impl Placed for Item {
    type Place = Place;

    fn place(&self) -> Place {
        self.entry().map_or(Place::Air, |entry| {
            Place::Session(entry.session.id, entry.section)
        })
    }

    fn room(&self) -> Pixels {
        self.height()
    }
}

pub(super) struct Flow<'a> {
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) held: &'a Entity<Held>,
    pub(super) keys: &'a Keys,
    pub(super) columns: Columns,
}

impl Flow<'_> {
    fn items(&self, entries: Vec<Entry>, window: &Window, cx: &App) -> Vec<Item> {
        let waits = |entry: &Entry| entry.section == HomeKey::NeedsYou;
        let Columns { leaf, text, .. } = self.columns;
        let (waiting, others): (Vec<_>, Vec<_>) = entries.into_iter().partition(waits);
        let has_both = !waiting.is_empty() && !others.is_empty();
        let waiting = waiting
            .into_iter()
            .map(|entry| Item::Waiting(Waiting::of(entry, self.cockpit, text, window, cx)));
        let lines = others.into_iter().map(|entry| {
            let height = height(&entry, leaf);
            Item::Line(entry, height)
        });
        waiting
            .chain(has_both.then_some(Item::Air))
            .chain(lines)
            .collect()
    }

    fn drawn(&self, item: &Item, window: &mut Window, cx: &mut App) -> AnyElement {
        let (cockpit, keys) = (self.cockpit, self.keys);
        match item {
            Item::Waiting(waiting) => waiting.drawn(cockpit, self.held, keys, window, cx),
            Item::Line(entry, height) => {
                session_line(cockpit, entry, *height, keys, self.columns, cx).into_any_element()
            }
            Item::Air => div()
                .flex_none()
                .w_full()
                .h(item.height())
                .into_any_element(),
        }
    }

    fn block(&self, block: &Block<Item>, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let lines = block.lines.iter();
        lines.map(|item| self.drawn(item, window, cx)).collect()
    }

    pub(super) fn rows(
        &self,
        entries: Vec<Entry>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let items = self.items(entries, window, cx);
        let rooms = window.use_keyed_state(ids::HOME_ROOMS, cx, |_, _| Rooms::<Item>::default());
        let (moves, at) = (!cx.reduce_motion(), now(cx));
        let blocks = rooms.update(cx, |rooms, _| {
            rooms.settle(items, moves, at);
            let blocks = rooms.blocks().into_iter().map(|block| {
                let goes_on = |item: &Item| {
                    let session = item.session();
                    session.is_some() && rooms.stands(|other| other.session() == session)
                };
                let leaves = matches!(block.stay, Stay::Leaves(_) | Stay::Moves(_));
                let moved = leaves && block.lines.iter().any(goes_on);
                (block, moved)
            });
            blocks.collect::<Vec<_>>()
        });
        let mut drawn = Vec::new();
        for (block, moved) in blocks {
            let (open, since) = match block.stay {
                Stay::Stands => {
                    drawn.extend(self.block(&block, window, cx));
                    continue;
                }
                Stay::Comes(since) => (true, since),
                Stay::Leaves(since) | Stay::Moves(since) => (false, since),
            };
            let heights = block.lines.iter().map(Item::height);
            let natural = heights.fold(Pixels::ZERO, |total, height| total + height);
            let reveal = Reveal::new(&ids::HOME_ROOMS.into(), open, Some(since), window, cx);
            let body = match moved {
                true => vec![div().flex_none().h(natural).into_any_element()],
                false => self.block(&block, window, cx),
            };
            drawn.push(hanging(|body| reveal.clip(body, natural), body));
        }
        drawn
    }
}

pub(super) fn hanging(clip: impl FnOnce(Div) -> AnyElement, rows: Vec<AnyElement>) -> AnyElement {
    let lane = home::SIGNS + space::S2;
    let body = v_flex().w_full().pl(lane).pr(paper::REACH).children(rows);
    div()
        .flex_none()
        .ml(-lane)
        .mr(-paper::REACH)
        .child(clip(body))
        .into_any_element()
}
