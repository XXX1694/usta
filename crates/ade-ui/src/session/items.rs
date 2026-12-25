use std::sync::Arc;

use ade_core::{TimelineItem, TraceEvent, TracePayload};
use gpui_kit::base::TextView;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, TestSupportExt, Window, div, px};

use super::crew::Part;
use super::prompt::prompt;
use super::said::said;
use super::sheet::{Sheet, note};
use super::{SessionView, cards, crew, figure, rows};
use crate::ids;
use crate::tokens::{Type, drawing, radius, sheet, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Prompt,
    Text,
    Row,
    Block,
    Card,
    Drawing,
}

impl Shape {
    pub(super) fn of(item: &TimelineItem) -> Self {
        match item {
            TimelineItem::Prompt(_) => Shape::Prompt,
            TimelineItem::Text(_) => Shape::Text,
            TimelineItem::Subagent(_) => Shape::Block,
            TimelineItem::Drawing(_) => Shape::Drawing,
            asked if asked.awaits_user() => Shape::Card,
            _ => Shape::Row,
        }
    }

    pub(super) fn gap_after(self, before: Option<Shape>) -> Pixels {
        match (before, self) {
            (None, _) => space::S6,
            (_, Shape::Prompt) => sheet::chapter(),
            (Some(Shape::Prompt), Shape::Drawing) => drawing::APART,
            (Some(Shape::Prompt), _) => space::S4,
            (_, Shape::Card) | (Some(Shape::Card), _) => space::S6,
            (_, Shape::Drawing) | (Some(Shape::Drawing), _) => drawing::APART,
            (Some(Shape::Row), Shape::Row) | (Some(Shape::Block), Shape::Block) => px(0.),
            _ => sheet::half(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub before: Option<Shape>,
}

pub(super) fn item(
    view: &SessionView,
    ix: usize,
    item: &TimelineItem,
    place: Place,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let gap = Shape::of(item).gap_after(place.before);
    let crew = match view.crew_at(ix, cx) {
        Some(Part::Leads(crew)) => crew,
        _ => Vec::new(),
    };
    let body = match item {
        TimelineItem::Prompt(event) => prompt(view, ix, event, window, cx),
        TimelineItem::Subagent(_) => match &crew[..] {
            [] => div().into_any_element(),
            [alone] => crew::alone(view, ix, alone, window, cx),
            crew => crew::block(view, ix, crew, window, cx),
        },
        TimelineItem::Drawing(event) => figure::figure(view, event, window, cx),
        TimelineItem::Text(event) => {
            let kept = view.kept_text(event.id, cx);
            text(event, view.sheet(), kept, cx)
        }
        other => step(view, ix, other, view.sheet(), window, cx),
    };
    let body = match view.lit(item.key(), window, cx) {
        Some(ground) => div()
            .w_full()
            .rounded(radius::LG)
            .bg(ground)
            .child(body)
            .into_any_element(),
        None => body,
    };
    div().w_full().pt(gap).child(body).into_any_element()
}

pub(super) fn step(
    view: &SessionView,
    ix: usize,
    item: &TimelineItem,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    match item {
        TimelineItem::Prompt(event) | TimelineItem::Text(event) => text(event, sheet, None, cx),
        TimelineItem::Row(row) => rows::tools(view, ix, row, sheet, window, cx),
        TimelineItem::Gate(event) => rows::check(view, ix, event, sheet, window, cx),
        TimelineItem::Error(event) => rows::error(view, ix, event, sheet, window, cx),
        TimelineItem::Permission(event) => cards::permission(view, event, sheet, window, cx),
        TimelineItem::Question(event) => cards::question(view, event, sheet, cx),
        TimelineItem::Subagent(_) | TimelineItem::Drawing(_) => div().into_any_element(),
    }
}

pub(super) fn body_of(event: &TraceEvent) -> &str {
    match &event.payload {
        TracePayload::Text { text } => text,
        _ => &event.summary,
    }
}

pub(super) fn hour(event: &TraceEvent, line: Pixels, beside: Pixels, cx: &App) -> AnyElement {
    let at = event.started_at.with_timezone(&chrono::Local);
    note(
        at.format("%H:%M").to_string(),
        beside,
        line,
        cx.theme().muted_foreground,
    )
    .into_any_element()
}

pub(super) fn first_word(text: &str) -> &str {
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    &text[..end]
}

fn text(event: &Arc<TraceEvent>, sheet: Sheet, kept: Option<TextView>, cx: &App) -> AnyElement {
    let written = kept.unwrap_or_else(|| said(event.id, body_of(event), cx));
    sheet
        .row(
            None,
            div()
                .id(ids::timeline_event(event.id))
                .w_full()
                .map(|text| match sheet {
                    Sheet::Inner => text.type_body(),
                    _ => text.type_prose(),
                })
                .child(written)
                .test_support(),
        )
        .into_any_element()
}
