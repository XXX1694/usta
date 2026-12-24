use ade_core::Standing;
use ade_draw::Area;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, Hsla, Pixels, Point, SharedString, Window, div, px, rgb,
};

use super::TeamView;
use super::around::Around;
use super::bars::{Bar, Lane};
use super::look::Ruler;
use super::paint::{Mark, bar, sketch};
use super::plan::{Place, Row};
use super::scale::Lanes;
use super::spots::Spot;
use super::words;
use crate::fill;
use crate::tokens::{Type, radius, team};

const HAIR: f32 = 1.0;
const AIR: f32 = 6.0;
const FADES: f32 = 8.0;

struct Strip {
    place: Place,
    is_over: bool,
    lit: f32,
    to_come: Option<Bar>,
    bar: Option<Bar>,
    spot: Option<Spot>,
}

struct Ground {
    strips: Vec<Strip>,
    places: super::wires::Places,
    lanes: Lanes,
    bar: (f32, f32),
    row: f32,
    ticks: Vec<f32>,
    line: Option<f32>,
    share: f32,
    pointer: Point<Pixels>,
    lit: Hsla,
    bright: Hsla,
    red: Hsla,
}

impl Ground {
    fn under_the_pointer(&self, strip: &Strip) -> bool {
        let row = self.places.borrow().get(&strip.place).copied();
        strip.is_over && row.is_some_and(|row| row.contains(&self.pointer))
    }

    fn rows(&self, within: Bounds<Pixels>) -> Vec<(&Strip, Area)> {
        let places = self.places.borrow();
        let rows = self.strips.iter().filter_map(|strip| {
            let row = places.get(&strip.place)?;
            let area = Area::new(
                f32::from(row.left() - within.left()),
                f32::from(row.top() - within.top()),
                f32::from(row.size.width),
                f32::from(row.size.height),
            );
            Some((strip, area))
        });
        rows.collect()
    }

    fn upright(&self, x: f32, wide: f32, ink: Hsla, from: f32, to: f32) -> Mark {
        let area = Area::new(x - wide / 2.0, from, wide, (to - from).max(0.0));
        bar(area, 0.0, ink.opacity(self.share))
    }

    fn line(&self, x: f32, rows: &[(&Strip, Area)], bottom: f32) -> Vec<Mark> {
        let mut from = team::AXIS - AIR;
        let mut marks = Vec::new();
        for (strip, area) in rows {
            let spot = strip.spot.filter(|_| strip.bar.is_some());
            let is_in_the_way = spot.is_some_and(|spot| {
                let starts = spot.icon.min(spot.name).max(self.lanes.left);
                x > starts - AIR && x < spot.name + spot.wide + AIR
            });
            if is_in_the_way {
                marks.push(self.upright(x, HAIR, self.bright, from, area.y));
                from = area.y + area.height;
            }
        }
        marks.push(self.upright(x, HAIR, self.bright, from, bottom));
        marks
    }

    fn marks(&self, within: Bounds<Pixels>) -> Vec<Mark> {
        let rows = self.rows(within);
        let lit = rows.iter().filter_map(|(strip, area)| {
            let share = match self.under_the_pointer(strip) {
                true => 1.0,
                false => strip.lit,
            };
            let ink = self.lit.opacity(share);
            (share > 0.0).then(|| bar(*area, f32::from(radius::MD), ink))
        });
        let mut marks: Vec<Mark> = lit.collect();
        if self.share <= 0.0 {
            return marks;
        }
        let bottom = f32::from(within.size.height);
        let grid = rgb(team::GRID).into();
        let ticks = self.ticks.iter();
        marks.extend(
            ticks.map(|at| self.upright(self.lanes.at(*at), HAIR, grid, team::AXIS, bottom)),
        );
        let (height, radius) = self.bar;
        for (strip, area) in &rows {
            let shown = (area.height / self.row).min(1.0);
            let lane = Lane {
                lanes: self.lanes,
                middle: area.y + self.row.min(area.height) / 2.0,
                height: height * shown,
                radius,
            };
            for bar in strip.to_come.iter().chain(&strip.bar) {
                marks.extend(bar.marks(lane, self.share, self.red));
            }
        }
        if let Some(at) = self.line {
            marks.extend(self.line(self.lanes.at(at) - HAIR / 2.0, &rows, bottom));
        }
        marks
    }
}

fn far_from(line: Option<f32>, at: f32, lanes: Lanes) -> f32 {
    let Some(line) = line else {
        return 1.0;
    };
    let clock = lanes.at(line).min(lanes.right - team::CLOCK_ROOM / 2.0);
    let away = (clock - lanes.at(at)).abs();
    ((away - team::CLOCK_ROOM) / FADES).clamp(0.0, 1.0)
}

