use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{
    AgentKind, AgentStatus, EventId, RowKind, RowLabel, TimelineItem, ToolRow, TraceEvent,
    TracePayload,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Hsla, SharedString, TestSupportExt, div, relative,
};

use super::said::said;
use super::{SessionView, cards};
use crate::code::{code_block, lang_of};
use crate::detail::{event_detail, has_detail, last_line};
use crate::fill;
use crate::ids;
use crate::marks::tool_icon;
use crate::motion::Reveal;
use crate::status::{Tone, agent_name, gate_word};
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space, width};
use crate::widgets::{
    ROW_GROUP, agent_mark, diff_stat, dot, glyph, inline_icon, mono, paragraphs, row_icon,
};

const YOU: &str = "You";

pub(super) struct Toggle {
    pub key: EventId,
    pub ix: usize,
    pub open: bool,
}

pub(super) fn column(child: impl IntoElement) -> Div {
    div().w_full().px(space::S6).child(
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
    lead: Option<AgentKind>,
    reveal: Reveal,
    cx: &Context<SessionView>,
) -> AnyElement {
    let body = match item {
        TimelineItem::Prompt(event) => prompt(event, cx),
        TimelineItem::Text(event) => text(event),
        TimelineItem::Row(row) => tool_row(view, ix, row, reveal, cx),
        TimelineItem::Gate(event) => gate(view, ix, event, reveal, cx),
        TimelineItem::Permission(event) => cards::permission(view, event, cx),
        TimelineItem::Question(event) => cards::question(view, event, cx),
        TimelineItem::Error(event) => error(view, ix, event, reveal, cx),
    };
    let opens_turn = item.is_prompt() && ix > 0;
    column(
        v_flex()
            .w_full()
            .when(opens_turn, |turn| {
                turn.mt(space::S6)
                    .pt(space::S4)
                    .border_t_1()
                    .border_color(cx.theme().border)
            })
            .children(lead.map(|agent| speaker(item.key(), agent, cx)))
            .child(body),
    )
    .into_any_element()
}

pub(super) fn head(
    id: ElementId,
    icon: IconName,
    tint: Option<Hsla>,
    label: RowLabel,
    extra: Option<AnyElement>,
    toggle: Option<Toggle>,
    cx: &Context<SessionView>,
) -> AnyElement {
    let theme = cx.theme();
    let hover = fill::hover(cx);
    let coded = label.code.is_some();
    h_flex()
        .id(id)
        .w_full()
        .h(size::ROW)
        .px(space::S1)
        .gap(space::S2)
        .rounded(radius::MD)
        .text_color(theme.muted_foreground)
        .group(ROW_GROUP)
        .child(match tint {
            Some(tint) => row_icon(icon).text_color(tint).into_any_element(),
            None => glyph(icon, size::ICON, false, cx).into_any_element(),
        })
        .child(
            div()
                .min_w_0()
                .when(coded, |name| name.max_w(width::NAME))
                .truncate()
                .child(SharedString::from(label.text)),
        )
        .children(label.code.map(|code| {
            mono(code, cx)
                .min_w_0()
                .truncate()
                .text_color(theme.foreground)
        }))
        .children(extra)
        .children(label.note.map(|note| {
            div()
                .min_w_0()
                .when(coded, |said| said.max_w(width::NOTE))
                .truncate()
                .child(SharedString::from(format!("· {note}")))
        }))
        .when_some(toggle, |row, toggle| {
            let Toggle { key, ix, open } = toggle;
            row.cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
                .child(inline_icon(if open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                }))
        })
        .test_support()
        .into_any_element()
}

fn body_of(event: &TraceEvent) -> &str {
    match &event.payload {
        TracePayload::Text { text } => text,
        _ => &event.summary,
    }
}

fn speaker(key: EventId, agent: AgentKind, cx: &App) -> impl IntoElement {
    h_flex().px(space::S1).pt(space::S2).pb(space::S1).child(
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
            .tooltip(move |window, cx| Tooltip::new(agent_name(agent)).build(window, cx)),
    )
}

fn prompt(event: &TraceEvent, cx: &App) -> AnyElement {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .items_end()
        .gap(space::S1)
        .pt(space::S5)
        .pb(space::S1)
        .child(
            div()
                .id(ids::speaker(event.id))
                .child(row_icon(IconName::CircleUserRound).text_color(theme.muted_foreground))
                .tooltip(|window, cx| Tooltip::new(YOU).build(window, cx)),
        )
        .child(
            div()
                .max_w(relative(layout::BUBBLE_SHARE))
                .px(space::S4)
                .py(space::S3)
                .rounded(radius::LG)
                .border_1()
                .border_color(theme.border)
                .bg(theme.secondary)
                .type_body()
                .child(paragraphs(body_of(event))),
        )
        .into_any_element()
}

