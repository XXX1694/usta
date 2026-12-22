use std::sync::Arc;

use ade_core::{AgentKind, AgentStatus, EventId, TimelineItem, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Pixels, TestSupportExt, Window, div, px, relative};

use super::said::said;
use super::{SessionView, cards, rows, subagent};
use crate::fill;
use crate::ids;
use crate::status::agent_name;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::{agent_mark, paragraphs, row_icon};

const YOU: &str = "You";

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

    fn first_line(self) -> Pixels {
        match self {
            Shape::Prompt | Shape::Text => size::PROSE_LINE,
            Shape::Row => size::ROW_SM,
            Shape::Block => size::ROW_XL,
            Shape::Card => space::CARD * 2. + size::TITLE_LINE,
        }
    }

    pub(super) fn gap_after(self, before: Option<Shape>) -> Pixels {
        match (before, self) {
            (None, _) => space::S6,
            (_, Shape::Prompt) => space::S8,
            (Some(Shape::Prompt), _) => space::S5,
            (_, Shape::Card) | (Some(Shape::Card), _) => space::S4,
            (Some(Shape::Row), Shape::Row) | (Some(Shape::Block), Shape::Block) => px(0.),
            (Some(Shape::Row), Shape::Text) | (Some(Shape::Text), Shape::Row) => space::S2,
            _ => space::S3,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub before: Option<Shape>,
    pub after: Option<Shape>,
    pub lead: Option<AgentKind>,
}

pub(super) fn column(child: impl IntoElement) -> Div {
    div().w_full().px(space::GUTTER).child(
        div()
            .w_full()
            .max_w(layout::CONTENT_WIDTH)
            .mx_auto()
            .child(child),
    )
}

pub(super) fn item(
    view: &SessionView,
    ix: usize,
    item: &TimelineItem,
    place: Place,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let shape = Shape::of(item);
    let gap = shape.gap_after(place.before);
    let body = match item {
        TimelineItem::Prompt(event) => prompt(event, cx),
        TimelineItem::Subagent(crew) => subagent::block(view, ix, crew, place, window, cx),
        other => step(view, ix, other, window, cx),
    };
    let lead = place.lead.map(|agent| {
        hanging(shape.first_line())
            .left(-space::HANG)
            .child(speaker(item.key(), agent, cx))
    });
    column(
        div()
            .w_full()
            .pt(gap)
            .when(place.after.is_none(), |last| last.pb(space::S4))
            .child(div().relative().w_full().child(body).children(lead)),
    )
    .into_any_element()
}

pub(super) fn step(
    view: &SessionView,
    ix: usize,
    item: &TimelineItem,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    match item {
        TimelineItem::Prompt(event) | TimelineItem::Text(event) => text(event),
        TimelineItem::Row(row) => rows::tools(view, ix, row, window, cx),
        TimelineItem::Gate(event) => rows::check(view, ix, event, window, cx),
        TimelineItem::Error(event) => rows::error(view, ix, event, window, cx),
        TimelineItem::Permission(event) => cards::permission(view, event, cx),
        TimelineItem::Question(event) => cards::question(view, event, cx),
        TimelineItem::Subagent(_) => div().into_any_element(),
    }
}

fn body_of(event: &TraceEvent) -> &str {
    match &event.payload {
        TracePayload::Text { text } => text,
        _ => &event.summary,
    }
}

fn hanging(line: Pixels) -> Div {
    h_flex().absolute().top_0().h(line).w(size::ICON)
}

fn speaker(key: EventId, agent: AgentKind, cx: &App) -> impl IntoElement {
    div()
        .id(ids::speaker(key))
        .flex_none()
        .child(agent_mark(
            agent,
            AgentStatus::Idle,
            false,
            ids::speaker(key),
            cx,
        ))
        .tooltip(move |window, cx| Tooltip::new(agent_name(agent)).build(window, cx))
}

fn prompt(event: &TraceEvent, cx: &App) -> AnyElement {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .items_end()
        .child(
            div()
                .relative()
                .max_w(relative(layout::BUBBLE_SHARE))
                .px(space::S4)
                .py(space::S2)
                .rounded(radius::XL)
                .bg(fill::bubble(cx))
                .type_prose()
                .child(paragraphs(body_of(event)))
                .child(
                    hanging(size::PROSE_LINE + space::S2 * 2.)
                        .right(-space::HANG)
                        .child(
                            div()
                                .id(ids::speaker(event.id))
                                .child(
                                    row_icon(IconName::CircleUserRound)
                                        .text_color(theme.muted_foreground),
                                )
                                .tooltip(|window, cx| Tooltip::new(YOU).build(window, cx)),
                        ),
                ),
        )
        .into_any_element()
}

fn text(event: &Arc<TraceEvent>) -> AnyElement {
    div()
        .id(ids::timeline_event(event.id))
        .w_full()
        .type_prose()
        .child(said(event.id, body_of(event)))
        .test_support()
        .into_any_element()
}
