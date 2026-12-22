use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{EventId, GateStatus, RowKind, RowLabel, ToolRow, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, ElementId, Hsla, Role, SharedString, TestSupportExt, Window, div,
    relative,
};

use super::SessionView;
use super::walk::opens;
use crate::code::{code_block, lang_of};
use crate::detail::{event_detail, last_line};
use crate::fill;
use crate::ids;
use crate::marks::tool_icon;
use crate::status::{Tone, gate_word};
use crate::theme::layout;
use crate::tokens::{Type, inner_ring, radius, size, space, width};
use crate::widgets::{ROW_GROUP, diff_stat, glyph, inline_icon, mono, row_icon};

const CHECK: &str = "Check";

pub(super) struct Toggle {
    pub key: EventId,
    pub ix: usize,
    pub open: bool,
    pub ringed: bool,
}

pub(super) struct Line {
    pub id: ElementId,
    pub icon: IconName,
    pub tint: Option<Hsla>,
    pub label: RowLabel,
    pub extra: Option<AnyElement>,
    pub toggle: Option<Toggle>,
}

fn spoken(label: &RowLabel) -> SharedString {
    let parts = [Some(&label.text), label.code.as_ref(), label.note.as_ref()];
    let parts: Vec<&str> = parts.into_iter().flatten().map(String::as_str).collect();
    parts.join(" ").into()
}

pub(super) fn line(line: Line, cx: &Context<SessionView>) -> AnyElement {
    let theme = cx.theme();
    let hover = fill::hover(cx);
    let ring = theme.ring;
    let Line {
        id,
        icon,
        tint,
        label,
        extra,
        toggle,
    } = line;
    let coded = label.code.is_some();
    let name = spoken(&label);
    h_flex()
        .id(id)
        .h(size::ROW_SM)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .text_color(theme.muted_foreground)
        .group(ROW_GROUP)
        .child(match tint {
            Some(tint) => row_icon(icon).text_color(tint).into_any_element(),
            None => glyph(icon, size::ICON, false, cx).into_any_element(),
        })
        .child(
            div()
                .min_w_0()
                .when(coded, |name| name.flex_none().max_w(width::NAME))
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
                .when(coded, |said| {
                    said.flex_none().max_w(relative(layout::NOTE_SHARE))
                })
                .truncate()
                .child(SharedString::from(format!("· {note}")))
        }))
        .when_some(toggle, |row, toggle| {
            let Toggle {
                key,
                ix,
                open,
                ringed,
            } = toggle;
            row.cursor_pointer()
                .role(Role::Button)
                .aria_label(name)
                .aria_expanded(open)
                .hover(move |style| style.bg(hover))
                .when(ringed, |row| row.shadow(inner_ring(ring)))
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

fn folded(
    view: &SessionView,
    ix: usize,
    row: Line,
    kind: RowKind,
    events: &[Arc<TraceEvent>],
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
                .child(line(row, cx))
                .children(view.sighted(key)),
        )
        .when(expandable && reveal.shown(), |body| {
            body.child(reveal.wrap(detail(key, kind, events, merged, cx)))
        })
        .into_any_element()
}

pub(super) fn tools(
    view: &SessionView,
    ix: usize,
    row: &ToolRow,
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
                extra.child(diff_stat(added, removed, true, cx))
            })
            .when(failures > 0 && !alone, |extra| {
                extra.child(
                    div()
                        .text_color(danger)
                        .child(SharedString::from(format!("{failures} failed"))),
                )
            })
            .into_any_element()
    });
    let line = Line {
        id: ids::timeline_row(row.key()),
        icon: tool_icon(row.kind()),
        tint: (alone && failures > 0).then_some(danger),
        label: row.label(),
        extra,
        toggle: None,
    };
    folded(view, ix, line, row.kind(), row.events(), window, cx)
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
        .pl(size::ICON + space::S2)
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

fn checked(status: GateStatus, cx: &App) -> (IconName, Option<Hsla>) {
    match status {
        GateStatus::Passed => (IconName::ShieldCheck, Some(Tone::from(status).color(cx))),
        GateStatus::Failed => (IconName::ShieldX, Some(Tone::from(status).color(cx))),
        GateStatus::NotRun | GateStatus::Running => (IconName::Shield, None),
    }
}

pub(super) fn check(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let (icon, tint, label) = match &event.payload {
        TracePayload::Gate {
            check,
            status,
            output,
            ..
        } => {
            let (icon, tint) = checked(*status, cx);
            let word = gate_word(*status);
            let label = RowLabel {
                text: CHECK.to_owned(),
                code: Some(check.clone()),
                note: Some(match last_line(output) {
                    Some(last) => format!("{word} · {last}"),
                    None => word.to_owned(),
                }),
            };
            (icon, tint, label)
        }
        _ => (
            IconName::Shield,
            None,
            RowLabel {
                text: event.summary.clone(),
                ..RowLabel::default()
            },
        ),
    };
    let line = Line {
        id: ids::timeline_row(event.id),
        icon,
        tint,
        label,
        extra: None,
        toggle: None,
    };
    let events = std::slice::from_ref(event);
    folded(view, ix, line, RowKind::Command, events, window, cx)
}

pub(super) fn error(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let line = Line {
        id: ids::timeline_row(event.id),
        icon: IconName::CircleX,
        tint: Some(cx.theme().danger),
        label: RowLabel {
            text: event.summary.clone(),
            ..RowLabel::default()
        },
        extra: None,
        toggle: None,
    };
    let events = std::slice::from_ref(event);
    folded(view, ix, line, RowKind::Tool, events, window, cx)
}
