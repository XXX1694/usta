use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::{EventId, PermissionDecision, TimelineItem, TracePayload, UserReply};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, FocusHandle, Pixels, ScrollHandle, Subscription, Window};

use super::super::SessionView;
use crate::status::agent_name;
use crate::tokens::size;

const ROOM_SHARE: f32 = 0.36;

pub(crate) struct Held {
    pub reason: Entity<InputState>,
    pub scroll: ScrollHandle,
    pub reading: FocusHandle,
    pub card: FocusHandle,
    pub room: Pixels,
    pub wheeled: Rc<Cell<Pixels>>,
}

impl Held {
    pub(crate) fn new(agent: &str, window: &mut Window, cx: &mut App) -> Self {
        let placeholder = format!("Tell {agent} what to do instead (optional)");
        Self {
            reason: cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)),
            scroll: ScrollHandle::new(),
            reading: cx.focus_handle().tab_stop(true),
            card: cx.focus_handle(),
            room: size::ASKED,
            wheeled: Rc::default(),
        }
    }

    pub(crate) fn fit(&mut self, plan: bool, window: &Window) {
        let cap = if plan { size::PLAN } else { size::ASKED };
        self.room = cap.min(window.viewport_size().height * ROOM_SHARE);
    }

    pub(crate) fn words(&self, cx: &App) -> Option<String> {
        let words = self.reason.read(cx).value().trim().to_owned();
        (!words.is_empty()).then_some(words)
    }
}

pub(crate) struct Waiting {
    pub held: Held,
    _subscription: Subscription,
}

fn waiting_permission(item: &TimelineItem) -> Option<EventId> {
    match item {
        TimelineItem::Permission(event) => matches!(
            event.payload,
            TracePayload::Permission { decision: None, .. }
        )
        .then_some(event.id),
        _ => None,
    }
}

#[derive(Default)]
pub(in super::super) struct HeldCards(HashMap<EventId, Waiting>);

impl HeldCards {
    pub(super) fn get(&self, id: EventId) -> Option<&Held> {
        self.0.get(&id).map(|waiting| &waiting.held)
    }
}

impl SessionView {
    pub(crate) fn reach_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.cockpit.read(cx).state();
        let waiting = self
            .cockpit
            .read(cx)
            .shown_session()
            .and_then(|session| state.timeline(session))
            .and_then(|timeline| {
                timeline
                    .items()
                    .iter()
                    .rev()
                    .find_map(|item| Some((waiting_permission(item)?, item.clone())))
            });
        let Some((id, item)) = waiting else {
            return;
        };
        self.hold(&item, window, cx);
        if let Some(held) = self.cards.get(id) {
            window.focus(&held.reading, cx);
        }
    }

    pub(in super::super) fn hold(
        &mut self,
        item: &TimelineItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let TimelineItem::Permission(event) = item else {
            return;
        };
        let id = event.id;
        let TracePayload::Permission {
            request_id,
            tool,
            decision: None,
            ..
        } = &event.payload
        else {
            self.cards.0.remove(&id);
            return;
        };
        let plan = super::face::is_plan(tool);
        if let Some(waiting) = self.cards.0.get_mut(&id) {
            waiting.held.fit(plan, window);
            return;
        }
        let session_id = event.session_id;
        let agent = self
            .cockpit
            .read(cx)
            .state()
            .session(session_id)
            .map_or("the agent", |session| agent_name(session.agent));
        let mut held = Held::new(agent, window, cx);
        held.fit(plan, window);
        let request_id = request_id.clone();
        let subscription =
            cx.subscribe(&held.reason, move |this, reason, event: &InputEvent, cx| {
                if !matches!(event, InputEvent::PressEnter { .. }) {
                    return;
                }
                let words = reason.read(cx).value().trim().to_owned();
                if words.is_empty() {
                    return;
                }
                let denied = UserReply::Permission {
                    session_id,
                    request_id: request_id.clone(),
                    decision: PermissionDecision::Deny,
                    reason: Some(words),
                };
                this.reply(id, denied, cx);
            });
        self.cards.0.insert(
            id,
            Waiting {
                held,
                _subscription: subscription,
            },
        );
    }
}
