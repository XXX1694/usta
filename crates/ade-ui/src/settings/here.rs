use ade_core::week::{Answer, KEPT_ANSWERS, Times, Week, WeekAsk};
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
use super::line::{Control, Line};
use super::switch;
use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask_out_of_the_blue};
use crate::ids;
use crate::page::Aside;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, press, size, space, width};
use crate::week::{self, AnswerTold, Told};
use crate::words::Words as _;

mod table;

const COPIED_KEY: &str = "week-copied";
const NOT_FORGOTTEN_KEY: &str = "week-not-forgotten";

struct Read {
    opened: Vec<Times>,
    answers: Vec<Answer>,
    told: Told,
}

impl Read {
    fn of(opened: Vec<Times>, answers: Vec<Answer>, this: Week) -> Self {
        let told = Told::of(&opened, &answers, this);
        Self {
            opened,
            answers,
            told,
        }
    }

    fn without(self, forgotten: &WeekAsk) -> Self {
        let Self {
            mut opened,
            mut answers,
            told,
        } = self;
        match forgotten {
            WeekAsk::ForgetOpened => opened.clear(),
            WeekAsk::ForgetAnswers => answers.clear(),
            WeekAsk::ForgetAnswer { at } => answers.retain(|answer| answer.at != *at),
            _ => {}
        }
        Self::of(opened, answers, told.this)
    }
}

enum Known {
    Reading,
    Read(Box<Read>),
    Failed,
}

struct Kept {
    known: Known,
    _asked: Task<()>,
}

impl Kept {
    fn of(cockpit: &Entity<Cockpit>, cx: &mut Context<Self>) -> Self {
        let store = cockpit.read(cx).store();
        let this = Week::of(time::now(), &Local);
        let read = cx.background_spawn(async move {
            let Some(store) = store else {
                return Known::Read(Box::new(Read::of(Vec::new(), Vec::new(), this)));
            };
            match (store.opened_by_week(), store.answers_of_the_weeks()) {
                (Ok(opened), Ok(answers)) => Known::Read(Box::new(Read::of(opened, answers, this))),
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
        }
    }

    fn is_told_for(&mut self, this: Week) {
        let known = std::mem::replace(&mut self.known, Known::Reading);
        self.known = match known {
            Known::Read(read) if read.told.this != this => {
                Known::Read(Box::new(Read::of(read.opened, read.answers, this)))
            }
            known => known,
        };
    }

    fn has_forgotten(&mut self, forgotten: &WeekAsk) {
        let known = std::mem::replace(&mut self.known, Known::Reading);
        self.known = match known {
            Known::Read(read) => Known::Read(Box::new(read.without(forgotten))),
            known => known,
        };
    }

    fn forgets(
        &mut self,
        ask: WeekAsk,
        cockpit: &Entity<Cockpit>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let forgotten = week::kept(ask.clone(), cockpit.read(cx).pen(), cx);
        let told = cx.spawn_in(window, async move |this, cx| {
            let is_forgotten = forgotten.await;
            this.update_in(cx, |this, window, cx| {
                if is_forgotten {
                    this.has_forgotten(&ask);
                    cx.notify();
                } else {
                    let toast = Toast::error(say::week::not_forgotten());
                    toasts::push(toast.key(NOT_FORGOTTEN_KEY), window, cx);
                }
            })
            .ok();
        });
        told.detach();
    }
}

fn copies(
    id: &'static str,
    label: &'static str,
    text: SharedString,
    copied: &'static str,
    cx: &App,
) -> Button {
    Button::new(id)
        .label(label)
        .word(cx.theme().foreground, cx)
        .on_click(move |_, window, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            toasts::push(Toast::info(copied).key(COPIED_KEY), window, cx);
        })
}

fn row(id: ElementId, name: &SharedString, told: &SharedString, cx: &App) -> Stateful<Div> {
    let name = div()
        .flex_none()
        .w(width::FIELD)
        .text_color(cx.theme().muted_foreground)
        .child(name.clone());
    let told = div().flex_1().min_w_0().child(told.clone());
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

fn foot(words: impl IntoIterator<Item = Button>) -> Div {
    let words = h_flex().gap(space::S2).children(words);
    h_flex().w_full().justify_end().child(words.mr(-press::PAD))
}

fn counts(chosen: &Prefs, forgets: Option<Button>, cx: &App) -> Line {
    let written = forgets.is_some().then(say::week::forget_the_numbers);
    let counts = h_flex().gap(space::S2).children(forgets).child(switch(
        ids::SETTINGS_COUNTS_OPENED,
        say::week::count_what_i_open(),
        chosen.counts_what_opens,
        |prefs, on| prefs.counts_what_opens = on,
    ));
    let stays = Aside {
        regret: Some(say::week::numbers_stay().into()),
        told: Some(week::what_is_counted().into()),
    };
    Line::setting(
        say::week::count_what_i_open,
        stays,
        Control::says(written, counts),
        cx,
    )
}

fn asks(chosen: &Prefs, cx: &App) -> Line {
    let asks = switch(
        ids::SETTINGS_ASKS_WEEKLY,
        say::week::ask_me(),
        chosen.asks_what_was_in_the_way,
        |prefs, on| prefs.asks_what_was_in_the_way = on,
    );
    let when = Aside {
        regret: Some(say::week::answers_stay().into()),
        told: Some(say::week::asks_when(KEPT_ANSWERS).into()),
    };
    Line::setting(say::week::ask_me, when, asks, cx)
}

fn opened(told: &Told, cx: &App) -> Line {
    let copy = copies(
        ids::SETTINGS_COPY_OPENED,
        say::week::copy_the_numbers(),
        told.opened.clone(),
        say::week::numbers_copied(),
        cx,
    );
    let drawn = v_flex()
        .id(ids::SETTINGS_OPENED)
        .aria_label(told.opened.clone())
        .py(space::S2)
        .child(table::of(told, cx))
        .child(foot([copy]).pt(space::S2));
    Line::told(
        format!("{}\n{}", told.opened_sought, say::week::copy_the_numbers()),
        drawn,
    )
}

fn forgets_numbers(kept: &Entity<Kept>, cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let (kept, cockpit) = (kept.clone(), cockpit.clone());
    Button::new(ids::SETTINGS_FORGET_OPENED)
        .label(say::week::forget_the_numbers())
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, window, cx| {
            let question = Question {
                title: say::week::forget_all_numbers().into(),
                note: say::week::numbers_leave_for_good().into(),
                answer: say::settings::forget(),
                weight: Weight::Destructive,
            };
            let (kept, cockpit) = (kept.clone(), cockpit.clone());
            ask_out_of_the_blue(question, window, cx, move |window, cx| {
                let ask = WeekAsk::ForgetOpened;
                kept.update(cx, |kept, cx| kept.forgets(ask, &cockpit, window, cx));
            });
        })
}

fn forgets_one(
    answer: &AnswerTold,
    kept: &Entity<Kept>,
    cockpit: &Entity<Cockpit>,
    cx: &App,
) -> Button {
    let (kept, cockpit, at) = (kept.clone(), cockpit.clone(), answer.at);
    Button::new(ids::forget_answer(at))
        .label(say::settings::forget())
        .accessibility_label(say::week::forget_answer_of(&answer.day))
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, window, cx| {
            let Some(at) = chrono::DateTime::from_timestamp_millis(at) else {
                return;
            };
            let ask = WeekAsk::ForgetAnswer { at };
            kept.update(cx, |kept, cx| kept.forgets(ask, &cockpit, window, cx));
        })
}

