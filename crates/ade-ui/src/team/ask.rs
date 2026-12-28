use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::team::Entry;
use ade_core::wish::Consequence;
use ade_core::{
    AskedKind, EventId, PermissionDecision, Picture, SessionId, TraceEvent, TracePayload,
    UserReply, Wish,
};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, FontWeight, Pixels, SharedString, TestSupportExt, Window,
    canvas, div,
};

use super::TeamView;
use super::who::{Cast, mark};
use crate::fill;
use crate::ids;
use crate::motion::now;
use crate::session::cards::{Rest, aimed, not_yet, waits, watched};
use crate::surface::{Card as _, beneath_what_waits};
use crate::tokens::{Type, face, press, radius, sheet, size, space, team};
use crate::widgets::{Idle as _, mono};
use crate::words::Words as _;

const ALLOW: &str = "allow";
const DENY: &str = "deny";

struct Asked {
    session: SessionId,
    request: String,
    title: String,
    text: String,
    follows: Vec<Consequence>,
    is_plain: bool,
}

fn read(event: &TraceEvent) -> Option<Asked> {
    let (request, title, text, follows, is_plain) = match &event.payload {
        TracePayload::Permission {
            request_id,
            tool,
            detail,
            asked,
            decision: None,
            ..
        } => {
            let asked = asked.as_ref();
            let text = asked.map_or(detail.as_str(), |asked| asked.text.as_str());
            let wish = Wish::asked(tool, detail, asked);
            let is_plain = asked.is_some_and(|asked| {
                let is_command = asked.kind == AskedKind::Command;
                is_command && asked.hidden == 0 && asked.notes.is_empty() && !asked.in_terminal
            });
            (
                request_id,
                wish.wants(),
                text,
                wish.consequences(),
                is_plain && wish.may_be_allowed_beside_the_chat(),
            )
        }
        TracePayload::Question {
            request_id,
            question,
            answer: None,
            ..
        } => (
            request_id,
            say::team::asks_you().to_owned(),
            question.as_str(),
            Vec::new(),
            false,
        ),
        _ => return None,
    };
    Some(Asked {
        session: event.session_id,
        request: request.clone(),
        title,
        text: ade_core::asked::revealed(text.trim_end()).into_owned(),
        follows,
        is_plain,
    })
}

fn is_shown_whole(text: &str, width: Pixels, window: &Window, cx: &App) -> bool {
    let mut style = window.text_style();
    style.font_family = cx.theme().mono_font_family.clone();
    style.font_weight = FontWeight::NORMAL;
    let run = style.to_run(text.len());
    let system = window.text_system();
    let lines = system.shape_text(
        text.to_owned().into(),
        face::META.px(),
        &[run],
        Some(width),
        None,
    );
    lines.is_ok_and(|lines| {
        let drawn = lines.iter().map(|line| line.wrap_boundaries().len() + 1);
        drawn.sum::<usize>() <= team::ASKED_LINES
    })
}

#[derive(Default)]
struct Guard {
    rest: Rc<Rest>,
    width: Cell<Option<Pixels>>,
    is_in_sight: Cell<bool>,
}

impl Guard {
    fn of(card: EventId, window: &mut Window, cx: &mut App) -> Rc<Self> {
        let key = ids::team_ask(card, "guard");
        let held = window.use_keyed_state(key, cx, |_, _| Rc::new(Self::default()));
        Rc::clone(held.read(cx))
    }

    fn shows_whole(&self, text: &str, window: &Window, cx: &App) -> bool {
        let width = self.width.get().filter(|_| self.is_in_sight.get());
        let room = width.map(|width| width - space::S3 * 2.);
        room.is_some_and(|room| is_shown_whole(text, room, window, cx))
    }