fn text(event: &TraceEvent) -> AnyElement {
    div()
        .id(ids::timeline_event(event.id))
        .w_full()
        .px(space::S1)
        .py(space::S1)
        .type_body()
        .child(said(event.id, body_of(event)))
        .test_support()
        .into_any_element()
}

fn tool_row(
    view: &SessionView,
    ix: usize,
    row: &ToolRow,
    reveal: Reveal,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = row.key();
    let open = view.is_expanded(key);
    let expandable = row.is_merged() || row.events().iter().any(|event| has_detail(event));
    let (added, removed) = row.diff_stat();
    let stat =
        (added + removed > 0).then(|| diff_stat(added, removed, true, cx).into_any_element());
    let tint = row.failed().then_some(cx.theme().danger);
    v_flex()
        .w_full()
        .child(head(
            ids::timeline_row(key),
            tool_icon(row.kind()),
            tint,
            row.label().signed(row.subagent()),
            stat,
            expandable.then_some(Toggle { key, ix, open }),
            cx,
        ))
        .when(expandable && reveal.shown(), |body| {
            body.child(reveal.wrap(detail(key, row.kind(), row.events(), row.is_merged(), cx)))
        })
        .into_any_element()
}

fn detail(
    key: EventId,
    kind: RowKind,
    events: &[Arc<TraceEvent>],
    merged: bool,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    v_flex()
        .id(ids::timeline_detail(key))
        .w_full()
        .pl(space::S1 + size::ICON + space::S2)
        .pt(space::S1)
        .pb(space::S2)
        .gap(space::S2)
        .children(events.iter().map(|event| {
            let lines = event_detail(event, layout::DETAIL_LINES);
            let label = event_label(kind, event);
            v_flex()
                .w_full()
                .gap(space::S1)
                .when(merged, |block| {
                    block.child(
                        h_flex()
                            .gap(space::S2)
                            .type_meta()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(label.text))
                            .children(label.code.map(|code| mono(code, cx).min_w_0().truncate())),
                    )
                })
                .when(!lines.is_empty(), |block| {
                    block.child(code_block(&lines, lang_of(event), cx))
                })
        }))
        .test_support()
        .into_any_element()
}

fn gate(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    reveal: Reveal,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = event.id;
    let open = view.is_expanded(key);
    let expandable = has_detail(event);
    let (label, extra) = match &event.payload {
        TracePayload::Gate {
            check,
            status,
            output,
            ..
        } => (
            RowLabel {
                text: "Gate".to_owned(),
                code: Some(check.clone()),
                note: last_line(output),
            },
            Some(
                h_flex()
                    .flex_none()
                    .gap(space::S1)
                    .child(dot(Tone::from(*status).color(cx)))
                    .child(gate_word(*status))
                    .into_any_element(),
            ),
        ),
        _ => (
            RowLabel {
                text: event.summary.clone(),
                ..RowLabel::default()
            },
            None,
        ),
    };
    v_flex()
        .w_full()
        .child(head(
            ids::timeline_row(key),
            IconName::ShieldCheck,
            None,
            label,
            extra,
            expandable.then_some(Toggle { key, ix, open }),
            cx,
        ))
        .when(expandable && reveal.shown(), |body| {
            body.child(reveal.wrap(detail(
                key,
                RowKind::Command,
                std::slice::from_ref(event),
                false,
                cx,
            )))
        })
        .into_any_element()
}

fn error(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    reveal: Reveal,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = event.id;
    let open = view.is_expanded(key);
    let expandable = has_detail(event);
    v_flex()
        .w_full()
        .child(head(
            ids::timeline_row(key),
            IconName::CircleX,
            Some(cx.theme().danger),
            RowLabel {
                text: event.summary.clone(),
                ..RowLabel::default()
            }
            .signed(event.subagent()),
            None,
            expandable.then_some(Toggle { key, ix, open }),
            cx,
        ))
        .when(expandable && reveal.shown(), |body| {
            body.child(reveal.wrap(detail(
                key,
                RowKind::Tool,
                std::slice::from_ref(event),
                false,
                cx,
            )))
        })
        .into_any_element()
}
