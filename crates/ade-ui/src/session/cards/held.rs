use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use ade_core::wish::Weight;
use ade_core::{
    Asked, AskedKind, EventId, PermissionDecision, SessionId, TimelineItem, TraceEvent,
    TracePayload, UserReply, Wish,
};
use ade_words as say;
use gpui_kit::base::text::TextViewState;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, FocusHandle, Pixels, Subscription, Window, px};

use super::super::SessionView;
use super::body::markdown;
use super::rest::Rest;
use crate::motion::{now, turned_at};
use crate::session::reader::Reading;
use crate::tokens::{size, space};

const ROOM_SHARE: f32 = 0.36;

pub(crate) struct Held {
    pub reason: Entity<InputState>,
    pub reading: Reading,
    pub card: FocusHandle,
    pub field: FocusHandle,
    pub deny: FocusHandle,
    pub is_final: bool,
    pub room: Pixels,
    pub plan: Option<Entity<TextViewState>>,
    pub whole: bool,
    pub says: bool,
    pub said_since: Option<Instant>,
    pub measured: Rc<Cell<Measured>>,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Measured {
    pub card: Pixels,
    pub block: Pixels,
    pub content: Pixels,
}

impl Held {
    pub(crate) fn new(plan: bool, window: &mut Window, cx: &mut App) -> Self {
        let placeholder = match plan {
            true => say::cards::keep_planning_and_say(),
            false => say::cards::deny_and_say(),
        };
        Self {
            reason: cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)),
            reading: Reading::new(cx),
            card: cx.focus_handle(),
            field: cx.focus_handle(),
            deny: cx.focus_handle(),
            is_final: false,
            room: size::ASKED.px(),
            plan: None,
            whole: false,
            says: false,
            said_since: None,
            measured: Rc::default(),
        }
    }

    pub(crate) fn is_cut(&self) -> bool {
        self.measured.get().content > self.room
    }

    pub(super) fn is_drawn(&self, cx: &App) -> bool {
        let plan = self.plan.as_ref();
        plan.is_none_or(|plan| !plan.read(cx).is_parsing())
    }

    pub(crate) fn read_as_a_plan(&mut self, asked: &Asked, title: &str, cx: &mut App) {
        let text = markdown(asked);
        let text = without_its_title(&text, title).to_owned();
        let plan = self
            .plan
            .get_or_insert_with(|| {
                cx.new(|cx| TextViewState::markdown(&text, cx).hit_testable(true))
            })
            .clone();
        plan.update(cx, |plan, cx| plan.set_text(&text, cx));
    }

    pub(crate) fn fit(&mut self, plan: bool, window: &Window) {
        self.room = room(plan, window);
    }

    fn fit_beside(&mut self, feed: Pixels) {
        let Measured { card, block, .. } = self.measured.get();
        let around = if card > block && block > px(0.) {
            card - block
        } else {
            size::AROUND_ASKED.px()
        };
        self.room = (feed - around - space::S6 - space::S3).max(size::ASKED_LEAST.px());
    }

    pub(crate) fn words(&self, cx: &App) -> Option<String> {
        let words = self.reason.read(cx).value().trim().to_owned();
        (self.says && !words.is_empty()).then_some(words)
    }
}

fn without_its_title<'a>(text: &'a str, title: &str) -> &'a str {
    let told = text.trim_start();
    let (first, rest) = told.split_once('\n').unwrap_or((told, ""));
    let heading = first.trim_start_matches('#');
    let is_a_heading = heading.len() < first.len() && heading.starts_with(' ');
    let is_the_same = heading.trim().to_lowercase() == title.trim().to_lowercase();
    match is_a_heading && is_the_same && !rest.trim().is_empty() {
        true => rest.trim_start(),
        false => text,
    }
}

pub(crate) fn room(prose: bool, window: &Window) -> Pixels {
    let cap = if prose { size::PLAN } else { size::ASKED };
    cap.px().min(window.viewport_size().height * ROOM_SHARE)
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
        _subscriptions: Vec<Subscription>,
    },
    Question(Options),
}

struct Waiting {
    session: SessionId,
    hands: Hands,
    rest: Rc<Rest>,
    seen: Cell<Option<bool>>,
}

pub(in super::super) struct LastSeen {
    card: EventId,
    hands: Hands,
}

impl LastSeen {
    pub(super) fn held(&self, card: EventId) -> Option<&Held> {
        match &self.hands {
            Hands::Permission { held, .. } if self.card == card => Some(held),
            _ => None,
        }
    }

    pub(super) fn is_of(&self, card: EventId) -> bool {
        self.card == card
    }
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

    pub(super) fn rest(&self, id: EventId) -> Option<&Rc<Rest>> {
        Some(&self.0.get(&id)?.rest)
    }

