use ade_core::SessionId;
use chrono::{DateTime, Utc};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, TestSupportExt, Window, div};

use super::Entry;
use super::keys::Keys;
use super::leaf::{Leaf, heading};
use super::line::session_line;
use super::look::Look;
use super::rows::session_row;
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::ids;
use crate::motion::{Reveal, now};
use crate::sidebar::{Block, Placed, Rooms, Stay};
use crate::theme::layout;
use crate::tokens::{home, leaf as paper, size, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    Section(HomeKey),
    Session(SessionId, HomeKey),
}

#[derive(Clone)]
pub(super) enum Item {
    Section(HomeKey),
    Session(Entry, Option<&'static str>),
}

impl Item {
    fn session(&self) -> Option<SessionId> {
        match self {
            Self::Section(_) => None,
            Self::Session(entry, _) => Some(entry.session.id),
        }
    }
}

impl Placed for Item {
    type Place = Place;

    fn place(&self) -> Place {
        match self {
            Self::Section(key) => Place::Section(*key),
            Self::Session(entry, _) => Place::Session(entry.session.id, entry.section),
        }
    }
}

pub(super) struct Flow<'a> {
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) keys: &'a Keys,
    pub(super) look: Look,
    pub(super) leaf: Leaf,
    pub(super) now: DateTime<Utc>,
}

fn items(entries: Vec<Entry>, look: Look) -> Vec<Item> {
    if look != Look::Calm {
        let lines = entries.into_iter().map(|entry| Item::Session(entry, None));
        return lines.collect();
    }
    let mut items = Vec::new();
    let mut last = None;
    for entry in entries {
        let key = entry.section;
        let opens = last.replace(key) != Some(key);
        if opens {
            items.push(Item::Section(key));
        }
        items.push(Item::Session(entry, opens.then(|| key.title())));
    }
    items
}

impl Flow<'_> {
    fn height(&self, item: &Item) -> Pixels {
        match item {
            Item::Section(_) if self.leaf.annotated() => paper::SECTION,
            Item::Section(_) => paper::SECTION + size::HEADLINE,
            Item::Session(..) if self.look == Look::Calm => paper::HEIGHT + layout::HAIRLINE,
            Item::Session(..) => size::ROW_LG,
        }
    }

    fn drawn(&self, item: &Item, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self {
            cockpit,
            keys,
            look,
            leaf,
            now,
        } = self;
        match item {
            Item::Section(key) => div()
                .id(ids::home_section(*key))
                .w_full()
                .flex_none()
                .pt(paper::SECTION)
                .when(!leaf.annotated(), |section| {
                    section.child(heading(key.title(), fill::soft(cx)))
                })
                .test_support()
                .into_any_element(),
            Item::Session(entry, title) if *look == Look::Calm => {
                session_row(cockpit, (entry, *title), keys, *leaf, *now, window, cx)
                    .into_any_element()
            }
            Item::Session(entry, _) => session_line(cockpit, entry, keys, cx).into_any_element(),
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
        let rooms = window.use_keyed_state(ids::HOME_ROOMS, cx, |_, _| Rooms::<Item>::default());
        let (moves, at) = (!cx.reduce_motion(), now(cx));
        let blocks = rooms.update(cx, |rooms, _| {
            rooms.settle(items(entries, self.look), moves, at);
            let blocks = rooms.blocks().into_iter().map(|block| {
                let goes_on = |item: &Item| {
                    let session = item.session();
                    session.is_some() && rooms.stands(|other| other.session() == session)
                };
                let leaves = matches!(block.stay, Stay::Leaves(_));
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
                Stay::Leaves(since) => (false, since),
            };
            window.request_animation_frame();
            let heights = block.lines.iter().map(|item| self.height(item));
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

pub(super) fn hanging(
    clip: impl FnOnce(gpui_kit::Div) -> AnyElement,
    rows: Vec<AnyElement>,
) -> AnyElement {
    let lane = home::SIGNS + space::S2;
    let body = v_flex().w_full().pl(lane).pr(paper::REACH).children(rows);
    div()
        .flex_none()
        .ml(-lane)
        .mr(-paper::REACH)
        .child(clip(body))
        .into_any_element()
}
