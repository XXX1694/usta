use std::sync::Arc;

use ade_core::{TaskSession, TraceEvent, TracePayload};
use ade_project::{Request, requests};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, SharedString, TestSupportExt, div};

use super::Panel;
use super::preview::{Stage, below_it, offer_to_run};
use super::run_control::RunControl;
use crate::detail::last_line;
use crate::folio::above;
use crate::ids;
use crate::status::{Tone, gate_word};
use crate::terminal::TerminalView;
use crate::terminals::RUN_TAB;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{dot, empty_state, mono};

const RECENT_REQUESTS: usize = 6;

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
        .px(space::S5)
        .py(space::S3)
        .gap(space::S1)
        .border_t_1()
        .border_color(cx.theme().border)
        .child(above(title, cx.theme().muted_foreground))
}

fn request_row(request: &Request, cx: &App) -> Div {
    let theme = cx.theme();
    let tone = match request.status {
        500.. => theme.danger,
        400..500 => theme.foreground,
        _ => theme.muted_foreground,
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
                    .type_body()
                    .child(SharedString::from(check.clone())),
            )
            .child(div().flex_none().type_meta().child(gate_word(*status)))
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
    let offer = || offer_to_run(control, panel, session.id, cx);
    let offer = runs_here.then(offer).flatten();
    let seen: Vec<Request> = run
        .as_ref()
        .and_then(|view| view.read(cx).screen_text())
        .map(|text| requests(&text))
        .unwrap_or_default();
    let recent = &seen[seen.len().saturating_sub(RECENT_REQUESTS)..];
    let stage = match run {
        Some(view) => div().size_full().child(view),
        None => match offer {
            Some(offer) => div().size_full().child(offer.body),
            None => idle(control, runs_here, cx),
        },
    };
    let ended = run_view(panel, session, cx)
        .filter(|run| run.read(cx).exit().is_some())
        .and_then(|_| panel.cockpit.read(cx).fault_of_the_app_in(session.id, cx))
        .map(|fault| below_it(ids::SERVER, fault, panel, cx));
    let body = v_flex()
        .size_full()
        .child(div().flex_1().min_h_0().child(stage))
        .children(ended)
        .when(!recent.is_empty(), |body| {
            body.child(
                block(say::panel::requests(), cx)
                    .id(ids::RUNTIME_REQUESTS)
                    .children(recent.iter().map(|request| request_row(request, cx)))
                    .test_support(),
            )
        })
        .when(!checks.is_empty(), |body| {
            body.child(
                block(say::panel::checks(), cx)
                    .id(ids::RUNTIME_CHECKS)
                    .children(checks.iter().filter_map(|event| check_row(event, cx)))
                    .test_support(),
            )
        })
        .into_any_element();
    Stage { body, runs_here }
}

fn idle(control: &RunControl, runs_here: bool, cx: &App) -> Div {
    let action = runs_here.then(|| control.button(cx));
    empty_state(say::panel::nothing_is_running(), action, cx)
}
