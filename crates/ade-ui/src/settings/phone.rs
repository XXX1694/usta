use ade_core::{PhoneAsks, Prefs};
use ade_words as say;
use gpui_kit::{App, Div, Stateful};

use super::switch;
use crate::closed::Part;
use crate::ids;
use crate::page::{self, Aside};

pub(super) fn rows(chosen: &Prefs, cx: &App) -> Vec<Stateful<Div>> {
    if !Part::Phone.is_open() {
        return Vec::new();
    }
    let asks = switch(
        ids::SETTINGS_PHONE_ASKS,
        say::phone::questions(),
        chosen.phone_asks == PhoneAsks::Shown,
        |prefs, on| {
            prefs.phone_asks = match on {
                true => PhoneAsks::Shown,
                false => PhoneAsks::Held,
            };
        },
    );
    let night = switch(
        ids::SETTINGS_QUEUE_PHONE,
        say::phone::night(),
        chosen.queue_phone,
        |prefs, on| prefs.queue_phone = on,
    );
    let told = Aside::told(say::phone::questions_told());
    let what_goes = Aside {
        regret: Some(say::phone::what_it_sees().into()),
        told: None,
    };
    vec![
        page::setting(say::phone::night, what_goes, night, cx),
        page::setting(say::phone::questions, told, asks, cx),
    ]
}
