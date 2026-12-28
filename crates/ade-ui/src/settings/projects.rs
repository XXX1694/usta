use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, Window};

use super::trusted;
use crate::cockpit::{Cockpit, Farewell};
use crate::dialogs::{Question, Weight, ask};
use crate::ids;
use crate::page::{self, Aside, Leaf};
use crate::toasts::{self, Toast};
use crate::tokens::press;
use crate::widgets::Idle as _;
use crate::words::Words as _;

const NOTHING: &str = "nothing-to-take-out";

fn leaving_question(farewell: Farewell) -> Question {
    Question {
        title: say::settings::take_out_of_projects(farewell.projects()).into(),
        note: farewell.told().into(),
        answer: say::settings::take_it_out(),
        weight: Weight::Usual,
    }
}

fn ask_to_leave(cockpit: Entity<Cockpit>, farewell: Farewell, window: &mut Window, cx: &mut App) {
    let leaves =
        move |cx: &mut App| cockpit.update(cx, |cockpit, cx| cockpit.leave_the_projects(cx));
    if farewell.projects() == 0 {
        let nothing = Toast::info(say::settings::nothing_to_take_out()).key(NOTHING);
        toasts::push(nothing, window, cx);
        return leaves(cx);
    }
    ask(leaving_question(farewell), window, cx, move |_, cx| {
        leaves(cx)
    });
}

pub(super) fn projects(
    leaf: Leaf,
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let count = cockpit.read(cx).projects_with_hooks();
    let target = cockpit.clone();
    let leave = Button::new(ids::SETTINGS_LEAVE)
        .label(if count == 0 {
            say::settings::nowhere()
        } else {
            say::settings::remove()
        })
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .idle(cx, count == 0)
        .on_click(move |_, window, cx| {
            let cockpit = target.clone();
            let looked = cockpit.read(cx).what_leaving_does(cx);
            let asks = window.spawn(cx, async move |cx| {
                let farewell = looked.await;
                cx.update(|window, cx| ask_to_leave(cockpit, farewell, window, cx))
                    .ok();
            });
            asks.detach();
        });
    let own_lines = page::setting(
        say::settings::own_lines,
        Aside {
            regret: Some(say::settings::written_again().into()),
            told: None,
        },
        leave,
        cx,
    );
    let rows = [own_lines]
        .into_iter()
        .chain(trusted::rows(cockpit, window, cx));
    page::section(leaf, say::settings::projects(), rows, cx)
}
