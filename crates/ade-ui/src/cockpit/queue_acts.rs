use std::time::Duration;

use ade_core::{DraftRefused, QueueDo, QueueStep, QueueTaskId};
use ade_words as say;
use gpui_kit::{Context, Task};

use super::{Cockpit, Trouble};

const MAY_BE_UNDONE_FOR: Duration = Duration::from_secs(10);
const REFUSED: &str = "queue-refused";

fn refused(why: Option<DraftRefused>) -> &'static str {
    match why {
        None => say::host::tries_again(),
        Some(DraftRefused::Begun) => say::queue::refused_begun(),
        Some(DraftRefused::Awaited) => say::queue::refused_awaited(),
        Some(DraftRefused::Empty) => say::queue::refused_empty(),
        Some(DraftRefused::NoCheck) => say::queue::refused_no_check(),
        Some(DraftRefused::Circle) => say::queue::refused_circle(),
        Some(
            DraftRefused::Unknown | DraftRefused::OtherProject | DraftRefused::NotAfterItsCopy,
        ) => say::queue::refused_unknown(),
    }
}

impl Cockpit {
    pub fn tells_the_queue(&mut self, wants: QueueDo, cx: &mut Context<Self>) {
        let answer = self.asks_the_queue(wants, cx);
        cx.spawn(async move |this, cx| {
            let why = match answer.await {
                Some(Ok(())) => return,
                Some(Err(why)) => Some(why),
                None => None,
            };
            let _ = this.update(cx, |this, cx| {
                let trouble = Trouble::new(REFUSED, say::queue::not_done(), refused(why));
                this.report(trouble, cx);
            });
        })
        .detach();
    }

    pub fn is_leaving_the_queue(&self, id: QueueTaskId) -> bool {
        self.at_the_host.leaving.contains_key(&id)
    }

    pub fn takes_out_of_the_queue(&mut self, id: QueueTaskId, cx: &mut Context<Self>) {
        let leaves: Task<()> = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MAY_BE_UNDONE_FOR).await;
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

    pub fn moves_in_the_queue(&mut self, id: QueueTaskId, by: isize, cx: &mut Context<Self>) {
        if let Some(before) = self.state.queue().place_beside(id, by) {
            self.tells_the_queue(QueueDo::Move { task: id, before }, cx);
        }
    }
}