    pub(in super::super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(in super::super) fn holds(&self, id: EventId) -> bool {
        self.0.contains_key(&id)
    }

    pub(in super::super) fn is_seen(&self, id: EventId) -> Option<bool> {
        self.0.get(&id)?.seen.get()
    }

    pub(in super::super) fn saw(&self, id: EventId, seen: bool) {
        if let Some(waiting) = self.0.get(&id) {
            waiting.seen.set(Some(seen));
        }
    }

    pub(super) fn rests(&self) -> impl Iterator<Item = &Rc<Rest>> {
        self.0.values().map(|waiting| &waiting.rest)
    }

    pub(super) fn show_whole(&mut self, id: EventId) -> bool {
        let Some(Hands::Permission { held, .. }) =
            self.0.get_mut(&id).map(|waiting| &mut waiting.hands)
        else {
            return false;
        };
        held.whole = !held.whole;
        held.whole
    }

    pub(super) fn turn_the_words(&mut self, id: EventId, cx: &App) -> Option<bool> {
        let hands = &mut self.0.get_mut(&id)?.hands;
        let Hands::Permission { held, .. } = hands else {
            return None;
        };
        if held.words(cx).is_some() {
            return Some(true);
        }
        held.says = !held.says;
        held.said_since = Some(turned_at(held.says, held.said_since, now(cx)));
        Some(held.says)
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

    pub(super) fn let_go(&mut self, card: EventId) -> Option<LastSeen> {
        let waiting = self.0.remove(&card)?;
        Some(LastSeen {
            card,
            hands: waiting.hands,
        })
    }

    pub(in super::super) fn forget_session(&mut self, session: SessionId) {
        self.0.retain(|_, waiting| waiting.session != session);
    }

    pub(in super::super) fn len(&self) -> usize {
        self.0.len()
    }
}

impl SessionView {
    pub fn choice(&self, question: EventId) -> Option<usize> {
        self.choices.get(&question).copied()
    }

    pub fn has_replied(&self, card: EventId) -> bool {
        self.replied.contains(&card)
    }

    pub fn waiting_cards(&self) -> usize {
        self.cards.len()
    }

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
            rest: Rc::default(),
            seen: Cell::default(),
        });
    }

    fn hold_permission(&mut self, event: &TraceEvent, window: &mut Window, cx: &mut Context<Self>) {
        let id = event.id;
        let TracePayload::Permission {
            request_id,
            tool,
            detail,
            asked,
            ..
        } = &event.payload
        else {
            return;
        };
        let plan = asked.as_ref().filter(|asked| asked.kind == AskedKind::Plan);
        let feed = self.feed.get();
        if let Some(waiting) = self.cards.0.get_mut(&id) {
            if let Hands::Permission { held, .. } = &mut waiting.hands {
                held.fit_beside(feed);
            }
            return;
        }
        let session_id = event.session_id;
        let known = self.cockpit.read(cx).state().session(session_id);
        let title = known
            .map(|session| session.title.clone())
            .unwrap_or_default();
        let mut held = Held::new(plan.is_some(), window, cx);
        held.fit_beside(feed);
        let wish = Wish::asked(tool, detail, asked.as_ref());
        held.is_final = plan.is_none() && wish.weight() == Weight::Final;
        if let Some(plan) = plan {
            held.read_as_a_plan(plan, &title, cx);
        }
        let request_id = request_id.clone();
        let subscription = cx.subscribe_in(
            &held.reason,
            window,
            move |this, _, event: &InputEvent, window, cx| {
                if !matches!(event, InputEvent::PressEnter { .. }) {
                    return;
                }
                let Some(words) = this.cards.get(id).and_then(|held| held.words(cx)) else {
                    return;
                };
                let denied = UserReply::Permission {
                    session_id,
                    request_id: request_id.clone(),
                    decision: PermissionDecision::Deny,
                    reason: Some(words),
                };
                this.reply_if_meant(id, None, denied, window, cx);
            },
        );
        let watched = cx.observe(&held.reason, |_, _, cx| cx.notify());
        let plan = held.plan.as_ref();
        let drawn = plan.map(|plan| cx.observe(plan, |_, _, cx| cx.notify()));
        let subscriptions = [subscription, watched].into_iter().chain(drawn);
        self.cards.0.insert(
            id,
            Waiting {
                session: session_id,
                hands: Hands::Permission {
                    held,
                    _subscriptions: subscriptions.collect(),
                },
                rest: Rc::default(),
                seen: Cell::default(),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;

    #[gpui_kit::test]
    fn a_long_plan_is_not_ready_before_it_is_read(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let cx = cx.add_empty_window();
        let step = "Move one more screen to the new tokens.\n\n";
        let plan = Asked::new(AskedKind::Plan, &step.repeat(200));
        let mut held = cx.update(|window, cx| {
            let mut held = Held::new(true, window, cx);
            held.read_as_a_plan(&plan, "", cx);
            held
        });
        cx.update(|_, cx| assert!(!held.is_drawn(cx), "nothing of it can be read yet"));
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert!(held.is_drawn(cx));
            held.read_as_a_plan(&plan, "", cx);
            assert!(held.is_drawn(cx), "the same plan is not read again");
        });
    }

    #[test]
    fn a_plan_does_not_repeat_the_name_of_its_session() {
        let plan = "# Uneven splits\n\n1. Read\n2. Write";
        assert_eq!(
            without_its_title(plan, "uneven splits"),
            "1. Read\n2. Write"
        );
        for other in ["Receipts", ""] {
            assert_eq!(without_its_title(plan, other), plan);
        }
        assert_eq!(without_its_title("# Only this", "Only this"), "# Only this");
        assert_eq!(without_its_title("#tag\nmore", "tag"), "#tag\nmore");
    }
}
