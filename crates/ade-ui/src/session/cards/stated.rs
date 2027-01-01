use ade_core::Asked;
use ade_core::deeds::SHELL_TOOL;
use ade_core::guard::foreign::Touch;
use ade_core::wish::{Abroad, Consequence, Fetched, fetched};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, FontWeight, HighlightStyle, SharedString, StyledText, div};

use super::face::beneath;
use crate::tokens::Type;

pub(super) fn consequence(what: Consequence, cx: &App) -> Div {
    let told = what.said();
    if what.is_quiet() {
        return beneath(told, cx);
    }
    stated(told)
}

pub(super) fn on_a_server(abroad: &Abroad, cx: &App) -> impl IntoElement + use<> {
    let said = SharedString::from(abroad.said());
    let drawn = match (abroad.touch(), abroad.looks_like_ours()) {
        (Touch::Reads, false) => beneath(said.clone(), cx),
        _ => stated(said.clone()),
    };
    drawn.test_text(said)
}

pub(super) fn stated(told: impl Into<SharedString>) -> Div {
    let told: SharedString = told.into();
    let first = told.find(". ").map_or(told.len(), |at| at + 1);
    let strong = HighlightStyle {
        font_weight: Some(FontWeight::MEDIUM),
        ..HighlightStyle::default()
    };
    let text = StyledText::new(told).with_highlights([(0..first, strong)]);
    div().w_full().type_body().child(text)
}

const MOST_NAMED: usize = 3;

pub(super) fn why_fetched(tool: &str, asked: Option<&Asked>, detail: &str) -> Option<String> {
    if tool != SHELL_TOOL || asked.is_some_and(|asked| asked.hidden > 0) {
        return None;
    }
    let command = asked.map_or(detail, Asked::shown);
    let what = match fetched(command)? {
        Fetched::IntoProject(names) => say::wish::fetches_into_project(listed(&names)),
        Fetched::OntoMac(names) => say::wish::installs_onto_the_mac(listed(&names)),
        Fetched::ForPython(names) => say::wish::fetches_for_python(listed(&names)),
        Fetched::Listed => say::wish::fetches_what_is_listed().to_owned(),
        Fetched::RunOnce(name) => say::wish::runs_a_fetched(name),
    };
    Some(format!("{what} {}", say::wish::you_may_refuse()))
}

fn listed(names: &[String]) -> String {
    let shown = &names[..names.len().min(MOST_NAMED)];
    let shown = shown.join(", ");
    match names.len().saturating_sub(MOST_NAMED) {
        0 => shown,
        more => say::wish::and_so_many_more(shown, more),
    }
}
