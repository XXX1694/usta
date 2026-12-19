use gpui_kit::{App, Entity, KeyBinding, Window, actions};

use crate::cockpit::Cockpit;
use crate::{new_session, quit};

actions!(usta, [Quit, ToggleTerminal, NewSession]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-n", NewSession, None),
        KeyBinding::new("ctrl-`", ToggleTerminal, None),
    ]);
}

pub fn bind(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let handle = window.window_handle();
    let closing = cockpit.clone();
    window.on_window_should_close(cx, move |window, cx| quit::request(&closing, window, cx));
    let quitting = cockpit.clone();
    cx.on_action(move |_: &Quit, cx| {
        let cockpit = quitting.clone();
        cx.defer(move |cx| {
            let asked = handle.update(cx, |_, window, cx| {
                quit::request(&cockpit, window, cx);
            });
            if asked.is_err() {
                cx.quit();
            }
        });
    });
    let toggled = cockpit.clone();
    cx.on_action(move |_: &ToggleTerminal, cx| {
        let cockpit = toggled.clone();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    cockpit.update(cx, |cockpit, cx| cockpit.toggle_terminal(window, cx));
                })
                .ok();
        });
    });
    let starting = cockpit.clone();
    cx.on_action(move |_: &NewSession, cx| {
        let cockpit = starting.clone();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    new_session::open(&cockpit, None, window, cx);
                })
                .ok();
        });
    });
}
