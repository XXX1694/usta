use ade_core::{LID_GUARDS, LidGuard, Prefs};
use ade_words as say;
use gpui_kit::{App, Div, Stateful};

use super::switch;
use crate::ids;
use crate::page::{self, Aside};

fn gives_back(guard: LidGuard) -> &'static str {
    match guard {
        LidGuard::Display => say::settings::lid_back_with_a_display(),
        LidGuard::Power => say::settings::lid_back_on_battery(),
        LidGuard::Heat => say::settings::lid_back_when_hot(),
    }
}

pub fn what_the_lid_does() -> String {
    let guards = LID_GUARDS.into_iter().map(gives_back);
    let all: Vec<&str> = guards.chain([say::settings::lid_back_at_rest()]).collect();
    say::settings::lid_closed_does(all.join(", "))
}

pub(super) fn row(chosen: &Prefs, cx: &App) -> Stateful<Div> {
    let aside = Aside {
        regret: Some(what_the_lid_does().into()),
        told: Some(say::settings::lid_closed_told().into()),
    };
    let control = switch(
        ids::SETTINGS_LID_CLOSED,
        say::settings::lid_closed(),
        chosen.lid_closed,
        |prefs, on| prefs.lid_closed = on,
    );
    page::setting(say::settings::lid_closed, aside, control, cx)
}
