use ade_core::Prefs;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Stateful};

use super::switch;
use crate::ids;
use crate::page::{self, Aside};
use crate::release::count::PAGE;
use crate::tokens::space;
use crate::words::Words as _;

pub(super) fn row(chosen: &Prefs, cx: &App) -> Stateful<Div> {
    let numbers = Button::new(ids::SETTINGS_HOW_MANY)
        .label(say::open_count::how_many())
        .word(cx.theme().muted_foreground, cx)
        .on_click(|_, _, cx| cx.open_url(PAGE));
    let counts = h_flex().gap(space::S2).child(numbers).child(switch(
        ids::SETTINGS_COUNT,
        say::open_count::count_me(),
        chosen.counts_me,
        |prefs, on| prefs.counts_me = on,
    ));
    let goes = Aside {
        regret: Some(say::open_count::what_goes().into()),
        told: None,
    };
    page::setting(say::open_count::count_me, goes, counts, cx)
}
