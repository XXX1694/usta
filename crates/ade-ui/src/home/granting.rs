use std::rc::Rc;

use ade_core::{PermissionDecision, UserReply};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Div, Window, div};

use super::answering::Asker;
use super::ask::to_the_chat;
use super::wants::Grant;
use crate::fill;
use crate::ids;
use crate::motion::now;
use crate::session::cards::{aimed, not_yet, watched};
use crate::tokens::{Type, leaf, press, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

const ANSWERS: [PermissionDecision; 2] = [PermissionDecision::AllowOnce, PermissionDecision::Deny];

pub(super) fn told(index: usize, cx: &App) -> Div {
    let (icon, told) = match index {
        0 => (IconName::Check, say::cards::allowed()),
        _ => (IconName::X, say::cards::denied()),
    };
    h_flex()
        .absolute()
        .inset_0()
        .gap(space::S2)
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(inline_icon(icon))
        .child(told)
}

impl Asker<'_> {
    pub(super) fn granted(
        &self,
        grant: &Grant,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let answering = Rc::new(self.answering(grant.card, ANSWERS.len(), cx));
        let sent = self.held.read(cx).sent;
        let sent = sent.filter(|sent| sent.card == grant.card);
        let ready = answering.rest().share(now(cx));
        if ready < 1.0 && sent.is_none() {
            window.request_animation_frame();
        }
        let press = |index: usize| {
            let answering = Rc::clone(&answering);
            let reply = UserReply::Permission {
                session_id: self.session,
                request_id: grant.request.clone(),
                decision: ANSWERS[index],
                reason: None,
            };
            move |click: &ClickEvent, window: &mut Window, cx: &mut App| {
                if answering.is_whole_or_comes_whole(cx) {
                    answering.send(reply.clone(), index, Some(click), window, cx);
                }
            }
        };
        let focus = |index: usize| answering.focuses()[index].clone();
        let allow = Button::new(ids::home_grant(self.session, "allow"))
            .label(say::cards::allow())
            .track_focus(&focus(0))
            .commit(sent.is_some(), cx)
            .min_w(leaf::ACTION)
            .on_click(press(0));
        let deny = Button::new(ids::home_grant(self.session, "deny"))
            .label(say::cards::deny())
            .track_focus(&focus(1))
            .word(cx.theme().foreground, cx)
            .on_click(press(1));
        let chat = to_the_chat(ids::HOME_ASK_CHAT.into(), self.cockpit, self.session)
            .label(say::home::open_the_chat())
            .word(cx.theme().muted_foreground, cx)
            .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)));
        let row = h_flex()
            .relative()
            .gap(press::TIGHT)
            .opacity(not_yet(ready))
            .child(watched(answering.rest()))
            .capture_any_mouse_down(aimed(answering.rest()))
            .children([allow, deny, chat])
            .when(sent.is_some(), |row| row.invisible());
        div()
            .relative()
            .pt(space::S3)
            .child(row)
            .children(sent.map(|sent| told(sent.index, cx).top(space::S3)))
    }
}
