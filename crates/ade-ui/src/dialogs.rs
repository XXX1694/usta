mod note;
#[cfg(test)]
mod tests;
mod weigh;

use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogEntrance};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, StyledExt, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, FocusHandle, SharedString, TestSupportExt, Window, div};

use crate::fill;
use crate::folio::blank;
use crate::ids;
use crate::look::ActiveLook as _;
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::scale::Size;
use crate::tokens::{Type, radius, space};
use crate::widgets::mono;
use crate::words::Words as _;

pub use self::weigh::{Doubt, weigh};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Usual,
    Bright,
    Destructive,
}

#[derive(Clone)]
pub struct Question {
    pub title: SharedString,
    pub note: SharedString,
    pub answer: &'static str,
    pub weight: Weight,
}

type Answered = Rc<dyn Fn(&mut Window, &mut App)>;
type Whole = Rc<dyn Fn(&App) -> bool>;

struct Choice {
    answer: &'static str,
    weight: Weight,
    answered: Answered,
    other: Option<Other>,
    is_whole: Option<Whole>,
    wide: Size,
    yes: FocusHandle,
    no: FocusHandle,
}

#[derive(Clone)]
struct Other {
    label: &'static str,
    weight: Weight,
    taken: Answered,
    focus: FocusHandle,
}

pub fn ask(
    question: Question,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
) {
    let choice = Choice::new(question.answer, question.weight, answered, cx);
    put(question.title, question.note, choice, window, cx);
}

pub fn ask_out_of_the_blue(
    question: Question,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
) {
    let choice = Choice::new(question.answer, question.weight, answered, cx);
    let safe = choice.no.clone();
    put(question.title, question.note, choice, window, cx);
    safe.focus(window, cx);
}

pub fn ask_with_another_way(
    question: Question,
    label: &'static str,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
    taken: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mut choice = Choice::new(question.answer, question.weight, answered, cx);
    choice.other = Some(Other::new(label, Weight::Usual, taken, cx));
    put(question.title, question.note, choice, window, cx);
}

pub fn ask_with_another_way_out_of_the_blue(
    question: Question,
    label: &'static str,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
    taken: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mut choice = Choice::new(question.answer, question.weight, answered, cx);
    choice.other = Some(Other::new(label, Weight::Usual, taken, cx));
    let safe = choice.no.clone();
    put(question.title, question.note, choice, window, cx);
    safe.focus(window, cx);
}

pub fn tell_with_another_way(
    question: Question,
    told: SharedString,
    label: &'static str,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
    taken: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mut choice = Choice::new(question.answer, question.weight, answered, cx);
    choice.other = Some(Other::new(label, Weight::Usual, taken, cx));
    let first = choice.yes.clone();
    let note = question.note;
    let body = move |cx: &App| {
        v_flex()
            .w_full()
            .gap(space::S3)
            .child(told_text(told.clone(), cx))
            .child(note.clone())
    };
    open(question.title, body, choice, window, cx);
    first.focus(window, cx);
}

pub struct Decision {
    pub title: SharedString,
    pub answer: &'static str,
    pub grave: &'static str,
}

pub fn decide<B: IntoElement + 'static>(
    decision: Decision,
    body: impl Fn(&App) -> B + 'static,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
    taken: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mut choice = Choice::new(decision.answer, Weight::Usual, answered, cx);
    choice.other = Some(Other::new(decision.grave, Weight::Destructive, taken, cx));
    choice.wide = layout::DECISION_WIDTH;
    let first = choice.yes.clone();
    open(decision.title, body, choice, window, cx);
    first.focus(window, cx);
}

pub struct Proposal {
    pub title: SharedString,
    pub answer: &'static str,
    pub other: &'static str,
    pub weight: Weight,
}

pub fn propose<B: IntoElement + 'static>(
    proposal: Proposal,
    body: impl Fn(&App) -> B + 'static,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
    taken: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mut choice = Choice::new(proposal.answer, Weight::Bright, answered, cx);
    choice.other = Some(Other::new(proposal.other, proposal.weight, taken, cx));
    let first = choice.yes.clone();
    open(proposal.title, body, choice, window, cx);
    first.focus(window, cx);
}

pub(crate) fn told_text(told: SharedString, cx: &App) -> impl IntoElement + use<> {
    mono(told.clone(), cx)
        .id(ids::QUESTION_TOLD)
        .aria_label(told)
        .w_full()
        .px(space::S4)
        .py(space::S3)
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .test_support()
}

fn put(title: SharedString, note: SharedString, choice: Choice, window: &mut Window, cx: &mut App) {
    let first = choice.yes.clone();
    open(title, move |_| note::said(note.clone()), choice, window, cx);
    first.focus(window, cx);
}

pub struct Naming {
    pub title: &'static str,
    pub field: Entity<InputState>,
    pub answer: &'static str,
}

