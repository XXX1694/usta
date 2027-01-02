use std::collections::HashSet;

use ade_core::{SessionId, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, SharedString, TestSupportExt, Window, div,
};

use super::Entry;
use super::awake::stays_awake;
use super::away::Away;
use super::capsule::Head;
use super::entrance::{Pace, Steps};
use super::fold::{Fold, Unfolded};
use super::held::Held;
use super::keys::{Keys, Spot};
use super::lanes::{Lane, Lay};
use super::leaf::Columns;
use super::line::{on_a_sheet, part_frame, with_room};
use super::night;
use super::queue;
use super::rows::Rows;
use super::sections::{Item, Place};
use super::sheeted::{Sheeted, beneath, inked_by_row, left_empty, under_what_shrinks, whole};
use super::shown::{Hand, Shown};
use super::turn::coming;
use super::wants::asked_in_words;
use crate::cockpit::{Cockpit, HomeKey};
use crate::motion::{Reveal, now};
use crate::names::Script;
use crate::sidebar::{Block, Growth, Placed as _, Rooms, Stay};
use crate::tokens::{Type, face, home, island, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

pub(super) struct Flow<'a> {
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) held: &'a Entity<Held>,
    pub(super) keys: &'a Keys,
    pub(super) band: Columns,
    pub(super) away: &'a Away,
    pub(super) rows: &'a Entity<Rows>,
    pub(super) night_is_told: bool,
    pub(super) steps: Steps,
    pub(super) lay: Lay,
}

pub(super) fn rooms(id: &'static str, window: &mut Window, cx: &mut App) -> Entity<Rooms<Item>> {
    window.use_keyed_state(id, cx, |_, _| Rooms::default())
}

#[derive(Default)]
pub(super) struct Laid {
    pub(super) needs: Vec<AnyElement>,
    pub(super) working: Vec<AnyElement>,
    pub(super) ready: Vec<AnyElement>,
}

impl Laid {
    fn of(&mut self, lane: Lane) -> &mut Vec<AnyElement> {
        match lane {
            Lane::Needs => &mut self.needs,
            Lane::Working => &mut self.working,
            Lane::Ready => &mut self.ready,
        }
    }

    pub(super) fn whole(self) -> Vec<AnyElement> {
        let all = [self.needs, self.working, self.ready];
        all.into_iter().flatten().collect()
    }
}

