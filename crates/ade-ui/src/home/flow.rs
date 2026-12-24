use ade_core::SessionId;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Window, div};

use super::Entry;
use super::keys::Keys;
use super::line::session_line;
use crate::cockpit::{Cockpit, HomeKey};
use crate::ids;
use crate::motion::{Reveal, now};
use crate::sidebar::{Block, Placed, Rooms, Stay};
use crate::tokens::{home, leaf as paper, size, space};

impl Placed for Entry {
    type Place = (SessionId, HomeKey);

    fn place(&self) -> Self::Place {
        (self.session.id, self.section)
    }
}

pub(super) struct Flow<'a> {
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) keys: &'a Keys,
}

impl Flow<'_> {
    fn block(&self, block: &Block<Entry>, cx: &App) -> Vec<AnyElement> {
        let lines = block.lines.iter();
        let lines = lines.map(|entry| session_line(self.cockpit, entry, self.keys, cx));
        lines.map(IntoElement::into_any_element).collect()
    }

    pub(super) fn rows(
        &self,
        entries: Vec<Entry>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let rooms = window.use_keyed_state(ids::HOME_ROOMS, cx, |_, _| Rooms::<Entry>::default());
        let (moves, at) = (!cx.reduce_motion(), now(cx));
        let blocks = rooms.update(cx, |rooms, _| {
            rooms.settle(entries, moves, at);
            let blocks = rooms.blocks().into_iter().map(|block| {
                let goes_on = |entry: &Entry| {
                    let id = entry.session.id;
                    rooms.stands(|other| other.session.id == id)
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
                    drawn.extend(self.block(&block, cx));
                    continue;
                }
                Stay::Comes(since) => (true, since),
                Stay::Leaves(since) => (false, since),
            };
            window.request_animation_frame();
            let natural = size::ROW_LG * block.lines.len() as f32;
            let reveal = Reveal::new(&ids::HOME_ROOMS.into(), open, Some(since), window, cx);
            let body = match moved {
                true => vec![div().flex_none().h(natural).into_any_element()],
                false => self.block(&block, cx),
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
