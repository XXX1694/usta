use ade_core::{SessionId, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, Role, SharedString, TestSupportExt, Window, div,
};

use super::Entry;
use super::awake::stays_awake;
use super::away::Away;
use super::entrance::{Pace, Steps};
use super::held::Held;
use super::keys::{Keys, Spot};
use super::leaf::Columns;
use super::line::line_frame;
use super::queue;
use super::rows::Rows;
use super::sections::{Fold, Item, Unfolded};
use super::shown::{Hand, Shown};
use super::turn::coming;
use crate::cockpit::{Cockpit, HomeKey};
use crate::motion::{Reveal, now};
use crate::sidebar::{Block, Growth, Placed as _, Rooms, Stay};
use crate::tokens::{Type, home, leaf as paper, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

pub(super) struct Flow<'a> {
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) held: &'a Entity<Held>,
    pub(super) keys: &'a Keys,
    pub(super) columns: Columns,
    pub(super) away: &'a Away,
    pub(super) rows: &'a Entity<Rows>,
    pub(super) night_is_told: bool,
    pub(super) steps: Steps,
}

pub(super) fn rooms(id: &'static str, window: &mut Window, cx: &mut App) -> Entity<Rooms<Item>> {
    window.use_keyed_state(id, cx, |_, _| Rooms::default())
}

pub(super) fn heading(
    (name, title): (&'static str, &'static str),
    height: Pixels,
    aside: Option<impl IntoElement>,
    hint: Option<&'static str>,
    cx: &App,
) -> AnyElement {
    v_flex()
        .id(ids::home_section(name))
        .role(Role::Heading)
        .aria_label(title)
        .when_some(hint, |heading, hint| {
            let heading = heading.aria_description(hint);
            heading.tooltip(move |window, cx| Tooltip::new(hint).build(window, cx))
        })
        .flex_none()
        .w_full()
        .h(height)
        .justify_end()
        .child(
            h_flex()
                .justify_between()
                .pb(home::UNDER_A_SECTION)
                .border_b_1()
                .border_color(cx.theme().border)
                .type_caption()
                .line_height(size::META_LINE)
                .text_color(cx.theme().muted_foreground)
                .child(title)
                .children(aside.map(|aside| h_flex().h(size::META_LINE).child(aside))),
        )
        .test_support()
        .into_any_element()
}

