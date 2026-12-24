use ade_core::{EventId, UserReply};
use gpui_kit::{Context, Window};

use super::SessionView;

impl SessionView {
    pub fn is_expanded(&self, key: EventId) -> bool {
        self.expanded.contains(&key)
    }

    pub(super) fn toggle(&mut self, key: EventId, ix: usize, cx: &mut Context<Self>) {
        let opens = !self.expanded.remove(&key);
        if opens {
            self.expanded.insert(key);
        }
        self.walk.stand(key.into());
        self.folds.turn(key, opens, cx);
        self.list.pause_following_tail();
        self.list.remeasure_items(ix..ix + 1);
        cx.notify();
    }

    pub(super) fn choose(&mut self, question: EventId, option: usize, cx: &mut Context<Self>) {
        if self.replied.contains(&question) {
            return;
        }
        self.choices.insert(question, option);
        cx.notify();
    }

    pub fn tasks_open(&self) -> bool {
        self.tasks_open.unwrap_or(false)
    }

    pub(super) fn toggle_tasks(&mut self, cx: &mut Context<Self>) {
        self.tasks_open = Some(!self.tasks_open());
        cx.notify();
    }

    pub(super) fn reply(
        &mut self,
        card: EventId,
        reply: UserReply,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.replied.contains(&card) {
            return;
        }
        if self.cockpit.read(cx).reply(reply) {
            self.replied.insert(card);
            self.give_back(card, window, cx);
            cx.notify();
        }
    }
}
