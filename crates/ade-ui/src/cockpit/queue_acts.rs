use ade_core::{DraftRefused, QueueDo, QueueStep, QueueTaskId, RoutineDo, RoutineId};
use ade_words as say;
use gpui_kit::{Context, Task};

use super::{Cockpit, Trouble};
use crate::tokens::waits;

const REFUSED: &str = "queue-refused";

pub(super) struct Leaving {
    was_on: bool,
    _then: Task<()>,
}

pub(crate) fn why_refused(why: DraftRefused) -> &'static str {
    match why {
        DraftRefused::Begun => say::queue::refused_begun(),
        DraftRefused::Awaited => say::queue::refused_awaited(),
        DraftRefused::Empty => say::queue::refused_empty(),
        DraftRefused::NoCheck => say::queue::refused_no_check(),
        DraftRefused::Circle => say::queue::refused_circle(),
        DraftRefused::HowManyVariants => say::queue::refused_how_many(),
        DraftRefused::LongHint => say::queue::refused_long_hint(),
        DraftRefused::NoPlansInVariants => say::queue::refused_plan_in_variants(),
        DraftRefused::NothingToCopy => say::queue::refused_nothing_to_copy(),
        DraftRefused::NotToBeTaken => say::queue::refused_not_to_be_taken(),
        DraftRefused::HoldsAKey => say::queue::schedule_holds_no_key(),
        DraftRefused::StillGoes => say::queue::refused_still_goes(),
        DraftRefused::NotKept => say::queue::refused_not_kept(),
        DraftRefused::HostIsEarlier => say::fault::host_is_earlier(),
        DraftRefused::Unknown | DraftRefused::OtherProject | DraftRefused::NotAfterItsCopy => {
            say::queue::refused_unknown()
        }
    }
}

impl Cockpit {
    pub fn tells_the_queue(&mut self, wants: QueueDo, cx: &mut Context<Self>) {
        self.is_heard_by_the_queue(wants, cx).detach();
    }

    pub fn is_heard_by_the_queue(&mut self, wants: QueueDo, cx: &mut Context<Self>) -> Task<bool> {
        let answer = self.asks_the_queue(wants, cx);
        cx.spawn(async move |this, cx| {
            let why = match answer.await {
                Some(Ok(())) => return true,
                Some(Err(why)) => why_refused(why),
                None => say::host::tries_again(),
            };
            let _ = this.update(cx, |this, cx| {
                let trouble = Trouble::new(REFUSED, say::queue::not_done(), why);
                this.report(trouble, cx);
            });
            false
        })
    }

    pub(crate) fn shows_the_whole_queue(&mut self, cx: &mut Context<Self>) {
        self.at_the_host.unfolds = true;
        cx.notify();
    }

    pub(crate) fn takes_the_unfolding(&mut self) -> bool {
        std::mem::take(&mut self.at_the_host.unfolds)
    }

    pub(crate) fn has_nobody_to_queue_with(&mut self, cx: &mut Context<Self>) {
        let why = say::host::tries_again();
        self.report(Trouble::new(REFUSED, say::queue::not_done(), why), cx);
    }

    pub fn is_leaving_the_queue(&self, id: QueueTaskId) -> bool {
        self.at_the_host.leaving.contains_key(&id)
    }

    pub fn takes_out_of_the_queue(&mut self, id: QueueTaskId, cx: &mut Context<Self>) {
        let leaves: Task<()> = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(waits::TASK_MAY_COME_BACK)
                .await;
            let _ = this.update(cx, |this, cx| {
                this.at_the_host.leaving.remove(&id);
                let step = this.state.queue().task(id).map(|task| task.step);
                match step {
                    Some(QueueStep::Waiting) => this.tells_the_queue(QueueDo::Remove(id), cx),
                    Some(step) if !step.is_over() => this.tells_the_queue(QueueDo::Stop(id), cx),
                    _ => {}
                }
                cx.notify();
            });
        });
        self.at_the_host.leaving.insert(id, leaves);
        cx.notify();
    }

    pub fn keeps_in_the_queue(&mut self, id: QueueTaskId, cx: &mut Context<Self>) {
        self.at_the_host.leaving.remove(&id);
        cx.notify();
    }

    pub fn is_leaving_its_schedule(&self, id: RoutineId) -> bool {
        self.at_the_host.off_the_schedule.contains_key(&id)
    }

    pub fn takes_off_the_schedule(&mut self, id: RoutineId, cx: &mut Context<Self>) {
        if self.is_leaving_its_schedule(id) {
            return;
        }
        let known = self.state.queue().routine(id);
        let was_on = known.is_some_and(|routine| routine.is_on);
        if was_on {
            self.tells_the_queue(QueueDo::Routine(RoutineDo::Turn(id, false)), cx);
        }
        let leaves: Task<()> = cx.spawn(async move |this, cx| {
            let waits = cx.background_executor().timer(waits::TASK_MAY_COME_BACK);
            waits.await;
            let _ = this.update(cx, |this, cx| {
                this.at_the_host.off_the_schedule.remove(&id);
                this.tells_the_queue(QueueDo::Routine(RoutineDo::Remove(id)), cx);
                cx.notify();
            });
        });
        let leaving = Leaving {
            was_on,
            _then: leaves,
        };
        self.at_the_host.off_the_schedule.insert(id, leaving);
        cx.notify();
    }

    pub fn keeps_its_schedule(&mut self, id: RoutineId, cx: &mut Context<Self>) {
        let kept = self.at_the_host.off_the_schedule.remove(&id);
        if kept.is_some_and(|leaving| leaving.was_on) {
            self.tells_the_queue(QueueDo::Routine(RoutineDo::Turn(id, true)), cx);
        }
        cx.notify();
    }

    pub fn moves_in_the_queue(&mut self, id: QueueTaskId, by: isize, cx: &mut Context<Self>) {
        if let Some(before) = self.state.queue().place_beside(id, by) {
            self.tells_the_queue(QueueDo::Move { task: id, before }, cx);
        }
    }
}
