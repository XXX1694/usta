use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{EventId, GateStatus, RowKind, RowLabel, ToolRow, TraceEvent, TracePayload};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Hsla, SharedString, TestSupportExt, Window, div};

use super::SessionView;
use super::back;
use super::board_line;
use super::entry::{Line, Said, Toggle, line};
use super::figure;
use super::paths::lead;
use super::rule;
use super::sheet::Sheet;
use super::walk::opens;
use crate::cockpit::Cockpit;
use crate::code::{code_block, lang_of, output_block};
use crate::detail::{event_detail, first_trouble};
use crate::emblem::deed_icon;
use crate::ids;
use crate::status::{gate_sign, gate_told, gate_word};
use crate::theme::layout;
use crate::tokens::{Type, space};
use crate::widgets::{diff_stat, mono};

const WHO_SENT_IT: &str = "Usta";

fn folded(
    view: &SessionView,
    ix: usize,
    row: Line,
    (kind, events): (RowKind, &[Arc<TraceEvent>]),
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
        .child(SharedString::from(say::session::failed_count(count)))
        .into_any_element()
}

fn said_by_the_sign(kind: RowKind, label: RowLabel) -> (String, RowLabel) {
    let named = match kind {
        RowKind::Read | RowKind::Edit | RowKind::Command | RowKind::Search | RowKind::Git => {
            return without_its_verb(label);
        }
        RowKind::Subagent => say::session::subagent(),
        RowKind::Device => say::session::device(),
        RowKind::Board => say::session::device_board(),
        RowKind::Redrawn => say::session::drawing(),
        RowKind::Letter => say::session::message(),
        RowKind::Return => say::back::returned(),
        RowKind::Rule => say::rule::text_of_the_rule(),
        RowKind::Tool => say::session::tool(),
        RowKind::Work => say::session::work(),
    };
    (named.to_owned(), label)
}

fn without_its_verb(label: RowLabel) -> (String, RowLabel) {
    let whole = label.text.as_str();
    let counts = whole.starts_with(|first: char| first.is_ascii_digit());
    let (verb, rest) = match label.code {
        Some(_) => (whole, ""),
        None if !say::tongue().says_the_verb_last() => whole.split_once(' ').unwrap_or((whole, "")),
        None if counts => whole
            .rsplit_once(' ')
            .map_or((whole, ""), |(rest, verb)| (verb, rest)),
        None => (whole, ""),
    };
    let (verb, text) = (say::capital(&verb), rest.to_owned());
    (verb, RowLabel { text, ..label })
}

fn to_whom(label: RowLabel, events: &[Arc<TraceEvent>], cockpit: &Cockpit) -> RowLabel {
    let sent = events.last().map(|event| &event.payload);
    let Some(TracePayload::Letter {
        to,
        member: Some(member),
        ..
    }) = sent
    else {
        return label;
    };
    let verb = label.text.strip_suffix(to.as_str());
    let Some((verb, name)) = verb.zip(cockpit.short_name_of(*member)) else {
        return label;
    };
    RowLabel {
        text: format!("{verb}{name}"),
        ..label
    }
}

pub(super) fn tools(
    view: &SessionView,
    ix: usize,
    row: &ToolRow,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    match row.kind() {
        RowKind::Board => return board_line::board(view, row, sheet, window, cx),
        RowKind::Redrawn => return figure::changed(view, row, sheet, window, cx),
        RowKind::Return => return back::row(view, row, sheet, window, cx),
        RowKind::Rule => return rule::offered(view, row.key(), sheet, window, cx),
        _ => {}
    }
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
    let (kind, events) = (row.kind(), row.events());
    let own = to_whom(row.label(), events, view.cockpit.read(cx));
    let (named, label) = said_by_the_sign(kind, own);
    let line = Line {
        id: ids::timeline_row(row.key()),
        key: row.key(),
        icon: deed_icon(kind, events),
        named,
        at_work: sheet == Sheet::Inner && events.last().is_some_and(|event| event.is_running()),
        tint: (alone && failures > 0).then_some(danger),
        label,
        extra,
        said: None,
        toggle: None,
    };
    folded(view, ix, line, (kind, events), sheet, window, cx)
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
                    block.child(match &event.payload {
                        TracePayload::Command { .. } | TracePayload::Gate { .. } => {
                            output_block(&lines, |at, line| lead(event.id, at, line, cx), cx)
                        }
                        _ => code_block(&lines, lang_of(event), cx),
                    })
                })
        }))
        .test_support()
        .into_any_element()
}

