use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Window};

use super::NewTaskForm;
use crate::saved;
use crate::tokens::space;

impl NewTaskForm {
    fn puts_in(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let whole = self.text.update(cx, |field, cx| {
            let written = field.value().trim_end().to_owned();
            let whole = match written.is_empty() {
                true => text.to_owned(),
                false => format!("{written}\n{text}"),
            };
            field.set_value(whole.clone(), window, cx);
            field.focus(window, cx);
            whole
        });
        self.last = whole;
        self.look_for_an_issue(window, cx);
        self.problem = None;
        cx.notify();
    }

    pub(super) fn with_the_saved(&self, text: impl IntoElement, cx: &Context<Self>) -> Div {
        let form = cx.weak_entity();
        let picks = move |text: &str, window: &mut Window, cx: &mut App| {
            form.update(cx, |form, cx| form.puts_in(text, window, cx))
                .ok();
        };
        let choice = saved::choose(self.project, picks, cx);
        let choice = choice.map(|choice| h_flex().w_full().pt(space::S1).child(choice));
        v_flex().w_full().child(text).children(choice)
    }
}
