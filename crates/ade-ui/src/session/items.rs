use std::sync::Arc;

use ade_core::{AgentKind, AgentStatus, EventId, TimelineItem, TraceEvent, TracePayload};
use gpui_kit::base::TextView;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, TestSupportExt, Window, div, px};

use super::prompt::prompt;
use super::said::said;
use super::sheet::{Sheet, note};
use super::{SessionView, cards, rows, subagent};
use crate::field;
use crate::ids;
use crate::status::agent_name;
use crate::tokens::{Type, sheet, size, space};
use crate::widgets::agent_mark;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Prompt,
    Text,
    Row,
    Block,
    Card,
}

impl Shape {
    pub(super) fn of(item: &TimelineItem) -> Self {
        match item {
            TimelineItem::Prompt(_) => Shape::Prompt,
            TimelineItem::Text(_) => Shape::Text,
            TimelineItem::Subagent(_) => Shape::Block,
            asked if asked.awaits_user() => Shape::Card,
            _ => Shape::Row,
        }
    }

    pub(super) fn gap_after(self, before: Option<Shape>) -> Pixels {
        match (before, self) {
            (None, _) => space::S6,
            (_, Shape::Prompt) => sheet::CHAPTER,
            (Some(Shape::Prompt), _) => space::S4,
            (_, Shape::Card) | (Some(Shape::Card), _) => space::S6,
            (Some(Shape::Row), Shape::Row) | (Some(Shape::Block), Shape::Block) => px(0.),
            _ => sheet::HALF,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub before: Option<Shape>,
    pub after: Option<Shape>,
    pub lead: Option<AgentKind>,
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
    let body = match item {
        TimelineItem::Prompt(event) => prompt(view, ix, event, window, cx),
        TimelineItem::Subagent(crew) => subagent::block(view, ix, crew, window, cx),
        TimelineItem::Text(event) => {
            let lead = place
                .lead
                .map(|agent| speaker(item.key(), agent, size::PROSE_LINE, cx));
            let kept = view.kept_text(event.id, cx);
            text(event, view.sheet(), lead, kept, cx)
        }
        other => step(view, ix, other, view.sheet(), window, cx),
    };
    let opens = Shape::of(item) == Shape::Prompt && place.before.is_some();
    let line = opens.then(|| {
        let line = field::chapter(item.key(), view.works_on(item.key(), cx), cx);
        view.sheet()
            .row(None, div().w_full().h(sheet::CHAPTER).child(line))
    });
    div()
        .w_full()
        .map(|row| match line {
            Some(line) => row.child(line),
            None => row.pt(gap),
        })
        .when(place.after.is_none(), |last| last.pb(space::S6))
        .child(body)
        .into_any_element()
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
        TimelineItem::Prompt(event) | TimelineItem::Text(event) => {
            text(event, sheet, None, None, cx)
        }
        TimelineItem::Row(row) => rows::tools(view, ix, row, sheet, window, cx),
        TimelineItem::Gate(event) => rows::check(view, ix, event, sheet, window, cx),
        TimelineItem::Error(event) => rows::error(view, ix, event, sheet, window, cx),
        TimelineItem::Permission(event) => cards::permission(view, event, sheet, cx),
        TimelineItem::Question(event) => cards::question(view, event, sheet, cx),
        TimelineItem::Subagent(_) => div().into_any_element(),
    }
}

pub(super) fn body_of(event: &TraceEvent) -> &str {
    match &event.payload {
        TracePayload::Text { text } => text,
        _ => &event.summary,
    }
}

pub(super) fn speaker(key: EventId, agent: AgentKind, line: Pixels, cx: &App) -> AnyElement {
    div()
        .id(ids::speaker(key))
        .flex()
        .flex_none()
        .items_center()
        .h(line)
        .child(agent_mark(
            agent,
            AgentStatus::Idle,
            false,
            ids::speaker(key),
            cx,
        ))
        .tooltip(move |window, cx| Tooltip::new(agent_name(agent)).build(window, cx))
        .into_any_element()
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

impl SessionView {
    fn works_on(&self, prompt: EventId, cx: &App) -> bool {
        let state = self.cockpit.read(cx).state();
        let session = self.shown.and_then(|id| state.session(id));
        if session.is_none_or(|session| session.agent_status != AgentStatus::Working) {
            return false;
        }
        let timeline = self.shown.and_then(|id| state.timeline(id));
        let last = timeline.and_then(|timeline| {
            timeline.items().iter().rev().find_map(|item| match item {
                TimelineItem::Prompt(event) => Some(event.id),
                _ => None,
            })
        });
        last == Some(prompt)
    }
}

pub(super) fn first_word(text: &str) -> &str {
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    &text[..end]
}

fn text(
    event: &Arc<TraceEvent>,
    sheet: Sheet,
    lead: Option<AnyElement>,
    kept: Option<TextView>,
    cx: &App,
) -> AnyElement {
    let written = kept.unwrap_or_else(|| said(event.id, body_of(event), cx));
    sheet
        .row(
            lead,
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