impl Flow<'_> {
    fn drawn(&self, item: &Item, window: &mut Window, cx: &mut App) -> AnyElement {
        let (cockpit, keys) = (self.cockpit, self.keys);
        match item {
            Item::Waiting(waiting) => waiting.drawn(cockpit, self.held, keys, window, cx),
            Item::Row(entry, name, _) => self.row(entry, name, window, cx),
            Item::Heading(key) => {
                let aside = self.away.beside_the_title(cockpit, cx);
                let aside = aside.filter(|_| *key == HomeKey::Away && !self.night_is_told);
                let is_kept = *key == HomeKey::Working && cockpit.read(cx).is_at_a_host();
                let lid = cockpit.read(cx).state().queue().rules().lid;
                let hint = is_kept.then(|| stays_awake(lid));
                heading((key.name(), key.title()), item.room(), aside, hint, cx)
            }
            Item::More(key, rest) => self.more(*key, (*rest, item.room()), window, cx),
            Item::QueueTop(top) => top.drawn(cockpit, cx),
            Item::Task(line) => line.drawn(cockpit, keys, window, cx),
            Item::Routines => {
                let title = (Fold::Routines.name(), say::queue::on_a_schedule());
                heading(title, item.room(), None::<Div>, None, cx)
            }
            Item::Routine(line) => line.drawn(cockpit, keys, window, cx),
            Item::Over(over, _) => over.drawn(cockpit, keys, window, cx),
            Item::Collision(piece) => piece.drawn(cockpit, keys, window, cx),
            Item::Unsaved(unsaved) => unsaved.drawn(cockpit, keys, window, cx),
            Item::Nowhere(line) => line.drawn(cockpit, keys, window, cx),
            Item::AddTask => queue::add_task(cockpit, keys, window, cx),
            Item::NightTop(top) => top.drawn(cockpit, self.away, self.columns, window, cx),
            Item::Rung(rung) => rung.drawn(cockpit, keys, window, cx),
        }
    }

    fn row(&self, entry: &Entry, name: &SharedString, window: &Window, cx: &mut App) -> AnyElement {
        let spot = Spot::Session(entry.session.id);
        let hand = Hand {
            is_here: self.keys.is_here(spot, cx),
            acts: self.keys.acts(spot, window, cx),
        };
        let shown = Shown::of(entry, name, self.columns, hand, time::now());
        let row = self.rows.update(cx, |rows, cx| {
            rows.drawn(shown, self.cockpit, self.keys, cx)
        });
        row.into_any_element()
    }

    fn more(
        &self,
        key: Fold,
        (rest, height): (Option<usize>, Pixels),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let spot = Spot::More(key);
        let unfolded = Unfolded::kept(window, cx);
        let press = move |_: &mut Window, cx: &mut App| {
            unfolded.update(cx, |unfolded, cx| {
                unfolded.turn(key);
                cx.notify();
            });
        };
        let (told, icon) = match rest {
            Some(rest) => (say::home::more(rest), IconName::ChevronDown),
            None => (say::home::fewer().to_owned(), IconName::ChevronUp),
        };
        let told = SharedString::from(told);
        let row = h_flex().id(ids::home_more(key.name())).size_full();
        let row = self
            .keys
            .walkable(row, spot, told.clone(), press, cx)
            .cursor_pointer()
            .aria_expanded(rest.is_none())
            .pl(home::SIGNS)
            .gap(space::S1)
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(told)
            .child(inline_icon(icon).text_color(fill::idle(cx)))
            .test_support()
            .map(|row| self.keys.stop(spot, row, cx));
        let frame = ids::home_more_line(key.name());
        line_frame(frame, height, self.keys, spot, window, cx)
            .child(row)
            .into_any_element()
    }

    fn block(
        &self,
        block: &Block<Item>,
        pace: &mut Pace,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let lines = block.lines.iter().map(|item| {
            let shown = pace.step(item).shown(self.steps, window, cx);
            let line = self.drawn(item, window, cx);
            match shown < 1.0 {
                true => coming(shown).flex_none().child(line).into_any_element(),
                false => line,
            }
        });
        lines.collect()
    }

    pub(super) fn forgets_who_left(&self, rooms: &Entity<Rooms<Item>>, cx: &mut App) {
        let listed: Vec<SessionId> = rooms.read(cx).held().filter_map(Item::session).collect();
        self.rows.update(cx, |rows, _| rows.leaves_only(&listed));
    }

    pub(super) fn rows(
        &self,
        items: Vec<Item>,
        rooms: &Entity<Rooms<Item>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let (moves, at) = (!cx.reduce_motion(), now(cx));
        let blocks = rooms.update(cx, |rooms, _| {
            rooms.settle(items, moves, at);
            let blocks = rooms.blocks().into_iter().map(|block| {
                let goes_on = |item: &Item| {
                    let session: Option<SessionId> = item.session();
                    session.is_some() && rooms.stands(|other| other.session() == session)
                };
                let leaves = matches!(block.stay, Stay::Leaves(_) | Stay::Moves(_));
                let moved = leaves && block.lines.iter().any(goes_on);
                (block, moved)
            });
            blocks.collect::<Vec<_>>()
        });
        let mut pace = Pace::new(self.night_is_told);
        let mut drawn = Vec::new();
        for (block, moved) in blocks {
            let (open, since) = match block.stay {
                Stay::Stands => {
                    let lines = self.block(&block, &mut pace, window, cx);
                    match block.grows {
                        Some(growth) => drawn.push(growing(&block, growth, lines, window, cx)),
                        None => drawn.extend(lines),
                    }
                    continue;
                }
                Stay::Comes(since) => (true, since),
                Stay::Leaves(since) | Stay::Moves(since) => (false, since),
            };
            let heights = block.lines.iter().map(Item::room);
            let natural = heights.fold(Pixels::ZERO, |total, height| total + height);
            let reveal = Reveal::new(&ids::HOME_ROOMS.into(), open, Some(since), window, cx);
            let body = match moved {
                true => vec![div().flex_none().h(natural).into_any_element()],
                false => self.block(&block, &mut pace, window, cx),
            };
            drawn.push(hanging(|body| reveal.clip(body, natural), body));
        }
        drawn
    }
}

fn growing(
    block: &Block<Item>,
    growth: Growth,
    lines: Vec<AnyElement>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let natural = block.lines.iter().map(Item::room);
    let natural = natural.fold(Pixels::ZERO, |total, height| total + height);
    let room = growth.room(natural, now(cx));
    if room != natural {
        window.request_animation_frame();
    }
    let clip = |body: Div| {
        let clip = div().w_full().h(room).overflow_hidden().child(body);
        clip.into_any_element()
    };
    hanging(clip, lines)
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
