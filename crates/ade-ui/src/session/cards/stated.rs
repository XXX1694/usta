use ade_core::wish::Consequence;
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