    fn measures(self: &Rc<Self>) -> impl IntoElement + use<> {
        let guard = Rc::clone(self);
        canvas(
            move |bounds, window, cx| {
                let width = Some(bounds.size.width);
                let window_ends = window.viewport_size().height;
                let is_in_sight = bounds.top() >= Pixels::ZERO && bounds.bottom() <= window_ends;
                let was_in_sight = guard.is_in_sight.replace(is_in_sight);
                if guard.width.replace(width) != width || was_in_sight != is_in_sight {
                    window.defer(cx, |window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}

impl TeamView {
    fn answer(
        &mut self,
        (card, guard, text): (EventId, &Guard, &str),
        (session_id, request_id): (SessionId, String),
        decision: PermissionDecision,
        click: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_seen = guard.shows_whole(text, window, cx);
        if !is_seen || !guard.rest.is_meant(Some(click), now(cx)) {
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

    pub(super) fn tools_asked_for(&self, picture: &Picture, cx: &App) -> HashMap<EventId, String> {
        let state = self.cockpit.read(cx).state();
        let Some(told) = self.shown.and_then(|shown| state.timeline(shown)) else {
            return HashMap::new();
        };
        let everyone = std::iter::once(&picture.main).chain(&picture.members);
        let open = everyone.flat_map(|member| member.asks());
        let tools = open.filter_map(|ask| match &told.event(ask.id)?.payload {
            TracePayload::Permission { tool, .. } => Some((ask.id, tool.clone())),
            _ => None,
        });
        tools.collect()
    }

    pub(super) fn shown_beside(&self, picture: &Picture, cx: &App) -> Option<EventId> {
        let everyone = std::iter::once(&picture.main).chain(&picture.members);
        if self.cockpit.read(cx).panel_is_apart() {
            return None;
        }
        let hides_the_chat = self.cockpit.read(cx).team_is_whole();
        let session = self.session.read(cx);
        let open = everyone.flat_map(|member| member.asks());
        let open = open.filter(|ask| hides_the_chat || !session.shows_card(ask.id));
        open.min_by_key(|ask| ask.from).map(|ask| ask.id)
    }

    pub(super) fn asks(
        &mut self,
        (picture, cast): (&Picture, &Cast),
        beside: Option<EventId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let mut everyone = std::iter::once(&picture.main).chain(&picture.members);
        let session = self.session.read(cx);
        let mut asked = everyone.clone().flat_map(|member| member.asks());
        let hides_the_chat = self.cockpit.read(cx).team_is_whole();
        let leads = hides_the_chat || !asked.any(|ask| session.shows_card(ask.id));
        let (member, ask) = everyone.find_map(|member| {
            let mut asks = member.asks().iter();
            let ask = asks.find(|ask| Some(ask.id) == beside)?;
            Some((member, ask))
        })?;
        let sign = mark(member, size::TITLE_LINE.px(), cx);
        let name = cast.name(member.key());
        self.ask_card((ask, leads), sign, &name, window, cx)
    }

    fn ask_card(
        &mut self,
        (ask, leads): (&Entry, bool),
        sign: AnyElement,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = ask.id;
        let guard = Guard::of(id, window, cx);
        let rest = Rc::clone(&guard.rest);
        let state = self.cockpit.read(cx).state();
        let event = state.timeline(self.shown?)?.event(id)?.clone();
        let asked = read(&event)?;
        let is_sent = self.session.read(cx).has_replied(id);
        let ready = rest.share(now(cx));
        if ready < 1.0 {
            window.request_animation_frame();
        }
        let text = SharedString::from(asked.text);
        let is_measured = guard.width.get().is_some();
        let is_whole = asked.is_plain && guard.shows_whole(&text, window, cx);
        let request = (asked.session, asked.request.clone());
        let button = |(id_of, word): (&'static str, &'static str), decision: PermissionDecision| {
            let (request, text, guard) = (request.clone(), text.clone(), Rc::clone(&guard));
            Button::new(ids::team_ask(id, id_of))
                .label(word)
                .on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
                    let card = (id, &*guard, &*text);
                    this.answer(card, request.clone(), decision, click, window, cx);
                }))
        };
        let ink = cx.theme().foreground;
        let in_the_chat = Button::new(ids::team_ask(id, "chat"))
            .label(say::team::read_in_the_chat())
            .on_click(cx.listener(move |this, _, window, cx| this.show_card(id, window, cx)));
        let answers = match is_whole {
            true => h_flex()
                .gap(space::S2)
                .opacity(not_yet(ready))
                .child(
                    button((ALLOW, say::team::allow()), PermissionDecision::AllowOnce)
                        .first(leads, is_sent, cx)
                        .min_w(press::ANSWER),
                )
                .child(
                    button((DENY, say::team::deny()), PermissionDecision::Deny)
                        .offered(ink, cx)
                        .idle(cx, is_sent),
                )
                .child(in_the_chat.word(cx.theme().muted_foreground, cx)),
            false => h_flex().child(in_the_chat.first(leads, false, cx)),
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
            .map(|card| match is_sent {
                true => card.slip(cx).child(waits(false, cx)),
                false => card.child(beneath_what_waits(ids::WAITING_CARD, radius::LG, true, cx)),
            })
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
                                    .type_meta()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(SharedString::from(asked.title)),
                            )
                            .children(asked.follows.into_iter().map(|what| {
                                let ink = match what.is_quiet() {
                                    true => cx.theme().muted_foreground,
                                    false => cx.theme().foreground,
                                };
                                div().type_meta().text_color(ink).child(what.said())
                            })),
                    ),
            )
            .child(
                mono(text, cx)
                    .relative()
                    .w_full()
                    .px(space::S3)
                    .py(space::S2)
                    .rounded(radius::MD)
                    .bg(fill::inset(cx))
                    .text_ellipsis()
                    .line_clamp(team::ASKED_LINES)
                    .child(guard.measures()),
            )
            .child(answers.when(!is_measured, |row| row.opacity(0.0)))
            .child(watched(&rest))
            .capture_any_mouse_down(aimed(&rest))
            .test_support();
        Some(card.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, px};

    use super::*;

    #[gpui_kit::test]
    fn what_was_not_measured_or_does_not_fit_is_not_shown_whole(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let cx = cx.add_empty_window();
        let long = "a word or two ".repeat(200);
        cx.update(|window, cx| {
            let guard = Guard::default();
            assert!(!guard.shows_whole("ls", window, cx), "nobody measured it");
            guard.width.set(Some(px(300.)));
            assert!(!guard.shows_whole("ls", window, cx), "it is out of sight");
            guard.is_in_sight.set(true);
            assert!(guard.shows_whole("ls", window, cx));
            assert!(!guard.shows_whole(&long, window, cx));
        });
    }
}
