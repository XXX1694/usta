use std::collections::HashMap;

use ade_core::team::{Member, SpanKind};
use ade_core::{EventId, Picture, Standing, WordKind};
use ade_draw::{Area, Point as Spot};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, Pixels, Role as Aria, SharedString, TestSupportExt,
    Window, div, px, relative, rgb,
};

use super::TeamView;
use super::eye::Eye;
use super::paint::{Mark, line, on_the_way, sketch};
use super::scale::Scale;
use super::tree::{doing, in_order, is_tight, title_of, travels};
use super::who::{Cast, mark};
use super::words;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::theme::drawn;
use crate::tokens::{Type, radius, size, space, team};

type Key = Option<EventId>;

const LEAST_BAR: f32 = 3.0;
const TICK: f32 = 5.0;

struct Bar {
    row: usize,
    from: f32,
    to: f32,
    ink: Hsla,
}

struct Reach {
    from: usize,
    to: usize,
    at: f32,
    ink: Hsla,
    share: f32,
    is_a_message: bool,
}

struct Score {
    bars: Vec<Bar>,
    reaches: Vec<Reach>,
    ends: Vec<(usize, f32, Hsla)>,
    ticks: Vec<f32>,
    now: f32,
    row: f32,
    rows: usize,
    grid: Hsla,
    bright: Hsla,
}

fn bar_ink(member: &Member, kind: SpanKind, is_open: bool, cx: &App) -> Hsla {
    match kind {
        SpanKind::Asks => fill::waiting(cx),
        SpanKind::Work if !is_open => rgb(drawn::EDGE).into(),
        SpanKind::Work if member.standing() == Standing::Waits => cx.theme().ring.opacity(0.45),
        SpanKind::Work => cx.theme().ring,
    }
}

impl Score {
    fn of(
        rows: &[(&Member, usize)],
        picture: &Picture,
        eye: &Eye<'_>,
        height: Pixels,
        cx: &App,
    ) -> Self {
        let scale = Scale::of(picture, eye);
        let places: HashMap<Key, usize> = rows
            .iter()
            .enumerate()
            .map(|(at, (member, _))| (member.key(), at))
            .collect();
        let mut bars = Vec::new();
        let mut ends = Vec::new();
        for (row, (member, _)) in rows.iter().enumerate() {
            if member.is_main() {
                continue;
            }
            for span in member.spans() {
                let is_open = span.until.is_none();
                bars.push(Bar {
                    row,
                    from: scale.share(span.from),
                    to: scale.share(span.until.unwrap_or(eye.at)),
                    ink: bar_ink(member, span.kind, is_open, cx),
                });
            }
            if let Some(ended) = member.ended()
                && member.standing() == Standing::Failed
            {
                ends.push((row, scale.share(ended), cx.theme().danger));
            }
        }
        let quiet: Hsla = rgb(drawn::EDGE).into();
        let reaches = picture.words.iter().filter_map(|word| {
            let (from, to) = travels(word)?;
            let is_a_message = word.kind == WordKind::Message;
            Some(Reach {
                from: *places.get(&from)?,
                to: *places.get(&to)?,
                at: scale.share(word.at),
                ink: match is_a_message {
                    true if word.is_lost() => cx.theme().danger,
                    true => cx.theme().muted_foreground,
                    false => quiet,
                },
                share: eye.share(word.id(), word.at, team::TRAVEL),
                is_a_message,
            })
        });
        let whole = scale.whole;
        Self {
            bars,
            reaches: reaches.collect(),
            ends,
            ticks: scale
                .ticks()
                .map(|tick| tick.num_milliseconds() as f32 / whole.num_milliseconds() as f32)
                .collect(),
            now: scale.share(eye.at),
            row: f32::from(height),
            rows: rows.len(),
            grid: cx.theme().border,
            bright: cx.theme().foreground,
        }
    }

    fn marks(self, width: f32) -> Vec<Mark> {
        let middle = |row: usize| (row + 1) as f32 * self.row - team::UNDER_BAR - team::BAR / 2.0;
        let bottom = self.rows as f32 * self.row;
        let upright = |x: f32, ink: Hsla| line(vec![Spot::new(x, 0.0), Spot::new(x, bottom)], ink);
        let mut marks: Vec<Mark> = self
            .ticks
            .iter()
            .map(|share| {
                let x = share * width;
                line(vec![Spot::new(x, 0.0), Spot::new(x, TICK)], self.grid)
            })
            .collect();
        let main = vec![
            Spot::new(0.0, middle(0)),
            Spot::new(self.now * width, middle(0)),
        ];
        marks.push(line(main, self.grid));
        let is_small = self.rows <= team::CROWD;
        let handed = self.reaches.iter().filter(|reach| !reach.is_a_message);
        for reach in handed.filter(|_| is_small) {
            marks.push(Mark::Line {
                points: reach.points(width, middle),
                ink: reach.ink,
                shown: reach.share,
                dashed: false,
            });
        }
        for bar in &self.bars {
            let from = bar.from * width;
            let long = ((bar.to - bar.from) * width).max(LEAST_BAR);
            let top = middle(bar.row) - team::BAR / 2.0;
            marks.push(Mark::Bar {
                area: Area::new(from, top, long, team::BAR),
                ink: bar.ink,
            });
        }
        for (row, at, ink) in &self.ends {
            let top = middle(*row) - team::BAR;
            marks.push(Mark::Bar {
                area: Area::new(at * width - 1.0, top, 2.0, team::BAR * 2.0),
                ink: *ink,
            });
        }
        for reach in self.reaches.iter().filter(|reach| reach.is_a_message) {
            let points = reach.points(width, middle);
            let (from, tip) = (points[0], points[1]);
            marks.push(Mark::Dot {
                at: from,
                radius: 2.5,
                ink: reach.ink,
            });
            if reach.share >= 1.0 {
                marks.push(Mark::Head {
                    tip,
                    from,
                    ink: reach.ink,
                });
            }
            marks.push(Mark::Line {
                points: points.clone(),
                ink: reach.ink,
                shown: reach.share,
                dashed: false,
            });
            marks.extend(on_the_way(&points, reach.share, self.bright));
        }
        marks.push(upright(self.now * width, self.bright.opacity(0.5)));
        marks
    }
}

