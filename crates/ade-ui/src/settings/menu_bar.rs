use ade_core::Prefs;
use ade_words as say;
use gpui_kit::App;

use super::line::Line;
use super::switch;
use crate::ids;
use crate::page::Aside;

pub(super) fn row(chosen: &Prefs, cx: &App) -> Line {
    let aside = Aside::told(say::settings::menu_bar_when());
    let control = switch(
        ids::SETTINGS_MENU_BAR,
        say::settings::menu_bar(),
        chosen.shows_a_sign_in_the_menu_bar(),
        |prefs, on| prefs.menu_bar = Some(on),
    );
    Line::setting(say::settings::menu_bar, aside, control, cx)
}
