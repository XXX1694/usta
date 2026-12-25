use ade_core::{Evidence, Proof, ProvenCheck, SeenOnDevice, Tone};
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, div};

use crate::fill;
use crate::tokens::{Type, size, space};
use crate::widgets::{inline_icon, mono, section_label};

pub(crate) fn sign(tone: Tone, cx: &App) -> Div {
    let theme = cx.theme();
    let (icon, ink) = match tone {
        Tone::Proven => (IconName::Check, theme.success),
        Tone::Open => (IconName::Square, fill::idle(cx)),
        Tone::Unable => (IconName::Minus, fill::idle(cx)),
        Tone::Failed => (IconName::X, theme.danger),
    };
    h_flex()
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(inline_icon(icon).text_color(ink))
}

pub(crate) fn note(evidence: Evidence, cx: &App) -> Div {
    let line = SharedString::from(evidence.line);
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().foreground)
        .child(sign(evidence.tone, cx))
        .child(div().flex_1().min_w_0().child(line))
}

fn hour(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local).format("%H:%M").to_string()
}

fn row(tone: Tone, name: Option<String>, what: &str, at: DateTime<Utc>, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let what = ade_core::asked::revealed(what).into_owned();
    h_flex()
        .w_full()
        .min_h(size::ROW)
        .gap(space::S2)
        .type_meta()
        .child(sign(tone, cx))
        .children(name.map(|name| div().flex_none().child(SharedString::from(name))))
        .child(
            mono(what, cx)
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(quiet),
        )
        .child(
            div()
                .flex_none()
                .text_color(fill::idle(cx))
                .child(SharedString::from(hour(at))),
        )
}

fn check(check: &ProvenCheck, cx: &App) -> Div {
    row(
        check.tone(),
        Some(check.said()),
        &check.command,
        check.at,
        cx,
    )
}

fn seen(seen: &SeenOnDevice, cx: &App) -> Div {
    row(seen.tone(), None, &seen.what, seen.at, cx)
}

fn part(title: &'static str, rows: Vec<Div>, cx: &App) -> Option<Div> {
    (!rows.is_empty()).then(|| {
        let title = section_label(title, cx);
        v_flex().w_full().child(title).children(rows)
    })
}

pub(crate) fn parts(proof: &Proof, cx: &App) -> Vec<Div> {
    let checks = proof.checks.iter().map(|it| check(it, cx)).collect();
    let ran = proof.ran.iter().map(|it| check(it, cx)).collect();
    let looked = proof.seen.iter().map(|it| seen(it, cx)).collect();
    let parts = [
        part(say::proof::project_checks(), checks, cx),
        part(say::proof::agent_ran(), ran, cx),
        part(say::proof::seen_there(), looked, cx),
    ];
    parts.into_iter().flatten().collect()
}
