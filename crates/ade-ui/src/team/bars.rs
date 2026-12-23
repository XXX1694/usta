use ade_core::team::{Member, SpanKind};
use ade_core::{EventId, Standing, Word, WordKind};
use ade_draw::Area;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Hsla, TestSupportExt, div, px, relative, rgb};

use super::TeamView;
use super::around::Around;
use super::paint::{Mark, sketch};
use super::words::is_said;
use crate::fill;
use crate::ids;
use crate::theme::drawn;
use crate::tokens::{size, space, team};

const LEAST_BAR: f32 = 3.0;
const OVER: f32 = 2.0;
const MOST_DOTS: usize = 40;

#[derive(Debug, PartialEq)]
struct Piece {
    from: f32,
    to: f32,
    ink: Hsla,
}

pub(super) fn came_back() -> Hsla {
    rgb(drawn::EDGE).into()
}

fn ink_of(kind: SpanKind, is_now: bool, cx: &App) -> Hsla {
    match kind {
        SpanKind::Asks => fill::waiting(cx),
        SpanKind::Work if is_now => cx.theme().ring,
        SpanKind::Waits if is_now => cx.theme().ring.opacity(team::WAITS_SHARE),
        SpanKind::Work => came_back(),
        SpanKind::Waits => came_back().opacity(team::WAITED_SHARE),
    }
}

fn round_began(member: &Member) -> usize {
    let spans = member.spans();
    let is_apart = |at: &usize| spans[*at - 1].until != Some(spans[*at].from);
    (1..spans.len()).rev().find(is_apart).unwrap_or_default()
}

fn pieces(member: &Member, around: &Around<'_>, cx: &App) -> Vec<Piece> {
    let round = round_began(member);
    let mut pieces: Vec<Piece> = Vec::new();
    for (at, span) in member.spans().iter().enumerate() {
        let piece = Piece {
            from: around.scale.share(span.from),
            to: around.scale.share(span.until.unwrap_or(around.eye.at)),
            ink: ink_of(span.kind, member.is_open() && at >= round, cx),
        };
        match pieces.last_mut() {
            Some(last) if last.ink == piece.ink && last.to >= piece.from => last.to = piece.to,
            _ => pieces.push(piece),
        }
    }
    pieces
}

fn marks(pieces: &[Piece], failures: &[f32], (width, height): (f32, f32), red: Hsla) -> Vec<Mark> {
    let bars = pieces.iter().map(|piece| Mark::Bar {
        area: Area::new(
            (piece.from * width).min(width - LEAST_BAR),
            0.0,
            ((piece.to - piece.from) * width).max(LEAST_BAR),
            height,
        ),
        ink: piece.ink,
    });
    let stripe = f32::from(size::STRIPE);
    let ticks = failures.iter().map(|at| Mark::Bar {
        area: Area::new(
            (at * width - stripe).max(0.0),
            -OVER,
            stripe,
            height + OVER * 2.0,
        ),
        ink: red,
    });
    bars.chain(ticks).collect()
}

fn is_dotted(word: &Word, member: &Member, around: &Around<'_>) -> bool {
    let is_talk = matches!(word.kind, WordKind::Message | WordKind::Report);
    is_talk && word.from.is(member.key()) && is_said(word, around.picture)
}

impl TeamView {
    fn dot(&self, word: &Word, around: &Around<'_>, cx: &Context<Self>) -> AnyElement {
        let id = word.id();
        let is_lit = self.lit == Some(id);
        let side = if is_lit { team::SAID_LIT } else { team::SAID };
        let ink = match (is_lit, word.is_lost()) {
            (_, true) => cx.theme().danger,
            (true, false) => cx.theme().foreground,
            (false, false) => fill::soft(cx),
        };
        div()
            .id(ids::team_said(id))
            .absolute()
            .left(relative(around.scale.share(word.at)))
            .top(relative(0.5))
            .mt(-team::REACH / 2.)
            .ml(-team::REACH / 2.)
            .size(team::REACH)
            .flex()
            .items_center()
            .justify_center()
            .on_hover(cx.listener(move |this, over: &bool, _, cx| this.light_up(id, *over, cx)))
            .child(div().size(px(side)).rounded_full().bg(ink))
            .test_support()
            .into_any_element()
    }

    pub(super) fn bar(&self, member: &Member, around: &Around<'_>, cx: &Context<Self>) -> Div {
        let between =
            |open: f32, folded: f32| open + (folded - open) * around.eye.folded(member).share();
        let (height, under) = match around.plan.is_tight {
            true => (team::BAR_TIGHT, team::UNDER_BAR_TIGHT),
            false => (
                between(team::BAR, team::BAR_TIGHT),
                between(team::UNDER_BAR, team::UNDER_BAR_FOLDED),
            ),
        };
        let pieces = pieces(member, around, cx);
        let failures = member.failures().iter().map(|at| around.scale.share(*at));
        let failures: Vec<f32> = failures.collect();
        let red = cx.theme().danger;
        let own = |word: &&Word| is_dotted(word, member, around);
        let said: Vec<&Word> = around.picture.words.iter().filter(own).collect();
        let hidden = said.len().saturating_sub(MOST_DOTS);
        let dots = said[hidden..].iter().map(|word| self.dot(word, around, cx));
        div()
            .absolute()
            .left(px(around.plan.left))
            .right(space::S2)
            .bottom(px(under))
            .h(px(height))
            .child(sketch(move |bounds| {
                let width = f32::from(bounds.size.width);
                marks(&pieces, &failures, (width, height), red)
            }))
            .children(dots)
    }

    pub(super) fn light_up(&mut self, word: EventId, over: bool, cx: &mut Context<Self>) {
        let lit = match over {
            true => Some(word),
            false => self.lit.filter(|lit| *lit != word),
        };
        if self.lit != lit {
            self.lit = lit;
            cx.notify();
        }
    }
}

pub(super) fn bend_ink(standing: Standing, cx: &App) -> Hsla {
    match standing {
        Standing::Starts | Standing::Works => cx.theme().ring,
        Standing::Waits => cx.theme().ring.opacity(team::WAITS_SHARE),
        Standing::AsksYou => fill::waiting(cx),
        Standing::Failed => cx.theme().danger,
        Standing::Done | Standing::Stopped | Standing::Left => came_back(),
    }
}
