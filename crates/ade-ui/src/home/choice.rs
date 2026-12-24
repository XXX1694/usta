use ade_core::{QuestionAnswer, SessionId, UserReply};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, Entity, KeyDownEvent, Role, SharedString, TestSupportExt,
    Window, div,
};

use super::held::{Held, Sent};
use super::keys::{Keys, Spot};
use super::wants::Choice;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::now;
use crate::session::cards::{aimed, not_yet, watched};
use crate::tokens::{Type, radius, size, space};
use crate::widgets::row_icon;

pub(super) struct Options<'a> {
    pub(super) held: &'a Entity<Held>,
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) session: SessionId,
    pub(super) choice: &'a Choice,
    pub(super) question: &'a str,
    pub(super) keys: &'a Keys,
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
        let keys = self.keys.clone();
        move |click, window, cx| {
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
            let options = held.read(cx).focuses().iter();
            let has_the_keyboard = options.clone().any(|option| option.is_focused(window));
            held.update(cx, |held, cx| {
                held.sent = Some(Sent { card, index, at });
                if has_the_keyboard {
                    held.goes_on_from(session);
                }
                cx.notify();
            });
            if has_the_keyboard {
                keys.take(Spot::Session(session), window, cx);
            }
        }
    }

    pub(super) fn drawn(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let Choice { card, options, .. } = self.choice;
        let count = options.len();
        let rest = self.held.update(cx, |held, _| held.rest(*card));
        let focuses = self
            .held
            .update(cx, |held, cx| held.options(*card, count, cx));
        let sent = self.held.read(cx).sent.filter(|sent| sent.card == *card);
        let ready = rest.share(now(cx));
        if ready < 1.0 {
            window.request_animation_frame();
        }
        let rows = options.iter().zip(focuses).enumerate();
        let rows = rows.map(|(index, (label, focus))| {
            let hover = fill::hover(cx);
            option(label, index, sent.map(|sent| sent.index == index), cx)
                .id(ids::home_option(self.session, index))
                .test_support()
                .role(Role::Button)
                .aria_label(SharedString::from(label.clone()))
                .aria_position_in_set(index + 1)
                .aria_size_of_set(count)
                .aria_selected(sent.is_some_and(|sent| sent.index == index))
                .when(sent.is_none(), |row| {
                    row.cursor_pointer()
                        .hover(move |row| row.bg(hover))
                        .keyboard_ring(cx)
                        .kept_by_keyboard()
                        .track_focus(&focus)
                })
                .on_click(self.answer(index, cx))
                .into_any_element()
        });
        let rows: Vec<AnyElement> = rows.collect();
        v_flex()
            .id(ids::HOME_OPTIONS)
            .role(Role::Group)
            .aria_label(SharedString::from(self.question.to_owned()))
            .relative()
            .mx(-space::S3)
            .pt(space::S4)
            .gap(space::S0_5)
            .opacity(not_yet(ready))
            .child(watched(&rest))
            .capture_any_mouse_down(aimed(&rest))
            .children(rows)
    }
}

pub(super) fn walked(
    held: &Entity<Held>,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if event.keystroke.modifiers.modified() {
        return false;
    }
    let options = held.read(cx).focuses().to_vec();
    let on = options.iter().position(|option| option.is_focused(window));
    let next = match (event.keystroke.key.as_str(), on) {
        ("up", Some(on)) => Some(on.saturating_sub(1)),
        ("down", Some(on)) => Some(on + 1),
        (key, _) => key.parse::<usize>().ok().and_then(|at| at.checked_sub(1)),
    };
    let Some(next) = next.and_then(|next| options.get(next)) else {
        return false;
    };
    window.focus(next, cx);
    true
}

fn option(label: &str, index: usize, chosen: Option<bool>, cx: &App) -> Div {
    let theme = cx.theme();
    let is_chosen = chosen == Some(true);
    h_flex()
        .w_full()
        .items_start()
        .px(space::S3)
        .py(space::S2)
        .gap(space::S3)
        .rounded(radius::LG)
        .bg(match is_chosen {
            true => fill::hover(cx),
            false => fill::inset(cx),
        })
        .type_prose()
        .when(chosen == Some(false), |row| row.text_color(fill::idle(cx)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(SharedString::from(label.to_owned())),
        )
        .child(h_flex().flex_none().h(size::PROSE_LINE).map(|end| {
            match is_chosen {
                true => end.child(row_icon(IconName::Check).text_color(theme.foreground)),
                false => end
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(SharedString::from((index + 1).to_string())),
            }
        }))
}
