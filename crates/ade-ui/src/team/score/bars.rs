use ade_core::Standing;
use ade_core::team::{Member, Span, SpanKind};
use ade_draw::Area;
use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla};

use super::super::paint::{Mark, bar};
use super::super::scale::{Lanes, Scale};
use crate::look::ActiveLook as _;
use crate::tokens::{mix, score, team};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Piece {
    pub(super) from: f32,
    pub(super) to: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Bar {
    work: Vec<Piece>,
    waits: Vec<Piece>,
    asks: Option<Piece>,
    failures: Vec<f32>,
    is_at_work: bool,
    is_open: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Inks {
    works: Hsla,
    held: Hsla,
    done: Hsla,
    future: Hsla,
    wire: Hsla,
    failed: Hsla,
}

impl Inks {
    pub(super) fn of(cx: &App) -> Self {
        let (theme, team) = (cx.theme(), &cx.look().team);
        Self {
            works: mix(theme.background, theme.ring, team.works_share),
            held: team.held,
            done: team.done,
            future: team.future,
            wire: team.wire,
            failed: theme.danger,
        }
    }

    pub(super) fn wire(self) -> Hsla {
        self.wire
    }
}

fn pieces(spans: &[Span], kind: SpanKind, scale: Scale, at: DateTime<Utc>) -> Vec<Piece> {
    let mut found: Vec<Piece> = Vec::new();
    for span in spans.iter().filter(|span| span.kind == kind) {
        let piece = Piece {
            from: scale.share(span.from),
            to: scale.share(span.until.unwrap_or(at)),
        };
        match found.last_mut().filter(|last| last.to >= piece.from) {
            Some(last) => last.to = piece.to.max(last.to),
            None => found.push(piece),
        }
    }
    found
}

impl Bar {
    pub(super) fn of(member: &Member, scale: Scale, at: DateTime<Utc>) -> Self {
        let spans = member.spans();
        let standing = member.standing();
        let asks = pieces(spans, SpanKind::Asks, scale, at);
        let failures = member.failures().iter().map(|at| scale.share(*at));
        Self {
            work: pieces(spans, SpanKind::Work, scale, at),
            waits: pieces(spans, SpanKind::Waits, scale, at),
            asks: asks
                .last()
                .copied()
                .filter(|_| standing == Standing::AsksYou),
            failures: failures.collect(),
            is_at_work: matches!(standing, Standing::Starts | Standing::Works),
            is_open: member.is_open(),
        }
    }

    pub(super) fn of_many<'a>(
        members: impl Iterator<Item = &'a Member>,
        scale: Scale,
        at: DateTime<Utc>,
    ) -> Self {
        let all = members.filter_map(|member| Self::of(member, scale, at).whole());
        let joined = all.reduce(|one, other| Piece {
            from: one.from.min(other.from),
            to: one.to.max(other.to),
        });
        Self {
            work: joined.into_iter().collect(),
            ..Self::default()
        }
    }

    pub(super) fn begins(&self) -> Option<f32> {
        self.whole().map(|whole| whole.from)
    }

    fn whole(&self) -> Option<Piece> {
        let all = self.work.iter().chain(&self.waits).chain(&self.asks);
        all.copied().reduce(|one, other| Piece {
            from: one.from.min(other.from),
            to: one.to.max(other.to),
        })
    }

    pub(super) fn last_work(&self) -> Option<Piece> {
        self.work.last().copied()
    }

    pub(super) fn asks(&self) -> Option<Piece> {
        self.asks
    }

    fn block(piece: Piece, lanes: Lanes, middle: f32, share: f32, ink: Hsla) -> Mark {
        let height = score::BAR.points() * share;
        let long = lanes.at(piece.to) - lanes.at(piece.from);
        let from = lanes.at(piece.from).min(lanes.right - team::BAR_LEAST);
        let area = Area::new(
            from,
            middle - height / 2.0,
            long.max(team::BAR_LEAST),
            height,
        );
        let radius = team::BAR_CORNER.min(area.width / 2.0);
        bar(area, radius, ink)
    }

    fn dashes(piece: Piece, lanes: Lanes, middle: f32, ink: Hsla) -> Vec<Mark> {
        let (from, to) = (lanes.at(piece.from), lanes.at(piece.to));
        let (from, to) = (from + score::STEM_AIR, to - score::STEM_AIR);
        let count = ((to - from) / (score::DASH * 2.0)).ceil().max(0.0) as usize;
        let dashes = (0..count).map(|at| {
            let from = from + at as f32 * score::DASH * 2.0;
            let long = score::DASH.min(to - from);
            let top = middle - team::WIRE_WIDTH / 2.0;
            bar(Area::new(from, top, long, team::WIRE_WIDTH), 0.0, ink)
        });
        dashes.collect()
    }

    pub(super) fn to_come(&self, lanes: Lanes, middle: f32, inks: Inks) -> Vec<Mark> {
        let work = self.work.iter();
        let blocks = work.map(|piece| Self::block(*piece, lanes, middle, 1.0, inks.future));
        blocks.collect()
    }

    pub(super) fn marks(&self, lanes: Lanes, middle: f32, share: f32, inks: Inks) -> Vec<Mark> {
        let last = self.work.len().saturating_sub(1);
        let mut marks: Vec<Mark> = Vec::new();
        for (at, piece) in self.work.iter().enumerate() {
            let ink = match (self.is_at_work && at == last, self.is_open) {
                (true, _) => inks.works,
                (false, true) => inks.held,
                (false, false) => inks.done,
            };
            marks.push(Self::block(*piece, lanes, middle, share, ink));
        }
        for piece in &self.waits {
            marks.extend(Self::dashes(*piece, lanes, middle, inks.wire));
        }
        if let Some(piece) = self.asks {
            let from = lanes.at(piece.from) + score::HANDLE.as_f32() + score::STEM_AIR;
            let long = (lanes.at(piece.to) - score::STEM_AIR - from).max(0.0);
            marks.push(bar(
                Area::new(from, middle - team::HAIR / 2.0, long, team::HAIR),
                0.0,
                inks.wire,
            ));
        }
        let height = score::FELL.points() * share;
        marks.extend(self.failures.iter().map(|at| {
            let left = lanes.at(*at) + score::FELL_AIR;
            let area = Area::new(left, middle - height / 2.0, team::TICK, height);
            bar(area, team::TICK_CORNER, inks.failed)
        }));
        marks
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn work_that_goes_on_without_a_pause_is_one_bar() {
        let began = Utc::now();
        let at = |seconds: i64| began + TimeDelta::seconds(seconds);
        let span = |kind, from: i64, until: Option<i64>| Span {
            kind,
            from: at(from),
            until: until.map(at),
        };
        let spans = [
            span(SpanKind::Work, 0, Some(20)),
            span(SpanKind::Work, 20, Some(40)),
            span(SpanKind::Waits, 40, Some(80)),
            span(SpanKind::Work, 80, None),
        ];
        let scale = Scale::between(began, at(100));
        let of = |kind| pieces(&spans, kind, scale, at(100));
        let piece = |from, to| Piece { from, to };
        assert_eq!(of(SpanKind::Work), [piece(0.0, 0.4), piece(0.8, 1.0)]);
        assert_eq!(of(SpanKind::Waits), [piece(0.4, 0.8)]);
        assert!(of(SpanKind::Asks).is_empty());
    }
}