fn on_the_axis(x: f32, lanes: Lanes, text: String) -> Div {
    let half = team::CLOCK / 2.0;
    let spare = (lanes.right - x).clamp(0.0, half);
    let left = (x - half).max(lanes.left - AIR);
    let line = h_flex().absolute().top_0().h(px(team::AXIS - AIR));
    let line = match spare < half {
        true => line
            .left(px(lanes.right - team::CLOCK * 2.0))
            .w(px(team::CLOCK * 2.0))
            .justify_end(),
        false if x - half < lanes.left => line.left(px(left.max(lanes.left))),
        false => line.left(px(left)).w(px(team::CLOCK)).justify_center(),
    };
    line.type_note().child(SharedString::from(text))
}

impl TeamView {
    pub(super) fn line_of_now(&self, around: &Around<'_>) -> Option<f32> {
        if around.rewinds.is_some() {
            return around.rewinds;
        }
        let is_open = around.eye.is_a_film() || !around.picture.is_over();
        let to = around.scale.share(around.eye.at);
        is_open.then(|| self.line.towards(to, around.eye.now))
    }

    pub(super) fn axis(&self, around: &Around<'_>, cx: &App) -> Option<AnyElement> {
        let turn = around.turn;
        if turn.share <= 0.0 {
            return None;
        }
        let line = self.line_of_now(around);
        let lanes = around.lanes;
        let has_a_ruler = around.look.ruler() != Ruler::Nothing;
        let all = around.scale.ticks(lanes.wide());
        let ticks = all.into_iter().filter(|_| has_a_ruler);
        let end = line.or(Some(1.0));
        let ticks = ticks.map(|(at, length)| {
            on_the_axis(lanes.at(at), lanes, words::tick(length))
                .text_color(fill::idle(cx))
                .opacity(far_from(end, at, lanes))
        });
        let ticks: Vec<Div> = ticks.collect();
        let clock = end.map(|at| {
            let told = words::span(around.picture.took());
            on_the_axis(lanes.at(at), lanes, told).text_color(cx.theme().foreground)
        });
        Some(
            div()
                .relative()
                .flex_none()
                .w_full()
                .h(px(team::AXIS * turn.share))
                .overflow_hidden()
                .opacity(turn.time)
                .children(ticks)
                .children(clock)
                .into_any_element(),
        )
    }

    pub(super) fn ground(
        &self,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_seen = around.turn.share > 0.0;
        let is_a_film = around.eye.is_a_film();
        let thread = match around.look.wears_its_state() || around.beside.is_some() {
            true => fill::idle(cx),
            false => fill::waiting(cx),
        };
        let strips = around.plan.rows.iter().map(|row| {
            let place = row.place();
            let whole = match row {
                Row::Member { member, .. } => is_seen.then_some(*member),
                _ => None,
            };
            let member = whole.and_then(|whole| around.picture.who(whole.key()));
            Strip {
                place,
                is_over: self.plate.is_over(place),
                lit: match row {
                    Row::Member { member, .. } => self.lit_for(member.key(), around),
                    _ => 0.0,
                },
                to_come: whole
                    .filter(|_| is_a_film)
                    .map(|whole| Bar::to_come(whole, around.scale, around.whole.at)),
                bar: member.map(|it| {
                    let bar = Bar::of(it, around.scale, around.eye.at, thread, cx);
                    match around.look.wears_its_state() && it.standing() == Standing::Failed {
                        true => bar.without_its_last_failure(),
                        false => bar,
                    }
                }),
                spot: match row {
                    Row::Member { member, .. } => around.spots.get(&member.key()).copied(),
                    _ => None,
                },
            }
        });
        let lanes = around.lanes;
        let has_lines = around.look.ruler() == Ruler::Lines;
        let ticks = around.scale.ticks(lanes.wide()).into_iter();
        let ground = Ground {
            strips: strips.collect(),
            places: std::rc::Rc::clone(&self.places),
            lanes,
            bar: around.look.bar(around.plan.row),
            row: around.plan.row,
            ticks: ticks
                .filter(|_| has_lines)
                .map(|(at, _)| at)
                .filter(|at| far_from(Some(1.0), *at, lanes) > 0.0)
                .collect(),
            line: self.line_of_now(around),
            share: around.turn.time,
            pointer: window.mouse_position(),
            lit: fill::hover(cx),
            bright: cx.theme().foreground,
            red: cx.theme().danger,
        };
        sketch(move |within| ground.marks(within))
    }
}
