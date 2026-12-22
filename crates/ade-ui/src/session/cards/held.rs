use std::collections::HashMap;

use ade_core::{
    Asked, EventId, PermissionDecision, SessionId, TimelineItem, TraceEvent, TracePayload,
    UserReply,
};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, FocusHandle, Pixels, Subscription, Window};

use super::super::SessionView;
use crate::session::reader::Reading;
use crate::status::agent_name;
use crate::tokens::{size, space};

const ROOM_SHARE: f32 = 0.36;

pub(crate) struct Held {
    pub reason: Entity<InputState>,
    pub reading: Reading,
    pub card: FocusHandle,
    pub field: FocusHandle,
    pub room: Pixels,
}

impl Held {
    pub(crate) fn new(agent: &str, window: &mut Window, cx: &mut App) -> Self {
        let placeholder = format!("Tell {agent} what to do instead (optional)");
        Self {
            reason: cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)),
            reading: Reading::new(cx),
            card: cx.focus_handle(),
            field: cx.focus_handle(),
            room: size::ASKED,
        }
    }

    pub(crate) fn fit(&mut self, plan: bool, window: &Window) {
        self.room = whole_lines(room(plan, window), plan);
    }

    fn fit_beside(&mut self, asked: Option<&Asked>, plan: bool, feed: Pixels, window: &Window) {
        let warned = asked.map_or(0, |asked| asked.notes.len() + usize::from(asked.hidden > 0));
        let around = size::AROUND_ASKED + size::ROW_TWO * warned as f32;
        let room = room(plan, window).min((feed - around).max(size::ASKED_LEAST));
        self.room = whole_lines(room, plan);
    }

    pub(crate) fn words(&self, cx: &App) -> Option<String> {
        let words = self.reason.read(cx).value().trim().to_owned();
        (!words.is_empty()).then_some(words)
    }
}

fn whole_lines(room: Pixels, prose: bool) -> Pixels {
    if prose {
        return room;
    }
    let lines = ((room - space::S2) / size::CODE_LINE).floor();
    space::S2 + size::CODE_LINE * lines
}

pub(crate) fn room(prose: bool, window: &Window) -> Pixels {
    let cap = if prose { size::PLAN } else { size::ASKED };
    cap.min(window.viewport_size().height * ROOM_SHARE)
}

pub(super) struct Options {
    pub card: FocusHandle,
    pub options: Vec<FocusHandle>,
}

impl Options {
    fn new(count: usize, cx: &App) -> Self {
        Self {
            card: cx.focus_handle(),
            options: (0..count).map(|_| cx.focus_handle()).collect(),
        }
    }
}

enum Hands {
    Permission {
        held: Held,
        _subscriptions: [Subscription; 2],
    },
    Question(Options),
}

struct Waiting {
    session: SessionId,
    hands: Hands,
}

#[derive(Default)]
pub(in super::super) struct HeldCards(HashMap<EventId, Waiting>);

impl HeldCards {
    pub(super) fn get(&self, id: EventId) -> Option<&Held> {
        match &self.0.get(&id)?.hands {
            Hands::Permission { held, .. } => Some(held),
            Hands::Question(_) => None,
        }
    }

    pub(super) fn options(&self, id: EventId) -> Option<&Options> {
        match &self.0.get(&id)?.hands {
            Hands::Permission { .. } => None,
            Hands::Question(options) => Some(options),
        }
    }

    pub(super) fn card(&self, id: EventId) -> Option<&FocusHandle> {
        Some(match &self.0.get(&id)?.hands {
            Hands::Permission { held, .. } => &held.card,
            Hands::Question(options) => &options.card,
        })
    }

    pub(super) fn of(&self, session: SessionId) -> impl Iterator<Item = EventId> + '_ {
        self.0
            .iter()
            .filter(move |(_, waiting)| waiting.session == session)
            .map(|(id, _)| *id)
    }

    pub(super) fn forget(&mut self, card: EventId) {
        self.0.remove(&card);
    }

    pub(in super::super) fn forget_session(&mut self, session: SessionId) {
        self.0.retain(|_, waiting| waiting.session != session);
    }

    pub(in super::super) fn len(&self) -> usize {
        self.0.len()
    }
}

impl SessionView {
    pub(in super::super) fn hold(
        &mut self,
        item: &TimelineItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match item {
            TimelineItem::Permission(event) if event.awaits_user() => {
                self.hold_permission(event, window, cx);
            }
            TimelineItem::Question(event) if event.awaits_user() => self.hold_question(event, cx),
            _ => {}
        }
    }

    fn hold_question(&mut self, event: &TraceEvent, cx: &App) {
        let TracePayload::Question { options, .. } = &event.payload else {
            return;
        };
        self.cards.0.entry(event.id).or_insert_with(|| Waiting {
            session: event.session_id,
            hands: Hands::Question(Options::new(options.len(), cx)),
        });
    }

    fn hold_permission(&mut self, event: &TraceEvent, window: &mut Window, cx: &mut Context<Self>) {
        let id = event.id;
        let TracePayload::Permission {
            request_id,
            tool,
            asked,
            ..
        } = &event.payload
        else {
            return;
        };
        let plan = super::face::is_plan(tool);
        let (asked, feed) = (asked.as_ref(), self.feed.get());
        if let Some(waiting) = self.cards.0.get_mut(&id) {
            if let Hands::Permission { held, .. } = &mut waiting.hands {
                held.fit_beside(asked, plan, feed, window);
            }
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
        held.fit_beside(asked, plan, feed, window);
        let request_id = request_id.clone();
        let subscription = cx.subscribe_in(
            &held.reason,
            window,
            move |this, reason, event: &InputEvent, window, cx| {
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
                this.reply(id, denied, window, cx);
            },
        );
        let watched = cx.observe(&held.reason, |_, _, cx| cx.notify());
        self.cards.0.insert(
            id,
            Waiting {
                session: session_id,
                hands: Hands::Permission {
                    held,
                    _subscriptions: [subscription, watched],
                },
            },
        );
    }
}
