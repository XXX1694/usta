use std::collections::HashSet;
use std::rc::Rc;

use ade_core::team::Entry;
use ade_core::{
    AskedKind, EventId, PermissionDecision, Picture, SessionId, TraceEvent, TracePayload, UserReply,
};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, Context, SharedString, TestSupportExt, Window, div};

use super::TeamView;
use super::who::{Cast, mark};
use crate::fill;
use crate::ids;
use crate::motion::now;
use crate::session::cards::{Rest, aimed, not_yet, waits, watched, wish};
use crate::surface::Card as _;
use crate::tokens::{Type, press, radius, sheet, size, space, team};
use crate::widgets::{Idle as _, mono};
use crate::words::Words as _;

const ALLOW: &str = "Allow";
const DENY: &str = "Deny";
const IN_THE_CHAT: &str = "Read it in the chat";
const ASKS: &str = "asks you something";

struct Asked {
    session: SessionId,
    request: String,
    title: String,
    text: String,
    is_whole: bool,
}

fn read(event: &TraceEvent) -> Option<Asked> {
    let (request, title, text, is_whole) = match &event.payload {
        TracePayload::Permission {
            request_id,
            tool,
            detail,
            asked,
            decision: None,
        } => {
            let asked = asked.as_ref();
            let text = asked.map_or(detail.as_str(), |asked| asked.text.as_str());
            let is_plain = asked.is_some_and(|asked| {
                let is_command = asked.kind == AskedKind::Command;
                is_command && asked.hidden == 0 && asked.notes.is_empty() && !asked.in_terminal
            });
            let fits = text.lines().count() <= team::ASKED_LINES;
            (request_id, wish(tool), text, is_plain && fits)
        }
        TracePayload::Question {
            request_id,
            question,
            answer: None,
            ..
        } => (request_id, ASKS.to_owned(), question.as_str(), false),
        _ => return None,
    };
    Some(Asked {
        session: event.session_id,
        request: request.clone(),
        title,
        text: ade_core::asked::revealed(text.trim_end()).into_owned(),
        is_whole,
    })
}

impl TeamView {
    fn rest_of(&mut self, card: EventId) -> Rc<Rest> {
        Rc::clone(self.rests.entry(card).or_default())
    }

    fn answer(
        &mut self,
        card: EventId,
        (session_id, request_id): (SessionId, String),
        decision: PermissionDecision,
        click: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rest = self.rest_of(card);
        if !rest.is_meant(Some(click), now(cx)) {
            return;
        }
        let reply = UserReply::Permission {
            session_id,
            request_id,
            decision,
            reason: None,
        };
        self.session.update(cx, |session, cx| {
            session.answer_from_beside(card, reply, window, cx);
        });
        cx.notify();
    }

    pub(super) fn shown_beside(&mut self, picture: &Picture, cx: &App) -> HashSet<EventId> {
        let everyone = std::iter::once(&picture.main).chain(&picture.members);
        let open = everyone.flat_map(|member| member.asks()).map(|ask| ask.id);
        let open: Vec<EventId> = open.collect();
        self.rests.retain(|card, _| open.contains(card));
        let session = self.session.read(cx);
        let out_of_sight = open.into_iter().filter(|ask| !session.shows_card(*ask));
        out_of_sight.collect()
    }

    pub(super) fn asks(
        &mut self,
        (picture, cast): (&Picture, &Cast),
        beside: &HashSet<EventId>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let everyone = std::iter::once(&picture.main).chain(&picture.members);
        let open: Vec<_> = everyone
            .flat_map(|member| member.asks().iter().map(move |ask| (member, ask)))
            .filter(|(_, ask)| beside.contains(&ask.id))
            .collect();
        let mut cards = Vec::new();
        for (member, ask) in open {
            let sign = mark(member, size::TITLE_LINE, cx);
            let name = cast.name(member.key());
            cards.extend(self.ask_card(ask, sign, &name, window, cx));
        }
        cards
    }

    fn ask_card(
        &mut self,
        ask: &Entry,
        sign: AnyElement,
        name: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = ask.id;
        let rest = self.rest_of(id);
        let state = self.cockpit.read(cx).state();
        let event = state.timeline(self.shown?)?.event(id)?.clone();
        let asked = read(&event)?;
        let is_sent = self.session.read(cx).has_replied(id);
        let ready = rest.share(now(cx));
        if ready < 1.0 {
            window.request_animation_frame();
        }
        let request = (asked.session, asked.request.clone());
        let button = |word: &'static str, decision: PermissionDecision| {
            let request = request.clone();
            Button::new(ids::team_ask(id, word))
                .label(word)
                .on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
                    this.answer(id, request.clone(), decision, click, window, cx);
                }))
        };
        let ink = cx.theme().foreground;
        let in_the_chat = Button::new(ids::team_ask(id, "chat"))
            .label(IN_THE_CHAT)
            .on_click(cx.listener(move |this, _, window, cx| this.show_card(id, window, cx)));
        let answers = match asked.is_whole {
            true => h_flex()
                .gap(space::S2)
                .opacity(not_yet(ready))
                .child(
                    button(ALLOW, PermissionDecision::AllowOnce)
                        .commit(is_sent, cx)
                        .min_w(press::ANSWER),
                )
                .child(
                    button(DENY, PermissionDecision::Deny)
                        .offered(ink, cx)
                        .idle(cx, is_sent),
                )
                .child(in_the_chat.word(cx.theme().muted_foreground, cx)),
            false => h_flex().child(in_the_chat.commit(false, cx)),
        };
        let card = v_flex()
            .id(ids::team_ask(id, "card"))
            .relative()
            .flex_none()
            .w_full()
            .mt(space::S3)
            .pl(sheet::SLIP)
            .pr(space::S4)
            .py(space::S4)
            .gap(space::S3)
            .slip(cx)
            .child(waits(!is_sent, cx))
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(space::S2)
                    .child(sign)
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .type_body()
                                    .font_semibold()
                                    .child(SharedString::from(name.to_owned())),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .type_meta()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(SharedString::from(asked.title)),
                            ),
                    ),
            )
            .child(
                mono(asked.text, cx)
                    .w_full()
                    .px(space::S3)
                    .py(space::S2)
                    .rounded(radius::MD)
                    .bg(fill::inset(cx))
                    .text_ellipsis()
                    .line_clamp(team::ASKED_LINES),
            )
            .child(answers)
            .child(watched(&rest))
            .capture_any_mouse_down(aimed(&rest))
            .test_support();
        Some(card.into_any_element())
    }
}
