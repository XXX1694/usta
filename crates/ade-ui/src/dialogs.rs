use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::dialog::Dialog;
use gpui_kit::component::{ActiveTheme, StyledExt, WindowExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, FocusHandle, SharedString, Window, div};

use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, radius, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Usual,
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

pub fn ask(
    question: Question,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
) {
    let answered: Answered = Rc::new(answered);
    let (yes, no) = (cx.focus_handle(), cx.focus_handle());
    let first = yes.clone();
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let (confirmed, refused) = (Rc::clone(&answered), no.clone());
        alert
            .rounded(radius::XL)
            .bg(cx.theme().popover)
            .p(space::S5)
            .width(layout::ALERT_WIDTH)
            .title(question.title.clone())
            .description(question.note.clone())
            .footer(buttons(&question, &answered, &yes, &no))
            .on_ok(move |_, window, cx| {
                if !refused.is_focused(window) {
                    confirmed(window, cx);
                }
                true
            })
    });
    first.focus(window, cx);
}

fn buttons(
    question: &Question,
    answered: &Answered,
    yes: &FocusHandle,
    no: &FocusHandle,
) -> impl IntoElement + use<> {
    let answered = Rc::clone(answered);
    let answer = Button::new(ids::QUESTION_ANSWER)
        .label(question.answer)
        .track_focus(yes)
        .on_click(move |_, window, cx| {
            window.close_dialog(cx);
            answered(window, cx);
        });
    h_flex()
        .w_full()
        .justify_end()
        .gap(space::S2)
        .child(
            Button::new(ids::QUESTION_CANCEL)
                .ghost()
                .label("Cancel")
                .track_focus(no)
                .on_click(|_, window, cx| window.close_dialog(cx)),
        )
        .child(match question.weight {
            Weight::Usual => answer.primary(),
            Weight::Destructive => answer.danger(),
        })
}

pub fn form(dialog: Dialog, title: &'static str, cx: &App) -> Dialog {
    dialog
        .rounded(radius::XL)
        .bg(cx.theme().popover)
        .p(space::S5)
        .w(layout::DIALOG_WIDTH)
        .close_button(false)
        .title(div().type_title().font_semibold().child(title))
}
