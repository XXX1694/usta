use ade_core::{AgentStatus, SubagentState, TimelineItem};
use gpui_kit::{App, Context, Task};

use super::SessionView;
use super::subagent::state_of;
use crate::tokens::motion;

#[derive(Default)]
pub(super) struct Clock {
    is_read: bool,
    ticking: Option<Task<()>>,
}

impl SessionView {
    pub(super) fn count_along(&mut self, item: &TimelineItem, cx: &Context<Self>) {
        if self.counts(item, cx) {
            self.keep_the_clock(cx);
        }
    }

    fn counts(&self, item: &TimelineItem, cx: &App) -> bool {
        let status = self.shown_status(cx);
        let TimelineItem::Subagent(subagent) = item else {
            return false;
        };
        status != AgentStatus::Working
            && !cx.reduce_motion()
            && matches!(
                state_of(subagent, status),
                SubagentState::Working | SubagentState::Waiting
            )
    }

    pub(super) fn keep_the_clock(&mut self, cx: &Context<Self>) {
        self.clock.is_read = true;
        if self.clock.ticking.is_some() {
            return;
        }
        self.clock.ticking = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(motion::SECOND).await;
                let goes_on = this.update(cx, |view, cx| {
                    let is_read = std::mem::take(&mut view.clock.is_read);
                    if is_read {
                        cx.notify();
                    } else {
                        view.clock.ticking = None;
                    }
                    is_read
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        }));
    }
}
