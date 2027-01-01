use ade_core::week::{Answer, Times, Week, WeekAsk};
use ade_core::{Prefs, time};
use ade_words as say;
use chrono::Local;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClipboardItem, Context, Div, ElementId, Entity, SharedString, Stateful, Task,
    TestSupportExt, Window, div,
};

use super::chapters::Chapter;
use super::isle::Isle;
use super::line::{Line, named_in_words};
use super::switch;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::page::Aside;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, space, width};
use crate::week::{self, AnswerTold, WeekTold};
use crate::words::Words as _;

const COPIED_KEY: &str = "week-copied";

#[derive(Default)]
struct Read {
    opened: Vec<Times>,
    answers: Vec<Answer>,
}

enum Known {
    Reading,
    Read(Read),
    Failed,
}

struct Kept {
    known: Known,
    _asked: Task<()>,
    _forgetting: Task<()>,
}

impl Kept {
    fn of(cockpit: &Entity<Cockpit>, cx: &mut Context<Self>) -> Self {
        let store = cockpit.read(cx).store();
        let read = cx.background_spawn(async move {
            let Some(store) = store else {
                return Known::Read(Read::default());
            };
            match (store.opened_by_week(), store.answers_of_the_weeks()) {
                (Ok(opened), Ok(answers)) => Known::Read(Read { opened, answers }),
                (Err(error), _) | (_, Err(error)) => {
                    tracing::warn!(%error, "what the week holds is not known");
                    Known::Failed
                }
            }
        });
        Self {
            known: Known::Reading,
            _asked: cx.spawn(async move |this, cx| {
                let known = read.await;
                this.update(cx, |this, cx| {
                    this.known = known;
                    cx.notify();
                })
                .ok();
            }),
            _forgetting: Task::ready(()),
        }
    }

    fn forgets(&mut self, cockpit: &Entity<Cockpit>, cx: &mut Context<Self>) {
        let forgotten = week::kept(WeekAsk::ForgetOpened, cockpit.read(cx).pen(), cx);
        self._forgetting = cx.spawn(async move |this, cx| {
            if !forgotten.await {
                return;
            }
            this.update(cx, |this, cx| {
                if let Known::Read(read) = &mut this.known {
                    read.opened.clear();
                }
                cx.notify();
            })
            .ok();
        });
    }
}

fn copies(
    id: &'static str,
    label: &'static str,
    text: String,
    copied: &'static str,
    cx: &App,
) -> Div {
    let copy = Button::new(id)
        .label(label)
        .word(cx.theme().foreground, cx)
        .on_click(move |_, window, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            toasts::push(Toast::info(copied).key(COPIED_KEY), window, cx);
        });
    h_flex().w_full().justify_end().child(copy)
}

fn row(id: ElementId, name: &str, told: &str, cx: &App) -> Stateful<Div> {
    let name = div()
        .flex_none()
        .w(width::FIELD)
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(name.to_owned()));
    let told = div()
        .flex_1()
        .min_w_0()
        .child(SharedString::from(told.to_owned()));
    h_flex()
        .id(id)
        .w_full()
        .items_start()
        .gap(space::S4)
        .py(space::S1)
        .type_body()
        .child(name)
        .child(told)
}

fn counts(chosen: &Prefs, forgets: Option<Button>, cx: &App) -> Line {
    let counts = h_flex().gap(space::S2).children(forgets).child(switch(
        ids::SETTINGS_COUNTS_OPENED,
        say::week::count_what_i_open(),
        chosen.counts_what_opens,
        |prefs, on| prefs.counts_what_opens = on,
    ));
    let stays = Aside {
        regret: Some(say::week::counts_stay().into()),
        told: None,
    };
    Line::setting(say::week::count_what_i_open, stays, counts, cx)
}

fn asks(chosen: &Prefs, cx: &App) -> Line {
    let asks = switch(
        ids::SETTINGS_ASKS_WEEKLY,
        say::week::ask_me(),
        chosen.asks_what_was_in_the_way,
        |prefs, on| prefs.asks_what_was_in_the_way = on,
    );
    let when = Aside {
        regret: Some(say::week::asks_when().into()),
        told: None,
    };
    Line::setting(say::week::ask_me, when, asks, cx)
}

fn opened(weeks: &[WeekTold], cx: &App) -> Line {
    let text = week::opened_as_text(weeks);
    let rows = weeks.iter().map(|week| {
        let id = ids::opened_in_week(week.key.clone());
        row(id, &week.name, &week.opened, cx).test_support()
    });
    let copy = copies(
        ids::SETTINGS_COPY_OPENED,
        say::week::copy_the_numbers(),
        text.clone(),
        say::week::numbers_copied(),
        cx,
    );
    let drawn = v_flex()
        .id(ids::SETTINGS_OPENED)
        .aria_label(text.clone())
        .children(rows)
        .child(copy);
    let said = named_in_words(&[say::week::copy_the_numbers]);
    Line::told(format!("{said}\n{text}"), drawn)
}

fn answered(answers: &[AnswerTold], cx: &App) -> Line {
    let text = week::answers_as_text(answers);
    let rows = answers.iter().map(|answer| {
        let id = ids::answer_of(answer.at);
        row(id, &answer.day, &answer.words, cx).test_support()
    });
    let copy = copies(
        ids::SETTINGS_COPY_ANSWERS,
        say::week::copy_the_answers(),
        text.clone(),
        say::week::answers_copied(),
        cx,
    );
    let drawn = v_flex()
        .id(ids::SETTINGS_ANSWERS)
        .aria_label(text.clone())
        .children(rows)
        .child(copy);
    let said = named_in_words(&[say::week::copy_the_answers]);
    Line::told(format!("{said}\n{text}"), drawn)
}

pub(super) fn here(
    cockpit: &Entity<Cockpit>,
    chosen: &Prefs,
    window: &mut Window,
    cx: &mut App,
) -> Isle {
    let kept = window.use_keyed_state(ids::SETTINGS_HERE, cx, |_, cx| Kept::of(cockpit, cx));
    let this = Week::of(time::now(), &Local);
    let (weeks, answers, failed) = match &kept.read(cx).known {
        Known::Read(read) => (
            week::weeks_told(&read.opened, this),
            week::answers_told(&read.answers),
            false,
        ),
        Known::Reading => (Vec::new(), Vec::new(), false),
        Known::Failed => (Vec::new(), Vec::new(), true),
    };
    let may_forget = !chosen.counts_what_opens && !weeks.is_empty();
    let forgets = may_forget.then(|| {
        let (kept, cockpit) = (kept.clone(), cockpit.clone());
        Button::new(ids::SETTINGS_FORGET_OPENED)
            .label(say::week::forget_the_numbers())
            .word(cx.theme().muted_foreground, cx)
            .on_click(move |_, _, cx| kept.update(cx, |kept, cx| kept.forgets(&cockpit, cx)))
    });
    let numbers = match (failed, weeks.is_empty()) {
        (true, _) => Line::quiet(ids::SETTINGS_OPENED, say::week::not_read(), cx),
        (false, true) => Line::quiet(ids::SETTINGS_OPENED, say::week::nothing_counted(), cx),
        (false, false) => opened(&weeks, cx),
    };
    let words = match (failed, answers.is_empty()) {
        (true, _) => None,
        (false, true) => Some(Line::quiet(
            ids::SETTINGS_ANSWERS,
            say::week::no_answers(),
            cx,
        )),
        (false, false) => Some(answered(&answers, cx)),
    };
    let lines = [counts(chosen, forgets, cx), numbers, asks(chosen, cx)];
    Isle::of(Chapter::Here, lines.into_iter().chain(words))
}