impl Flow<'_> {
    pub(super) fn drawn(&self, item: &Item, window: &mut Window, cx: &mut App) -> AnyElement {
        let (cockpit, keys) = (self.cockpit, self.keys);
        let line = match item {
            Item::Waiting(waiting) => waiting.drawn(cockpit, self.held, keys, window, cx),
            Item::Row(entry, name) => return self.row(entry, name, window, cx),
            Item::Heading(key, count) => {
                let room = self.lay.width(item.lane()) - home::BESIDE_A_CAPSULE.px();
                let words = Script::words(face::NOTE.px()).tabular();
                let title = words.reaches(key.title(), window, cx);
                let fits = |span: &str| title + words.reaches(span, window, cx) <= room;
                let aside = self.away.beside_the_title(cockpit, &fits, cx);
                let aside = aside.filter(|_| *key == HomeKey::Away && !self.night_is_told);
                let is_kept = *key == HomeKey::Working && cockpit.read(cx).is_at_a_host();
                let lid = cockpit.read(cx).state().queue().rules().lid;
                let head = Head {
                    hint: is_kept.then(|| stays_awake(lid)),
                    ..Head::of(*key, *count, cx)
                };
                head.drawn(aside, cx)
            }
            Item::More(key, rest) => self.more(*key, *rest, item, window, cx),
            Item::Space(_) => div().into_any_element(),
            Item::Queue(head) => head.drawn(cockpit, cx),
            Item::QueueTop(top) => {
                let top = top.drawn(cockpit, cx);
                on_a_sheet(item.joint(), top, cx).into_any_element()
            }
            Item::Task(line) => line.drawn(cockpit, keys, window, cx),
            Item::Routines => {
                let head = Head::named(Fold::Routines.name(), say::queue::on_a_schedule());
                head.drawn(None::<Div>, cx)
            }
            Item::Routine(line) => line.drawn(cockpit, keys, window, cx),
            Item::Over(over, _) => over.drawn(cockpit, keys, window, cx),
            Item::Collision(piece) => piece.drawn(cockpit, keys, window, cx),
            Item::Unsaved(unsaved) => unsaved.drawn(cockpit, keys, window, cx),
            Item::Nowhere(line) => line.drawn(cockpit, keys, window, cx),
            Item::AddTask(joint) => queue::add_task(cockpit, *joint, keys, window, cx),
            Item::NightTop(top) => {
                let top = top.drawn(cockpit, self.away, self.band, window, cx);
                on_a_sheet(item.joint(), top, cx).into_any_element()
            }
            Item::Rung(rung) => rung.drawn(cockpit, keys, window, cx),
        };
        with_room(item.room(), line).into_any_element()
    }

    fn row(&self, entry: &Entry, name: &SharedString, window: &Window, cx: &mut App) -> AnyElement {
        let spot = Spot::Session(entry.session.id);
        let hand = Hand {
            is_here: self.keys.is_here(spot, cx),
            acts: self.keys.acts(spot, window, cx),
        };
        let asks = self.asks(entry, window, cx);
        let place = self.cockpit.read(cx).state().project_of(&entry.session);
        let place = place.map(|place| place.as_ref());
        let shown = Shown::of(entry, (name, place), asks, hand, time::now());
        let row = self.rows.update(cx, |rows, cx| {
            rows.drawn(shown, self.cockpit, self.keys, cx)
        });
        row.into_any_element()
    }

    fn asks(&self, entry: &Entry, window: &Window, cx: &App) -> Option<SharedString> {
        let asks = asked_in_words(entry, self.cockpit.read(cx).state())?;
        let room = self.lay.width(Lane::Needs) - island::PAD * 2.;
        let reach = Script::words(face::META.px()).reaches(&asks, window, cx);
        (reach <= room).then(|| asks.into())
    }

    fn more(
        &self,
        key: Fold,
        rest: Option<usize>,
        item: &Item,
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
            .pl(space::S1)
            .gap(space::S1)
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(told)
            .child(inline_icon(icon).text_color(fill::idle(cx)))
            .test_support()
            .map(|row| self.keys.stop(spot, row, cx));
        let frame = ids::home_more_line(key.name());
        part_frame(
            frame,
            item.joint(),
            item.tall(),
            self.keys,
            spot,
            window,
            cx,
        )
        .child(row)
        .into_any_element()
    }

    fn block(
        &self,
        block: &Block<Item>,
        travelling: &HashSet<Place>,
        pace: &mut Pace,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let lines = block.lines.iter().map(|item| {
            let shown = pace.step(item).shown(self.steps, window, cx);
            let line = match travelling.contains(&item.place()) {
                true => {
                    let under = beneath(&[Sheeted::of(item)], 0., cx);
                    with_room(item.room(), div().relative().children(under)).into_any_element()
                }
                false => self.drawn(item, window, cx),
            };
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

    fn parted(
        &self,
        block: &Block<Item>,
        travelling: &HashSet<Place>,
        pace: &mut Pace,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Part> {
        let (glance, _) = night::under_the_pointer(window, cx);
        let drawn = self.block(block, travelling, pace, window, cx);
        let mut parts: Vec<Part> = Vec::new();
        for (item, line) in block.lines.iter().zip(drawn) {
            let (lane, sheet) = (item.lane(), Sheeted::of(item).under(item, glance));
            match parts.iter_mut().find(|part| part.lane == lane) {
                Some(part) => {
                    part.sheets.push(sheet);
                    part.lines.push(line);
                }
                None => parts.push(Part {
                    lane,
                    sheets: vec![sheet],
                    lines: vec![line],
                }),
            }
        }
        parts
    }

    pub(super) fn rows(
        &self,
        items: Vec<Item>,
        rooms: &Entity<Rooms<Item>>,
        travelling: &HashSet<Place>,
        window: &mut Window,
        cx: &mut App,
    ) -> Laid {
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
        let mut laid = Laid::default();
        for (at, (block, moved)) in blocks.into_iter().enumerate() {
            let (open, since) = match block.stay {
                Stay::Stands => {
                    for part in self.parted(&block, travelling, &mut pace, window, cx) {
                        let Part {
                            lane,
                            sheets,
                            lines,
                        } = part;
                        match block.grows {
                            Some(growth) => {
                                let grown = growing(&sheets, growth, lines, window, cx);
                                laid.of(lane).push(grown);
                            }
                            None => laid.of(lane).extend(lines),
                        }
                    }
                    continue;
                }
                Stay::Comes(since) => (true, since),
                Stay::Leaves(since) | Stay::Moves(since) => (false, since),
            };
            let reveal = |window: &mut Window, cx: &mut App| {
                Reveal::new(&ids::HOME_ROOMS.into(), open, Some(since), window, cx)
            };
            if moved {
                for (lane, sheets) in left_empty(&block) {
                    let natural = whole(&sheets);
                    let body = vec![div().flex_none().h(natural).into_any_element()];
                    let reveal = reveal(window, cx);
                    let under = |_: f32| beneath(&sheets, 0., cx);
                    let clipped = hanging(|body| reveal.clip_over(under, body, natural), body);
                    laid.of(lane).push(clipped);
                }
                continue;
            }
            for mut part in self.parted(&block, travelling, &mut pace, window, cx) {
                let natural = whole(&part.sheets);
                let reveal = reveal(window, cx);
                let uncovered = natural * reveal.opened();
                part.lines = inked_by_row(&mut part.sheets, part.lines, uncovered);
                let under = |words: f32| beneath(&part.sheets, words, cx);
                let clip = |body| reveal.clip_over(under, body, natural);
                let clipped = hanging(clip, part.lines);
                let place = format!("{}-{at}", rooms.entity_id());
                laid.of(part.lane).push(match open {
                    true => clipped,
                    false => gone(place, clipped),
                });
            }
        }
        laid
    }
}

fn gone(place: String, body: AnyElement) -> AnyElement {
    let copy = ElementId::from((ElementId::from(ids::HOME_GONE), place));
    div()
        .id(copy)
        .flex_none()
        .w_full()
        .child(body)
        .into_any_element()
}

struct Part {
    lane: Lane,
    sheets: Vec<Sheeted>,
    lines: Vec<AnyElement>,
}

fn growing(
    sheets: &[Sheeted],
    growth: Growth,
    lines: Vec<AnyElement>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let natural = whole(sheets);
    let room = growth.room(natural, now(cx));
    if room != natural {
        window.request_animation_frame();
    }
    let under = under_what_shrinks(sheets, room, cx);
    let clip = |body: Div| {
        let clip = div().relative().w_full().h(room).overflow_hidden();
        clip.children(under).child(body).into_any_element()
    };
    hanging(clip, lines)
}

pub(super) fn hanging(clip: impl FnOnce(Div) -> AnyElement, rows: Vec<AnyElement>) -> AnyElement {
    let body = v_flex().w_full().children(rows);
    div()
        .flex_none()
        .w_full()
        .child(clip(body))
        .into_any_element()
}
