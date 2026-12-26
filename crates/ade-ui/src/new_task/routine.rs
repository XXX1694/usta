use ade_core::{QueueDo, RoutineDays, RoutineDo, RoutineDraft, time};
use ade_words as say;
use chrono::Local;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, SharedString, div};

use super::{NewTaskForm, Purpose, Start, when};
use crate::choice::{Hang, Options, choice};
use crate::folio::{blank, measure};
use crate::ids;
use crate::queue::routine::on_which_days;
use crate::tokens::space;
use crate::trouble::comes_at;

pub(super) const USUAL_HOUR: &str = "09:00";

impl NewTaskForm {
    pub(super) fn is_on_a_schedule(&self) -> bool {
        self.start == Start::Repeats
    }

    pub(super) fn has_an_hour(&self) -> bool {
        matches!(self.start, Start::At | Start::Repeats)
    }

    pub(super) fn has_a_wrong_hour(&self, cx: &App) -> bool {
        let written = match self.start {
            Start::At => &self.clock,
            Start::Repeats => &self.hour,
            Start::WhenFree | Start::After(_) => return false,
        };
        when::clock_in(&written.read(cx).value()).is_none()
    }

    fn scheduled(&self, cx: &App) -> Result<RoutineDraft, &'static str> {
        let task = self.draft(cx)?;
        let clock = when::clock_in(&self.hour.read(cx).value());
        Ok(RoutineDraft {
            task,
            days: self.days,
            clock: clock.ok_or_else(say::queue::refused_time)?,
        })
    }

    pub(super) fn wants_a_schedule(&self, cx: &App) -> Result<QueueDo, &'static str> {
        if self.holds_a_key(cx) {
            return Err(say::queue::schedule_holds_no_key());
        }
        let draft = self.scheduled(cx)?;
        Ok(QueueDo::Routine(match self.purpose {
            Purpose::Reschedule(id) => RoutineDo::Edit(id, draft),
            _ => RoutineDo::Add(draft),
        }))
    }

    pub(super) fn first_run(&self, cx: &App) -> Option<SharedString> {
        let clock = when::clock_in(&self.hour.read(cx).value())?;
        let now = time::now();
        let next = self.days.next(clock, now, &Local)?;
        Some(say::queue::first_run(comes_at(next, now)).into())
    }

    fn days_and_hour(&self, cx: &Context<Self>) -> [Div; 2] {
        let days = choice(
            ids::NEW_TASK_DAYS,
            Hang::Start,
            Options::known(self.days, &RoutineDays::ALL, on_which_days),
            self.sets(|form, days| form.days = days, cx),
            cx,
        );
        let hour = blank(ids::NEW_TASK_HOUR, &self.hour).named(say::queue::at_a_time());
        [
            div().flex_none().child(days),
            div().flex_1().min_w_0().max_w(measure::LABEL).child(hour),
        ]
    }

    pub(super) fn schedule_row(&self, start: Option<impl IntoElement>, cx: &Context<Self>) -> Div {
        let row = h_flex().w_full().gap(space::S3).children(start);
        let row = row.children(self.days_and_hour(cx));
        self.started(row, cx)
    }
}
