use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{EventId, GateStatus, RowKind, RowLabel, ToolRow, TraceEvent, TracePayload};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Hsla, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::entry::{Line, Toggle, line};
use super::sheet::Sheet;
use super::walk::opens;
use crate::code::{code_block, lang_of};
use crate::detail::{event_detail, last_line};
use crate::ids;
use crate::status::{Tone, gate_word};
use crate::theme::layout;
use crate::tokens::{Type, space};
use crate::widgets::{diff_stat, mono};

const CHECK: &str = "Check";
const PROBLEM: &str = "Error";

fn folded(
    view: &SessionView,
    ix: usize,
    row: Line,
    kind: RowKind,
    events: &[Arc<TraceEvent>],
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let expandable = opens(events);
    let merged = events.len() > 1;
    let Some(key) = events.first().map(|event| event.id) else {
        return div().into_any_element();
    };
    let open = view.is_expanded(key);
    let reveal = view.reveal(key, window, cx);
    let row = Line {
        toggle: expandable.then_some(Toggle {
            key,
            ix,
            open,
            ringed: view.rings(key, window),
        }),
        ..row
    };
    v_flex()
        .w_full()
        .child(
            div()
                .relative()
                .w_full()
                .child(line(row, sheet, cx))
                .children(view.sighted(key)),
        )
        .when(expandable && reveal.shown(), |body| {
            body.child(sheet.row(None, reveal.wrap(detail(key, kind, events, merged, cx))))
        })
        .into_any_element()
}

fn failed(count: usize, danger: Hsla) -> AnyElement {
    div()
        .flex_none()
        .text_color(danger)
        .child(SharedString::from(format!("{count} failed")))
        .into_any_element()
}

pub(super) fn tools(
    view: &SessionView,
    ix: usize,
    row: &ToolRow,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let (added, removed) = row.diff_stat();
    let failures = row.failures();
    let danger = cx.theme().danger;
    let alone = !row.is_merged();
    let extra = (added + removed > 0 || (failures > 0 && !alone)).then(|| {
        h_flex()
            .flex_none()
            .gap(space::S2)
            .when(added + removed > 0, |extra| {
                extra.child(diff_stat(added, removed, false, cx))
            })
            .when(failures > 0 && !alone, |extra| {
                extra.child(failed(failures, danger))
            })
            .into_any_element()
    });
    let line = Line {
        id: ids::timeline_row(row.key()),
        tint: (alone && failures > 0).then_some(danger),
        label: row.label(),
        extra,
        said: None,
        toggle: None,
    };
    folded(view, ix, line, row.kind(), row.events(), sheet, window, cx)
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
        .pt(space::S1)
        .pb(space::S3)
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

pub(super) fn check(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let (extra, label) = match &event.payload {
        TracePayload::Gate {
            check,
            status,
            output,
            ..
        } => {
            let tone = match status {
                GateStatus::Passed | GateStatus::Failed => Tone::from(*status).color(cx),
                GateStatus::NotRun | GateStatus::Running => cx.theme().muted_foreground,
            };
            let word = div()
                .flex_none()
                .text_color(tone)
                .child(gate_word(*status))
                .into_any_element();
            let label = RowLabel {
                text: CHECK.to_owned(),
                code: Some(check.clone()),
                note: last_line(output),
            };
            (Some(word), label)
        }
        _ => (
            None,
            RowLabel {
                text: event.summary.clone(),
                ..RowLabel::default()
            },
        ),
    };
    let line = Line {
        id: ids::timeline_row(event.id),
        tint: None,
        label,
        extra,
        said: None,
        toggle: None,
    };
    let events = std::slice::from_ref(event);
    folded(view, ix, line, RowKind::Command, events, sheet, window, cx)
}

pub(super) fn error(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let line = Line {
        id: ids::timeline_row(event.id),
        tint: Some(cx.theme().danger),
        label: RowLabel {
            text: PROBLEM.to_owned(),
            code: None,
            note: None,
        },
        extra: None,
        said: Some(event.summary.clone()),
        toggle: None,
    };
    let events = std::slice::from_ref(event);
    folded(view, ix, line, RowKind::Tool, events, sheet, window, cx)
}