type Told = (Option<Said>, Option<AnyElement>, RowLabel);

fn told_of_a_check(check: &str, status: GateStatus, output: &str, cx: &App) -> Told {
    let Some(told) = gate_told(check, status) else {
        let word = div()
            .flex_none()
            .child(gate_word(status))
            .into_any_element();
        let label = RowLabel {
            code: Some(check.to_owned()),
            ..RowLabel::default()
        };
        return (None, Some(word), label);
    };
    let failed = status == GateStatus::Failed;
    let ink = match failed {
        true => cx.theme().foreground,
        false => cx.theme().muted_foreground,
    };
    let label = RowLabel {
        note: failed.then(|| first_trouble(output)).flatten(),
        ..RowLabel::default()
    };
    (Some(Said { words: told, ink }), None, label)
}

pub(super) fn check(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    sheet: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let (icon, tint) = match &event.payload {
        TracePayload::Gate { status, .. } => gate_sign(*status, cx),
        _ => (IconName::CircleDashed, None),
    };
    let (said, extra, label) = match &event.payload {
        TracePayload::Gate {
            check,
            status,
            output,
            ..
        } => told_of_a_check(check, *status, output, cx),
        _ => {
            let text = event.said();
            let label = RowLabel {
                text,
                ..RowLabel::default()
            };
            (None, None, label)
        }
    };
    let line = Line {
        id: ids::timeline_row(event.id),
        key: event.id,
        icon,
        named: say::session::check().to_owned(),
        at_work: false,
        tint,
        label,
        extra,
        said,
        toggle: None,
    };
    let events = std::slice::from_ref(event);
    folded(
        view,
        ix,
        line,
        (RowKind::Command, events),
        sheet,
        window,
        cx,
    )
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
        key: event.id,
        icon: IconName::TriangleAlert,
        named: say::session::error().to_owned(),
        at_work: false,
        tint: Some(cx.theme().danger),
        label: RowLabel::default(),
        extra: None,
        said: Some(Said {
            words: event.said(),
            ink: cx.theme().foreground,
        }),
        toggle: None,
    };
    let events = std::slice::from_ref(event);
    folded(view, ix, line, (RowKind::Tool, events), sheet, window, cx)
}

pub(super) fn went_on(
    view: &SessionView,
    ix: usize,
    event: &Arc<TraceEvent>,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let line = Line {
        id: ids::timeline_row(event.id),
        key: event.id,
        icon: IconName::Play,
        named: WHO_SENT_IT.to_owned(),
        at_work: false,
        tint: None,
        label: RowLabel::default(),
        extra: None,
        said: Some(Said {
            words: say::session::went_on().to_owned(),
            ink: cx.theme().muted_foreground,
        }),
        toggle: None,
    };
    let told = (RowKind::Tool, std::slice::from_ref(event));
    folded(view, ix, line, told, view.sheet(), window, cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_takes_the_verb_and_leaves_the_facts() {
        let label = |text: &str| RowLabel {
            text: text.to_owned(),
            ..RowLabel::default()
        };
        let told = |kind, text: &str| {
            let (named, label) = said_by_the_sign(kind, label(text));
            (named, label.text)
        };
        let pair = |named: &str, text: &str| (named.to_owned(), text.to_owned());
        assert_eq!(told(RowKind::Read, "Reading"), pair("Reading", ""));
        assert_eq!(told(RowKind::Read, "Read 3 files"), pair("Read", "3 files"));
        assert_eq!(told(RowKind::Tool, "WebFetch"), pair("Tool", "WebFetch"));
        assert_eq!(
            told(RowKind::Work, "Edited 2 files, ran 1 command"),
            pair("Work", "Edited 2 files, ran 1 command")
        );
    }

    #[test]
    fn a_verb_of_two_words_goes_whole_and_one_at_the_end_too() {
        let _here = say::here(say::Tongue::Kazakh);
        let reads = RowLabel {
            text: say::labels::reading().to_owned(),
            code: Some("split.rs".to_owned()),
            note: None,
        };
        let (named, label) = said_by_the_sign(RowKind::Read, reads);
        assert_eq!((named.as_str(), label.text.as_str()), ("Оқып жатыр", ""));
        let read = RowLabel {
            text: say::labels::read_files(3),
            ..RowLabel::default()
        };
        let (named, label) = said_by_the_sign(RowKind::Read, read);
        assert_eq!((named.as_str(), label.text.as_str()), ("Оқыды", "3 файл"));
    }
}