pub fn ask_for_name(
    naming: Naming,
    window: &mut Window,
    cx: &mut App,
    named: impl Fn(&str, &mut Window, &mut App) + 'static,
) {
    let Naming {
        title,
        field,
        answer,
    } = naming;
    let (typed, shown) = (field.clone(), field.clone());
    let choice = Choice::new(
        answer,
        Weight::Usual,
        move |window, cx| {
            let name = typed.read(cx).value();
            named(&name, window, cx);
        },
        cx,
    );
    let body = move |_: &App| blank(ids::QUESTION_NAME, &shown).named(title);
    open(title.into(), body, choice, window, cx);
    window.defer(cx, move |window, cx| {
        field.update(cx, |field, cx| {
            field.focus(window, cx);
            field.select_all(window, cx);
        });
    });
}

pub struct Filling {
    pub title: &'static str,
    pub answer: &'static str,
    pub first: Entity<InputState>,
    pub is_whole: Whole,
}

pub fn fill<B: IntoElement + 'static>(
    filling: Filling,
    body: impl Fn(&App) -> B + 'static,
    window: &mut Window,
    cx: &mut App,
    filled: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mut choice = Choice::new(filling.answer, Weight::Usual, filled, cx);
    choice.is_whole = Some(filling.is_whole);
    let first = filling.first;
    open(filling.title.into(), body, choice, window, cx);
    window.defer(cx, move |window, cx| {
        first.update(cx, |field, cx| field.focus(window, cx));
    });
}

impl Other {
    fn new(
        label: &'static str,
        weight: Weight,
        taken: impl Fn(&mut Window, &mut App) + 'static,
        cx: &mut App,
    ) -> Self {
        Self {
            label,
            weight,
            taken: Rc::new(taken),
            focus: cx.focus_handle(),
        }
    }
}

impl Choice {
    fn new(
        answer: &'static str,
        weight: Weight,
        answered: impl Fn(&mut Window, &mut App) + 'static,
        cx: &mut App,
    ) -> Self {
        Self {
            answer,
            weight,
            answered: Rc::new(answered),
            other: None,
            is_whole: None,
            wide: layout::ALERT_WIDTH,
            yes: cx.focus_handle(),
            no: cx.focus_handle(),
        }
    }
}

fn open<B: IntoElement + 'static>(
    title: SharedString,
    body: impl Fn(&App) -> B + 'static,
    choice: Choice,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_alert_dialog(cx, move |alert, window, cx| {
        let (confirmed, refused) = (Rc::clone(&choice.answered), choice.no.clone());
        let (other, whole) = (choice.other.clone(), choice.is_whole.clone());
        alert
            .entrance(DialogEntrance::Fade)
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .width(within(choice.wide, window))
            .title(title.clone())
            .description(body(cx))
            .footer(buttons(&choice, cx))
            .on_ok(move |_, window, cx| {
                match &other {
                    _ if refused.is_focused(window) => {}
                    Some(other) if other.focus.is_focused(window) => (other.taken)(window, cx),
                    _ if whole.as_ref().is_some_and(|whole| !whole(cx)) => return false,
                    _ => confirmed(window, cx),
                }
                true
            })
    });
}

fn grave(cx: &App) -> ButtonCustomVariant {
    let ink = cx.theme().danger;
    let shares = &cx.look().shares;
    ButtonCustomVariant::new(cx)
        .color(ink)
        .foreground(ink)
        .hover_foreground(ink)
        .hover(ink.opacity(shares.grave_near))
        .active(ink.opacity(shares.grave))
}

fn buttons(choice: &Choice, cx: &App) -> impl IntoElement + use<> {
    let answered = Rc::clone(&choice.answered);
    let answer = Button::new(ids::QUESTION_ANSWER)
        .label(choice.answer)
        .track_focus(&choice.yes)
        .on_click(move |_, window, cx| {
            window.close_dialog(cx);
            answered(window, cx);
        });
    let answer = match choice.weight {
        Weight::Usual => {
            let whole = choice.is_whole.as_ref();
            answer.commit(whole.is_some_and(|whole| !whole(cx)), cx)
        }
        Weight::Bright => answer.bright(cx),
        Weight::Destructive => answer.custom(grave(cx)).font_semibold(),
    };
    let other = choice.other.clone().map(|other| {
        let ink = match other.weight {
            Weight::Usual | Weight::Bright => cx.theme().foreground,
            Weight::Destructive => cx.theme().danger,
        };
        Button::new(ids::QUESTION_OTHER)
            .label(other.label)
            .word(ink, cx)
            .track_focus(&other.focus)
            .on_click(move |_, window, cx| {
                window.close_dialog(cx);
                (other.taken)(window, cx);
            })
    });
    let cancel = Button::new(ids::QUESTION_CANCEL)
        .label(say::common::cancel())
        .word(cx.theme().foreground, cx)
        .track_focus(&choice.no)
        .on_click(|_, window, cx| window.close_dialog(cx));
    h_flex()
        .w_full()
        .flex_wrap()
        .gap_x(space::S1)
        .gap_y(space::S2)
        .child(answer)
        .children(other)
        .child(cancel)
}

pub fn form(dialog: Dialog, title: impl Into<SharedString>, window: &Window, cx: &App) -> Dialog {
    let head = div().type_title().child(title.into());
    dialog
        .entrance(DialogEntrance::Fade)
        .rounded(radius::LG)
        .bg(cx.theme().popover)
        .px(space::S6)
        .py(space::S5)
        .w(within(layout::DIALOG_WIDTH, window))
        .close_button(false)
        .title(head)
}
