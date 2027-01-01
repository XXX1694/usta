use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Window};

use super::chapters::Chapter;
use super::isle::Isle;
use super::line::Line;
use super::trusted;
use crate::cockpit::{Cockpit, Farewell};
use crate::dialogs::{Question, Weight, ask, ask_with_another_way};
use crate::ids;
use crate::page::Aside;
use crate::toasts::{self, Toast};
use crate::tokens::press;
use crate::widgets::Idle as _;
use crate::words::Words as _;

const NOTHING: &str = "nothing-to-take-out";

fn leaving_question(farewell: &Farewell) -> Question {
    let weight = match farewell.deletes_what_cannot_come_back() {
        true => Weight::Destructive,
        false => Weight::Usual,
    };
    Question {
        title: say::settings::take_out_of_projects(farewell.projects()).into(),
        note: farewell.told().into(),
        answer: say::settings::take_it_out(),
        weight,
    }
}

fn ask_to_leave(cockpit: Entity<Cockpit>, farewell: Farewell, window: &mut Window, cx: &mut App) {
    if farewell.projects() == 0 {
        let nothing = Toast::info(say::settings::nothing_to_take_out()).key(NOTHING);
        toasts::push(nothing, window, cx);
        return cockpit.update(cx, |cockpit, cx| cockpit.look_at_the_traces(cx));
    }
    let question = leaving_question(&farewell);
    let other = cockpit.clone();
    let leaves = move |_: &mut Window, cx: &mut App| {
        cockpit.update(cx, |cockpit, cx| cockpit.leave_the_projects(cx));
    };
    if !farewell.asks_about_a_line() {
        return ask(question, window, cx, leaves);
    }
    let with_the_line = say::settings::with_the_line();
    ask_with_another_way(question, with_the_line, window, cx, leaves, move |_, cx| {
        other.update(cx, |cockpit, cx| {
            cockpit.leave_the_projects_and_unmarked_lines(cx);
        });
    });
}

pub(super) fn projects(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> Isle {
    let count = cockpit.read(cx).projects_to_leave();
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
    let own_lines = Line::setting(
        say::settings::own_lines,
        Aside {
            regret: Some(say::settings::stay_out_after().into()),
            told: None,
        },
        leave,
        cx,
    );
    let rows = [own_lines]
        .into_iter()
        .chain(taken_out(cockpit, cx))
        .chain(trusted::rows(cockpit, window, cx));
    Isle::of(Chapter::Projects, rows)
}

fn taken_out(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Line> {
    let count = cockpit.read(cx).projects_taken_out();
    if count == 0 {
        return None;
    }
    let target = cockpit.clone();
    let again = Button::new(ids::SETTINGS_INSTALL_AGAIN)
        .label(say::trouble::install_hooks())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(move |_, _, cx| {
            target.update(cx, |cockpit, cx| cockpit.install_where_taken_out(cx));
        });
    let aside = Aside {
        regret: Some(say::settings::writes_nothing_there(count).into()),
        told: None,
    };
    Some(Line::setting(say::settings::taken_out, aside, again, cx))
}
