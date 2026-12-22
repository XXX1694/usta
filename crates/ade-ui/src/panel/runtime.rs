use std::sync::Arc;

use ade_core::{TaskSession, TraceEvent, TracePayload};
use ade_project::{Request, requests};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, SharedString, TestSupportExt, div};

use super::Panel;
use super::preview::Stage;
use super::run_control::RunControl;
use crate::detail::last_line;
use crate::ids;
use crate::status::{Tone, gate_word};
use crate::terminal::TerminalView;
use crate::terminals::RUN_TAB;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{dot, empty_state, mono, section_label};

const RECENT_REQUESTS: usize = 6;
const NOT_RUNNING: &str = "Nothing is running";
const NOT_RUNNING_NOTE: &str = "The dev command starts the app and shows its output here.";

pub(super) fn run_view(
    panel: &Panel,
    session: &TaskSession,
    cx: &App,
) -> Option<Entity<TerminalView>> {
    let terminals = panel.cockpit.read(cx).terminals().read(cx);
    terminals
        .named(session.id, RUN_TAB)
        .map(|tab| tab.view.clone())
}

fn block(title: &'static str, cx: &App) -> Div {
    v_flex()
        .flex_none()
        .px(space::S3)
        .py(space::S2)
        .gap(space::S1)
        .border_t_1()
        .border_color(cx.theme().border)
        .child(section_label(title, cx))
}

fn status_tone(status: u16) -> Tone {
    match status {
        500.. => Tone::Critical,
        400..500 => Tone::Caution,
        _ => Tone::Neutral,
    }
}

fn request_row(request: &Request, cx: &App) -> Div {
    let theme = cx.theme();
    let tone = match status_tone(request.status) {
        Tone::Neutral => theme.muted_foreground,
        other => other.color(cx),
    };
    h_flex()
        .h(size::ROW_SM)
        .gap(space::S2)
        .child(
            mono(request.method.clone(), cx)
                .w(width::TAG)
                .flex_none()
                .text_color(theme.muted_foreground),
        )
        .child(mono(request.path.clone(), cx).flex_1().min_w_0().truncate())
        .child(
            mono(request.status.to_string(), cx)
                .flex_none()
                .text_color(tone),
        )
        .children(request.took.clone().map(|took| {
            mono(took, cx)
                .w(width::FIGURE)
                .flex_none()
                .text_right()
                .text_color(theme.muted_foreground)
        }))
}

fn check_row(event: &TraceEvent, cx: &App) -> Option<Div> {
    let TracePayload::Gate {
        check,
        status,
        output,
        ..
    } = &event.payload
    else {
        return None;
    };
    let theme = cx.theme();
    Some(
        h_flex()
            .h(size::ROW_SM)
            .gap(space::S2)
            .child(dot(Tone::from(*status).color(cx)))
            .child(
                div()
                    .flex_none()
                    .font_medium()
                    .child(SharedString::from(check.clone())),
            )
            .child(div().flex_none().child(gate_word(*status)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(last_line(output).unwrap_or_default())),
            ),
    )
}

pub(super) fn runtime(
    panel: &Panel,
    session: &TaskSession,
    checks: &[Arc<TraceEvent>],
    control: &RunControl,
    cx: &Context<Panel>,
) -> Stage {
    let run = run_view(panel, session, cx);
    let runs_here = run.is_none() && !control.is_running();
    let seen: Vec<Request> = run
        .as_ref()
        .and_then(|view| view.read(cx).screen_text())
        .map(|text| requests(&text))
        .unwrap_or_default();
    let recent = &seen[seen.len().saturating_sub(RECENT_REQUESTS)..];
    let stage = match run {
        Some(view) => div().size_full().child(view),
        None => idle(control, runs_here, cx),
    };
    let body = v_flex()
        .size_full()
        .child(div().flex_1().min_h_0().child(stage))
        .when(!recent.is_empty(), |body| {
            body.child(
                block("Recent requests", cx)
                    .id(ids::RUNTIME_REQUESTS)
                    .children(recent.iter().map(|request| request_row(request, cx)))
                    .test_support(),
            )
        })
        .when(!checks.is_empty(), |body| {
            body.child(
                block("Checks", cx)
                    .id(ids::RUNTIME_CHECKS)
                    .children(checks.iter().filter_map(|event| check_row(event, cx)))
                    .test_support(),
            )
        })
        .into_any_element();
    Stage { body, runs_here }
}

fn idle(control: &RunControl, runs_here: bool, cx: &App) -> Div {
    let note = match control.command() {
        Some(command) => format!("Run starts {command} and shows its output here."),
        None => NOT_RUNNING_NOTE.to_owned(),
    };
    let action = runs_here.then(|| control.button(cx));
    empty_state(NOT_RUNNING, Some(note.into()), action, cx)
}
