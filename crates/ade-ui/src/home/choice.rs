use std::rc::Rc;

use ade_core::{QuestionAnswer, SessionId, UserReply};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, Entity, Role, SharedString, TestSupportExt, Window, div,
};

use super::held::{Held, Sent};
use super::wants::Choice;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::now;
use crate::session::cards::{aimed, not_yet, watched};
use crate::tokens::{Type, home, press, radius, size, space};
use crate::widgets::row_icon;
use crate::words::Words as _;

const IN_THE_CHAT: &str = "Answer in the chat";

pub(super) struct Options<'a> {
    pub(super) held: &'a Entity<Held>,
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) session: SessionId,
    pub(super) choice: &'a Choice,
}

impl Options<'_> {
    fn answer(
        &self,
        index: usize,
        cx: &mut App,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let card = self.choice.card;
        let rest = self.held.update(cx, |held, _| held.rest(card));
        let (held, cockpit) = (self.held.clone(), self.cockpit.clone());
        let (session, request) = (self.session, self.choice.request.clone());
        move |click, _, cx| {
            let at = now(cx);
            let is_new = held.read(cx).sent.is_none_or(|sent| sent.card != card);
            if !is_new || !rest.is_meant(Some(click), at) {
                return;
            }
            let reply = UserReply::Question {
                session_id: session,
                request_id: request.clone(),
                answer: QuestionAnswer::Chosen { index },
            };
            if !cockpit.read(cx).reply(reply) {
                cockpit.update(cx, |cockpit, cx| cockpit.open_session(session, cx));
                return;
            }
            held.update(cx, |held, cx| {
                held.sent = Some(Sent { card, index, at });
                cx.notify();
            });
        }
    }

    pub(super) fn drawn(&self, window: &mut Window, cx: &mut App) -> Div {
        let Choice { card, options, .. } = self.choice;
        let rest = self.held.update(cx, |held, _| held.rest(*card));
        let sent = self.held.read(cx).sent.filter(|sent| sent.card == *card);
        let ready = rest.share(now(cx));
        if ready < 1.0 {
            window.request_animation_frame();
        }
        let rows = options.iter().enumerate().map(|(index, label)| {
            let hover = fill::pressed(cx);
            option(label, sent.map(|sent| sent.index == index), cx)
                .id(ids::home_option(self.session, index))
                .role(Role::Button)
                .aria_label(SharedString::from(label.clone()))
                .aria_position_in_set(index + 1)
                .aria_size_of_set(options.len())
                .when(sent.is_none(), |row| {
                    row.cursor_pointer()
                        .hover(move |row| row.bg(hover))
                        .keyboard_stop(cx)
                })
                .on_click(self.answer(index, cx))
                .test_support()
                .into_any_element()
        });
        let rows: Vec<AnyElement> = rows.collect();
        let (opened, session) = (self.cockpit.clone(), self.session);
        let chat = Button::new(ids::HOME_ASK_REST)
            .label(IN_THE_CHAT)
            .word(cx.theme().muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(move |_, _, cx| {
                opened.update(cx, |cockpit, cx| cockpit.open_session(session, cx));
            });
        let rows = v_flex()
            .relative()
            .w_full()
            .gap(space::S1)
            .opacity(not_yet(ready))
            .child(watched(&rest))
            .capture_any_mouse_down(aimed(&Rc::clone(&rest)))
            .children(rows);
        v_flex()
            .w_full()
            .max_w(home::ASKED)
            .pt(space::S4)
            .child(rows)
            .child(h_flex().pt(space::S2).child(chat))
    }
}

fn option(label: &str, chosen: Option<bool>, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .min_h(size::ROW_XL)
        .px(space::S4)
        .py(space::S2)
        .gap(space::S3)
        .rounded(radius::LG)
        .bg(match chosen {
            Some(true) => fill::pressed(cx),
            _ => fill::card(cx),
        })
        .type_body()
        .when(chosen == Some(false), |row| row.text_color(fill::idle(cx)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(SharedString::from(label.to_owned())),
        )
        .children(
            (chosen == Some(true)).then(|| row_icon(IconName::Check).text_color(theme.foreground)),
        )
}
