use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity};

use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::ids;
use crate::page::{self, Aside, Leaf};
use crate::tokens::press;
use crate::widgets::Idle as _;
use crate::words::Words as _;

pub(super) fn projects(leaf: Leaf, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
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
            let question = Question {
                title: say::settings::take_out_of_projects(count).into(),
                note: say::settings::leaves().into(),
                answer: say::settings::take_it_out(),
                weight: Weight::Usual,
            };
            ask(question, window, cx, move |_, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.leave_the_projects(cx));
            });
        });
    page::section(
        leaf,
        say::settings::projects(),
        [page::setting(
            say::settings::own_lines,
            Aside {
                regret: Some(say::settings::chats_need_them().into()),
                told: None,
            },
            leave,
            cx,
        )],
        cx,
    )
}
