use std::sync::Arc;

use ade_core::{BusEvent, SessionId, TaskSession};
use ade_words::{Told, Tongue, said_in};
use gpui_kit::{AppContext as _, Context, Window};

use super::arrival::Vantage;
use super::problem::told;
use super::work::{self, explain};
use crate::cockpit::Cockpit;
use crate::fault::Fault;
use crate::toasts;

impl Cockpit {
    pub(in crate::cockpit) fn resume_in_slot(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let vantage = self.vantage(window, cx);
        if self.slots.preparing.is_none() {
            return self.resume_from(id, vantage, window, cx);
        }
        let waits = self.slots.in_line.iter().any(|(waiting, _)| *waiting == id);
        if !waits && !self.slots.arriving.contains(&id) {
            self.slots.in_line.push_back((id, vantage));
        }
        true
    }

    pub(super) fn resume_the_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while self.slots.preparing.is_none()
            && let Some((id, vantage)) = self.slots.in_line.pop_front()
        {
            let runs = self.terminals.read(cx).running_agent(id, cx).is_some();
            if !runs {
                self.resume_from(id, vantage, window, cx);
            }
        }
    }

    fn resume_from(
        &mut self,
        id: SessionId,
        vantage: Vantage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self.state.session(id) else {
            return false;
        };
        let (Some(project), Some(index), Some(branch)) =
            (session.project_id, session.slot, session.branch.clone())
        else {
            return false;
        };
        let Some(yard) = self.yard(project) else {
            return false;
        };
        self.slots.preparing = Some((project, id));
        self.slots.arriving.insert(id);
        let holder = id.to_string();
        let title = session.title.clone();
        let job = cx.background_spawn(async move {
            work::reclaim(&yard, index, &holder, &branch)
                .map_err(|error| explain(&error, &yard, Some(id)))
        });
        cx.spawn_in(window, async move |this, cx| {
            let equipped = job.await;
            this.update_in(cx, |this, window, cx| {
                let slot = this.settle_slot(equipped, cx);
                this.slots.preparing = None;
                match slot {
                    Ok(_) => {
                        let front = this.has_not_moved(&vantage, window, cx);
                        if this.resume_now(id, front, window, cx) && !front {
                            this.say_it_started(id, title, window, cx);
                        }
                    }
                    Err(fault) => {
                        toasts::push(told(&fault), window, cx);
                        this.say_slot_is_gone(id, &fault, cx);
                    }
                }
                this.slots.arriving.remove(&id);
                this.review_worktrees(project, false, cx);
                this.resume_the_next(window, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }

    fn say_slot_is_gone(&mut self, id: SessionId, fault: &Fault, cx: &mut Context<Self>) {
        let Some(mut session) = self
            .state
            .session(id)
            .map(|known| TaskSession::clone(known))
        else {
            return;
        };
        let why = said_in(Tongue::English, || fault.headline());
        session.does(Told::NotResumed { why });
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }
}
