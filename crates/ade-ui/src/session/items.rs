use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{EventId, RowKind, RowLabel, TimelineItem, ToolRow, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Hsla, SharedString, TestSupportExt, div, relative,
};

use super::{SessionView, cards};
use crate::detail::{event_detail, has_detail};
use crate::ids;
use crate::status::{Tone, gate_word};
use crate::theme::layout;
use crate::widgets::{code_block, diff_stat, dot, mono, paragraphs, row_icon};

const TEXT_LINE_HEIGHT: f32 = 1.55;
const NOTE_LIMIT: usize = 64;

pub(super) struct Toggle {
    pub key: EventId,
    pub ix: usize,
    pub open: bool,
}

pub(super) fn column(child: impl IntoElement) -> Div {
    div().w_full().px_6().child(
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
    lead: Option<&'static str>,
    cx: &Context<SessionView>,
) -> AnyElement {
    let body = match item {
        TimelineItem::Prompt(event) => prompt(event, cx),
        TimelineItem::Text(event) => text(event),
        TimelineItem::Row(row) => tool_row(view, ix, row, cx),
        TimelineItem::Gate(event) => gate(view, ix, event, cx),
        TimelineItem::Permission(event) => cards::permission(view, event, cx),
        TimelineItem::Question(event) => cards::question(view, event, cx),
        TimelineItem::Error(event) => error(view, ix, event, cx),
    };
    column(
        v_flex()
            .w_full()
            .children(lead.map(|lead| {
                div()
                    .px_1p5()
                    .pt_2()
                    .pb_1()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(lead)
            }))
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
    let hover = theme.muted;
    let coded = label.code.is_some();
    h_flex()
        .id(id)
        .w_full()
        .h_7()
        .px_1p5()
        .gap_2()
        .rounded_md()
        .text_color(theme.muted_foreground)
        .child(row_icon(icon).text_color(tint.unwrap_or(theme.muted_foreground)))
        .child(
            div()
                .map(|name| {
                    if coded {
                        name.flex_none()
                    } else {
                        name.min_w_0().truncate()
                    }
                })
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
                .map(|said| {
                    if coded {
                        said.flex_none()
                    } else {
                        said.min_w_0().truncate()
                    }
                })
                .child(SharedString::from(format!("· {note}")))
        }))
        .when_some(toggle, |row, toggle| {
            let Toggle { key, ix, open } = toggle;
            row.cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
                .child(
                    Icon::new(if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .xsmall(),
                )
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

fn prompt(event: &TraceEvent, cx: &App) -> AnyElement {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .items_end()
        .gap_1()
        .pt_5()
        .pb_1()
        .child(
            div()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child("You"),
        )
        .child(
            div()
                .max_w(relative(layout::BUBBLE_SHARE))
                .px_3p5()
                .py_2p5()
                .rounded_lg()
                .bg(theme.secondary)
                .line_height(relative(TEXT_LINE_HEIGHT))
                .child(paragraphs(body_of(event))),
        )
        .into_any_element()
}

fn text(event: &TraceEvent) -> AnyElement {
    div()
        .w_full()
        .px_1p5()
        .py_1p5()
        .line_height(relative(TEXT_LINE_HEIGHT))
        .child(paragraphs(body_of(event)))
        .into_any_element()
}

fn icon_of(kind: RowKind) -> IconName {
    match kind {
        RowKind::Read => IconName::Eye,
        RowKind::Edit => IconName::Pencil,
        RowKind::Command => IconName::Terminal,
        RowKind::Search => IconName::Search,
        RowKind::Git => IconName::GitBranch,
        RowKind::Subagent => IconName::Bot,
        RowKind::Device => IconName::Smartphone,
        RowKind::Tool => IconName::Wrench,
    }
}

fn tool_row(view: &SessionView, ix: usize, row: &ToolRow, cx: &Context<SessionView>) -> AnyElement {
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
            icon_of(row.kind()),
            tint,
            row.label(),
            stat,
            expandable.then_some(Toggle { key, ix, open }),
            cx,
        ))
        .when(open && expandable, |body| {
            body.child(detail(key, row.kind(), row.events(), row.is_merged(), cx))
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
        .pl_7()
        .pt_1()
        .pb_2()
        .gap_2()
        .children(events.iter().map(|event| {
            let lines = event_detail(event, layout::DETAIL_LINES);
            let label = event_label(kind, event);
            v_flex()
                .w_full()
                .gap_1()
                .when(merged, |block| {
                    block.child(
                        h_flex()
                            .gap_2()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(label.text))
                            .children(label.code.map(|code| mono(code, cx).min_w_0().truncate())),
                    )
                })
                .when(!lines.is_empty(), |block| {
                    block.child(code_block(&lines, cx))
                })
        }))
        .test_support()
        .into_any_element()
}

fn last_line(output: &str) -> Option<String> {
    output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .filter(|line| line.chars().count() <= NOTE_LIMIT)
        .map(str::to_owned)
}

fn gate(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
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
                    .gap_1p5()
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
        .when(open && expandable, |body| {
            body.child(detail(
                key,
                RowKind::Command,
                std::slice::from_ref(event),
                false,
                cx,
            ))
        })
        .into_any_element()
}

fn error(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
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
            },
            None,
            expandable.then_some(Toggle { key, ix, open }),
            cx,
        ))
        .when(open && expandable, |body| {
            body.child(detail(
                key,
                RowKind::Tool,
                std::slice::from_ref(event),
                false,
                cx,
            ))
        })
        .into_any_element()
}
