use std::path::PathBuf;

use ade_words as say;
use gpui_kit::{App, AppContext as _, Entity, Window};

use super::asks::{ask_about, restart};
use super::known::{is_shown, newer, shown_release};
use super::told::Act;
use super::update::update;
use super::{Heard, window};
use crate::cockpit::Cockpit;
use crate::fault::Pane;
use crate::toasts::{self, Toast};

const OPENER: &str = "/usr/bin/open";
const KEY: &str = "look-for-updates";

pub(crate) fn perform(act: &Act, cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let own = update(cx);
    match act {
        Act::Update | Act::Download | Act::Retry => own.update(cx, |own, cx| own.begin(cx)),
        Act::Cancel => own.update(cx, |own, cx| own.cancel(cx)),
        Act::Restart => restart(cockpit, window, cx),
        Act::Now => ask_about(cockpit, window, cx),
        Act::Show(folder) => cx.reveal_path(folder),
        Act::Open(image) => open(image.clone(), cx),
        Act::Allow => cx.open_url(Pane::Apps.address()),
        Act::Details => window::open(cockpit, window, cx),
    }
}

fn open(image: PathBuf, cx: &mut App) {
    let opened = cx.background_spawn(async move {
        if !ade_release::is_whole(&image) {
            return false;
        }
        let mut opener = std::process::Command::new(OPENER);
        opener.arg(&image);
        if ade_core::output_of(ade_core::takes_nothing_along(&mut opener)).is_err() {
            tracing::warn!(kind = "open", "the update did not come");
        }
        true
    });
    let own = update(cx);
    cx.spawn(async move |cx| {
        if !opened.await {
            own.update(cx, |own, cx| own.is_spoiled(cx));
        }
    })
    .detach();
}

pub(crate) fn look_now(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let own = update(cx);
    if !own.read(cx).is_watching() {
        let toast = Toast::info(say::update::looks_off()).key(KEY);
        toasts::push(toast, window, cx);
        return;
    }
    if is_shown(cx) {
        window::open(cockpit, window, cx);
        return;
    }
    if shows_what_comes(window, cx) {
        return;
    }
    let asked = own.update(cx, |own, cx| own.ask(cx));
    let cockpit = cockpit.clone();
    window
        .spawn(cx, async move |cx| {
            let heard = asked.await;
            cx.update(|window, cx| {
                if shows_what_comes(window, cx) {
                    return;
                }
                if newer(cx).is_some() {
                    window::open(&cockpit, window, cx);
                    return;
                }
                let told = match heard {
                    Heard::Answer(_) => {
                        let own = update(cx);
                        let here = own.read(cx).here().map(ade_release::Release::name);
                        say::update::newest(here.unwrap_or_default())
                    }
                    Heard::Refused | Heard::Nobody => say::update::nobody_answered().to_owned(),
                };
                toasts::push(Toast::info(told).key(KEY), window, cx);
            })
            .ok();
        })
        .detach();
}

fn shows_what_comes(window: &mut Window, cx: &mut App) -> bool {
    let own = update(cx);
    let has_come_to_light = own.update(cx, |own, cx| own.comes_to_light(cx));
    let there = shown_release(cx).filter(|_| has_come_to_light);
    if let (Some(there), Some(here)) = (&there, own.read(cx).here()) {
        let told = say::update::is_downloading(there.name_over(here));
        toasts::push(Toast::info(told).key(KEY), window, cx);
    }
    there.is_some()
}