fn forgets_all(count: usize, kept: &Entity<Kept>, cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let (kept, cockpit) = (kept.clone(), cockpit.clone());
    Button::new(ids::SETTINGS_FORGET_ANSWERS)
        .label(say::week::forget_the_answers())
        .word(cx.theme().muted_foreground, cx)
        .on_click(move |_, window, cx| {
            let question = Question {
                title: say::week::forget_all_answers(count).into(),
                note: say::week::answers_leave_for_good().into(),
                answer: say::settings::forget(),
                weight: Weight::Destructive,
            };
            let (kept, cockpit) = (kept.clone(), cockpit.clone());
            ask_out_of_the_blue(question, window, cx, move |window, cx| {
                let ask = WeekAsk::ForgetAnswers;
                kept.update(cx, |kept, cx| kept.forgets(ask, &cockpit, window, cx));
            });
        })
}

fn answered(told: &Told, kept: &Entity<Kept>, cockpit: &Entity<Cockpit>, cx: &App) -> Line {
    let rows = told.answers.iter().map(|answer| {
        let id = ids::answer_of(answer.at);
        let forget = forgets_one(answer, kept, cockpit, cx);
        let forget = h_flex().flex_none().h(size::BODY_LINE).child(forget);
        let forget = forget.mr(-press::PAD);
        row(id, &answer.day, &answer.words, cx)
            .child(forget)
            .test_support()
    });
    let copy = copies(
        ids::SETTINGS_COPY_ANSWERS,
        say::week::copy_the_answers(),
        told.answered.clone(),
        say::week::answers_copied(),
        cx,
    );
    let forget = forgets_all(told.answers.len(), kept, cockpit, cx);
    let drawn = v_flex()
        .id(ids::SETTINGS_ANSWERS)
        .aria_label(told.answered.clone())
        .children(rows)
        .child(foot([forget, copy]));
    let written = [
        told.answered_sought.as_ref(),
        say::settings::forget(),
        say::week::forget_the_answers(),
        say::week::copy_the_answers(),
    ];
    Line::told(written.join("\n"), drawn)
}

pub(super) fn here(
    cockpit: &Entity<Cockpit>,
    chosen: &Prefs,
    window: &mut Window,
    cx: &mut App,
) -> Isle {
    let kept = window.use_keyed_state(ids::SETTINGS_HERE, cx, |_, cx| Kept::of(cockpit, cx));
    let this = Week::of(time::now(), &Local);
    kept.update(cx, |kept, _| kept.is_told_for(this));
    let known = &kept.read(cx).known;
    let told = match known {
        Known::Read(read) => Some(&read.told),
        Known::Reading | Known::Failed => None,
    };
    let failed = matches!(known, Known::Failed);
    let has_weeks = told.is_some_and(|told| !told.weeks.is_empty());
    let forgets =
        (!chosen.counts_what_opens && has_weeks).then(|| forgets_numbers(&kept, cockpit, cx));
    let numbers = match told.filter(|_| has_weeks) {
        Some(told) => opened(told, cx),
        None if failed => Line::quiet(ids::SETTINGS_OPENED, say::week::not_read(), cx),
        None => Line::quiet(ids::SETTINGS_OPENED, say::week::nothing_counted(), cx),
    };
    let words = match told.filter(|told| !told.answers.is_empty()) {
        Some(told) => Some(answered(told, &kept, cockpit, cx)),
        None if failed => None,
        None => Some(Line::quiet(
            ids::SETTINGS_ANSWERS,
            say::week::no_answers(),
            cx,
        )),
    };
    let lines = [counts(chosen, forgets, cx), numbers, asks(chosen, cx)];
    Isle::of(Chapter::Here, lines.into_iter().chain(words))
}