impl Reach {
    fn points(&self, width: f32, middle: impl Fn(usize) -> f32) -> Vec<Spot> {
        let x = self.at * width;
        let (from, to) = (middle(self.from), middle(self.to));
        let away = team::BAR / 2.0 + 1.0;
        let edge = if from < to { to - away } else { to + away };
        vec![Spot::new(x, from), Spot::new(x, edge)]
    }
}

fn axis(scale: Scale, cx: &App) -> Div {
    let whole = scale.whole.num_milliseconds() as f32;
    let marks = scale.ticks().map(|tick| {
        let share = tick.num_milliseconds() as f32 / whole;
        (share < 0.94).then(|| {
            div()
                .absolute()
                .left(relative(share))
                .pl(space::S1)
                .whitespace_nowrap()
                .child(SharedString::from(words::stamp(tick)))
        })
    });
    div()
        .relative()
        .flex_none()
        .w_full()
        .h(team::AXIS)
        .type_note()
        .text_color(fill::idle(cx))
        .children(marks.flatten())
}

impl TeamView {
    fn lane(
        &self,
        (member, depth): (&Member, usize),
        height: Pixels,
        (cast, is_alone): (&Cast, bool),
        eye: &Eye<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = member.key();
        let ground = cx.theme().background;
        let is_compact = height < team::LANE_ROW;
        let is_live = member.is_open();
        let title = div()
            .min_w_0()
            .truncate()
            .type_body()
            .text_color(if is_live {
                cx.theme().foreground
            } else {
                fill::soft(cx)
            })
            .when(is_live, |title| title.font_medium())
            .child(SharedString::from(title_of(member, cast)));
        let is_told = eye.is_a_film() || !is_live || !cx.reduce_motion();
        let spent = (!member.is_main() && is_told).then(|| words::span(member.worked(eye.at)));
        let hover = fill::hover(cx);
        let row = h_flex()
            .id(ids::team_member(key))
            .relative()
            .w_full()
            .h(height)
            .items_start()
            .pt(space::S0_5)
            .pl(px(depth.saturating_sub(1) as f32 * team::LANE))
            .gap(space::S2)
            .rounded(radius::MD)
            .role(Aria::Button)
            .aria_label(format!(
                "{}, {}",
                title_of(member, cast),
                words::now(member, cast).whole()
            ))
            .hover(move |row| row.bg(hover))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open_member(key, cx)))
            .child(
                div()
                    .flex_none()
                    .bg(ground)
                    .child(mark(member, is_alone, size::TITLE_LINE, cx)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .items_start()
                    .child(div().max_w_full().bg(ground).pr(space::S2).child(title))
                    .when(!is_compact, |body| {
                        body.child(
                            doing(member, cast, cx)
                                .max_w_full()
                                .bg(ground)
                                .pr(space::S2),
                        )
                    }),
            )
            .children(spent.map(|spent| {
                div()
                    .flex_none()
                    .pl(space::S2)
                    .bg(ground)
                    .type_note()
                    .line_height(size::TITLE_LINE)
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(spent))
            }))
            .children(
                self.walk
                    .is_here(key)
                    .then(|| self.walk.sight_in(&self.rows)),
            );
        let row = match self.walk.is_focused(window) && self.walk.is_here(key) {
            true => self.walk.stop(key, row.keyboard_ring(cx)),
            false => self.walk.stop(key, row),
        };
        row.test_support().into_any_element()
    }

    pub(super) fn score(
        &self,
        picture: &Picture,
        cast: &Cast,
        eye: &Eye<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let rows = in_order(picture);
        let height = match is_tight(picture, window) {
            true => team::LANE_COMPACT,
            false => team::LANE_ROW,
        };
        let is_alone = picture.members.len() < 2;
        let score = Score::of(&rows, picture, eye, height, cx);
        let lanes = rows
            .iter()
            .map(|row| self.lane(*row, height, (cast, is_alone), eye, window, cx));
        let drawn = v_flex()
            .relative()
            .flex_none()
            .w_full()
            .h(height * rows.len() as f32)
            .child(sketch(move |size| score.marks(f32::from(size.width))))
            .children(lanes);
        v_flex()
            .size_full()
            .px(space::S2)
            .child(axis(Scale::of(picture, eye), cx))
            .child(
                div()
                    .id(ids::TEAM_ROWS)
                    .flex_none()
                    .w_full()
                    .max_h(relative(team::SCORE_SHARE))
                    .overflow_y_scroll()
                    .track_scroll(&self.rows)
                    .child(drawn),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .mx(-space::S2)
                    .children(self.shared_files(picture, cx))
                    .child(self.feed(picture, cast, eye, cx)),
            )
            .into_any_element()
    }
}
