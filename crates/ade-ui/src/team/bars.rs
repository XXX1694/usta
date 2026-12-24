use ade_core::team::{Member, Span, SpanKind};
use ade_draw::Area;
use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Corners, Hsla, px, rgb};

use super::paint::{Mark, bar};
use super::scale::{Lanes, Scale};
use crate::tokens::{mix, team};

const NEXT_TO_A_THREAD: f32 = 3.0;
const TICK_CORNER: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    from: f32,
    to: f32,
    ink: Hsla,
    is_thread: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Bar {
    runs: Vec<Vec<Piece>>,
    failures: Vec<f32>,
    goes_on: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Lane {
    pub(super) lanes: Lanes,
    pub(super) middle: f32,
    pub(super) height: f32,
    pub(super) radius: f32,
}

fn is_apart(before: &Span, after: &Span) -> bool {
    before.until != Some(after.from)
}

fn runs(spans: &[Span]) -> Vec<&[Span]> {
    spans
        .chunk_by(|before, after| !is_apart(before, after))
        .collect()
}

pub(super) fn stretches(member: &Member, scale: Scale, at: DateTime<Utc>) -> Vec<(f32, f32)> {
    let runs = runs(member.spans()).into_iter();
    let ends = |span: &Span| scale.share(span.until.unwrap_or(at));
    let ends = runs.filter_map(|run| Some((scale.share(run.first()?.from), ends(run.last()?))));
    ends.collect()
}

fn ink_of(kind: SpanKind, is_now: bool, cx: &App) -> Hsla {
    let theme = cx.theme();
    let tint = |share: f32| mix(theme.background, theme.ring, share);
    match kind {
        SpanKind::Work if is_now => tint(team::WORKS_SHARE),
        SpanKind::Waits | SpanKind::Asks if is_now => tint(team::WAITS_SHARE),
        SpanKind::Work => rgb(team::DONE).into(),
        SpanKind::Waits | SpanKind::Asks => rgb(team::WAITED).into(),
    }
}

impl Bar {
    pub(super) fn of(
        member: &Member,
        scale: Scale,
        at: DateTime<Utc>,
        thread: Hsla,
        cx: &App,
    ) -> Self {
        let all = runs(member.spans());
        let last = all.len().saturating_sub(1);
        let piece = |span: &Span, is_now: bool| {
            let is_thread = span.kind == SpanKind::Asks && span.until.is_none();
            Piece {
                from: scale.share(span.from),
                to: scale.share(span.until.unwrap_or(at)),
                ink: match is_thread {
                    true => thread,
                    false => ink_of(span.kind, is_now, cx),
                },
                is_thread,
            }
        };
        let runs = all.iter().enumerate().map(|(place, run)| {
            let is_now = member.is_open() && place == last;
            let mut pieces: Vec<Piece> = Vec::new();
            for span in *run {
                let next = piece(span, is_now);
                match pieces.last_mut() {
                    Some(before) if before.ink == next.ink => before.to = next.to,
                    _ => pieces.push(next),
                }
            }
            pieces
        });
        let failures = member.failures().iter().map(|at| scale.share(*at));
        Self {
            runs: runs.collect(),
            failures: failures.collect(),
            goes_on: member.is_open(),
        }
    }

    pub(super) fn without_its_last_failure(mut self) -> Self {
        self.failures.pop();
        self
    }

    pub(super) fn to_come(member: &Member, scale: Scale, at: DateTime<Utc>) -> Self {
        let runs = stretches(member, scale, at).into_iter();
        let runs = runs.map(|(from, to)| {
            vec![Piece {
                from,
                to,
                ink: rgb(team::FUTURE).into(),
                is_thread: false,
            }]
        });
        Self {
            runs: runs.collect(),
            failures: Vec::new(),
            goes_on: false,
        }
    }

    pub(super) fn marks(&self, lane: Lane, share: f32, red: Hsla) -> Vec<Mark> {
        let mut marks = Vec::new();
        let last = self.runs.len().saturating_sub(1);
        for (place, run) in self.runs.iter().enumerate() {
            let goes_on = self.goes_on && place == last;
            marks.extend(run_marks(run, goes_on, lane, share));
        }
        let tick = team::THREAD;
        let failures = self.failures.iter().map(|at| {
            let x = (lane.lanes.at(*at) - tick).max(lane.lanes.left);
            let area = Area::new(x, lane.middle - lane.height / 2.0, tick, lane.height);
            bar(area, TICK_CORNER, red.opacity(share))
        });
        marks.extend(failures);
        marks
    }
}

fn run_marks(run: &[Piece], goes_on: bool, lane: Lane, share: f32) -> Vec<Mark> {
    let Lane {
        lanes,
        middle,
        height,
        radius,
    } = lane;
    let is_thread = |place: usize| run.get(place).is_some_and(|piece| piece.is_thread);
    let starts_of_the_thread = |piece: &Piece| {
        let least = lanes.at(piece.to) - team::THREAD_LEAST;
        lanes.at(piece.from).min(least).max(lanes.left)
    };
    let pieces = run.iter().enumerate().map(|(place, piece)| {
        let ink = piece.ink.opacity(share);
        let (from, to) = (lanes.at(piece.from), lanes.at(piece.to));
        if piece.is_thread {
            let from = starts_of_the_thread(piece);
            let area = Area::new(from, middle - team::THREAD / 2.0, to - from, team::THREAD);
            return bar(area, team::THREAD / 2.0, ink);
        }
        let to = match run.get(place + 1).filter(|next| next.is_thread) {
            Some(next) => to.min(starts_of_the_thread(next) - NEXT_TO_A_THREAD),
            None => to,
        };
        let is_first = place == 0;
        let is_last = place + 1 == run.len();
        let long = (to - from).max(team::BAR_LEAST);
        let from = match is_first && is_last {
            true => from.min(lanes.right - long),
            false => from,
        };
        let round = |is_round: bool| {
            let radius = radius.min(long / 2.0);
            px(if is_round { radius } else { 0.0 })
        };
        let starts = round(is_first);
        let ends = round((is_last && !goes_on) || is_thread(place + 1));
        Mark::Bar {
            area: Area::new(from, middle - height / 2.0, long, height),
            corners: Corners {
                top_left: starts,
                bottom_left: starts,
                top_right: ends,
                bottom_right: ends,
            },
            ink,
        }
    });
    pieces.collect()
}
