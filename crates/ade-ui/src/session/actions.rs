use ade_core::{EventId, PermissionDecision, UserReply};
use gpui_kit::{Context, Window};

use super::SessionView;
use crate::motion::{now, turned_at};
use crate::phone::told;
use crate::tips::{self, Tip};
use crate::toasts;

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
        self.walks_the_calls();
        self.folds.turn(key, opens, cx);
        if ix < self.list.item_count() {
            self.goes_elsewhere();
            self.list.remeasure_items(ix..ix + 1);
        }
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
        let open = !self.tasks_open();
        let at = now(cx);
        self.tasks_since = Some(turned_at(open, self.tasks_since, at));
        self.tasks_open = Some(open);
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
        let is_a_decision = matches!(reply, UserReply::Permission { .. });
        let goes_auto = matches!(
            reply,
            UserReply::Permission {
                decision: PermissionDecision::AllowInAuto,
                ..
            }
        );
        let session = reply.session_id();
        if self.cockpit.read(cx).is_answered_already(&reply) {
            return toasts::push(told::already_answered(), window, cx);
        }
        let is_a_hint_followed = is_a_decision && tips::due(&self.cockpit, cx) == Some(Tip::Answer);
        if self.cockpit.read(cx).reply(reply) {
            if is_a_hint_followed {
                tips::did(Tip::Answer, cx);
            }
            if goes_auto {
                self.cockpit
                    .update(cx, |cockpit, _| cockpit.waits_for_auto(session));
            }
            self.replied.insert(card);
            self.give_back(card, window, cx);
            cx.notify();
        }
    }
}
