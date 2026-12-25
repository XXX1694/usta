use ade_core::Prefs;
use ade_words as say;
use gpui_kit::{App, Div};

use super::stepper::Stepper;
use crate::page::{self, Aside, Leaf};

pub(super) fn look(leaf: Leaf, chosen: &Prefs, cx: &App) -> Div {
    page::section(
        leaf,
        say::settings::look(),
        [page::setting(
            say::settings::text_size,
            Aside::told(say::settings::text_grows()),
            Stepper::of_the_text(chosen.text_size).drawn(cx),
            cx,
        )],
        cx,
    )
}
