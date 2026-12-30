use ade_core::{DraftRefused, QueuedTask, time};
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Context, Window};

use super::{NewTaskForm, Purpose};
use crate::cockpit::CenterView;
use crate::toasts::{self, Toast};

impl NewTaskForm {
    pub(super) fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_sending || self.written(cx).is_empty() || self.has_a_wrong_hour(cx) {
            return;
        }
        if self.waits_for_an_issue() {
            return;
        }
        let wants = match self.wants(cx) {
            Ok(wants) => wants,
            Err(why) => {
                self.problem = Some(why.into());
                cx.notify();
                return;
            }
        };
        self.is_sending = true;
        cx.notify();
        let answer = self
            .cockpit
            .update(cx, |it, cx| it.asks_the_queue(wants, cx));
        cx.spawn_in(window, async move |form, cx| {
            let answer = answer.await;
            let _ = form.update_in(cx, |form, window, cx| form.hears(answer, window, cx));
        })
        .detach();
    }

    fn hears(
        &mut self,
        answer: Option<Result<(), DraftRefused>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_sending = false;
        self.problem = match answer {
            Some(Ok(())) => None,
            Some(Err(why)) => Some(crate::cockpit::why_refused(why).into()),
            None => Some(say::queue::not_added().into()),
        };
        if self.problem.is_none() {
            window.close_dialog(cx);
            if matches!(self.purpose, Purpose::Add | Purpose::Again(..)) {
                self.shows_what_was_added(window, cx);
            }
        }
        cx.notify();
    }

    fn name_of_what_was_added(&self, cx: &App) -> Option<String> {
        if let Some(list) = &self.list {
            return Some(say::queue::so_many_tasks(list.wanted().count()));
        }
        let draft = self.draft(cx).ok()?;
        Some(QueuedTask::new(draft, 0, time::now()).name())
    }

    fn shows_what_was_added(&self, window: &mut Window, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.clone();
        cockpit.update(cx, |cockpit, cx| cockpit.shows_the_whole_queue(cx));
        if cockpit.read(cx).view() == CenterView::Home {
            return;
        }
        let place = match self.is_on_a_schedule() {
            true => say::queue::on_a_schedule(),
            false => say::queue::in_the_queue_now(),
        };
        let Some(name) = self.name_of_what_was_added(cx) else {
            return;
        };
        let opens = move |_: &mut Window, cx: &mut App| {
            cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
        };
        toasts::push(Toast::info(name).title(place).on_click(opens), window, cx);
    }
}
