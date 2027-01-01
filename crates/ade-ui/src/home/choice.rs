use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, KeyDownEvent, Role, SharedString, TestSupportExt, Window, div,
};

use super::answering::{Asker, chosen};
use super::held::Held;
use super::keys::Keys;
use super::wants::Choice;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::{Edge, now};
use crate::session::cards::{aimed, not_yet, watched};
use crate::surface::insets_of_what_waits;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::row_icon;
use crate::{stray, week};

impl Asker<'_> {
    pub(super) fn options(
        &self,
        choice: &Choice,
        question: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let Choice { card, options, .. } = choice;
        let count = options.len();
        let answering = Rc::new(self.answering(*card, count, cx));
        let rest = answering.rest();
        let sent = self.held.read(cx).sent.filter(|sent| sent.card == *card);
        let ready = rest.share(now(cx));
        if ready < 1.0 {
            window.request_animation_frame();
        }
        let left = sent.map(|sent| Edge::shown(false, Some(sent.at), window, cx).words);
        let rows = options.iter().zip(answering.focuses()).enumerate();
        let rows = rows.map(|(index, (label, focus))| {
            let hover = insets_of_what_waits(cx).hover;
            let reply = chosen(self.session, choice, index);
            let answers = Rc::clone(&answering);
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
                        .track_focus(focus)
                })
                .when_some(left, |row, left| {
                    row.when(sent.is_some_and(|sent| sent.index != index), |row| {
                        row.opacity(left)
                    })
                })
                .on_click(move |click, window, cx| {
                    answers.send(reply.clone(), index, Some(click), window, cx);
                })
                .into_any_element()
        });
        let rows: Vec<AnyElement> = rows.collect();
        v_flex()
            .id(ids::HOME_OPTIONS)
            .role(Role::Group)
            .aria_label(SharedString::from(question.to_owned()))
            .relative()
            .pt(space::S3)
            .gap(space::S0_5)
            .opacity(not_yet(ready))
            .child(watched(rest))
            .capture_any_mouse_down(aimed(rest))
            .children(rows)
    }
}

pub(super) fn walked(
    (held, cockpit, keys): (&Entity<Held>, &Entity<Cockpit>, &Keys),
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let key = event.keystroke.key.as_str();
    let number = key.parse::<usize>().ok().and_then(|at| at.checked_sub(1));
    let is_modified = event.keystroke.modifiers.modified();
    if is_modified || number.is_none() {
        stray::the_hands_go_on(cx);
    }
    if is_modified || week::takes_the_keys(window, cx) {
        return false;
    }
    let Some((session, choice)) = held.read(cx).asks() else {
        return false;
    };
    let count = choice.options.len();
    if let Some(index) = number.filter(|index| *index < count) {
        let is_meant = !event.is_held && !stray::is_typed_for_what_left(cx);
        if is_meant && held.read(cx).is_in_sight {
            let asker = Asker {
                held,
                cockpit,
                session,
                keys,
            };
            let reply = chosen(session, &choice, index);
            let answering = asker.answering(choice.card, count, cx);
            answering.send(reply, index, None, window, cx);
        }
        return true;
    }
    let options = held.read(cx).focuses().to_vec();
    let on = options.iter().position(|option| option.is_focused(window));
    let next = match (key, on) {
        ("up", Some(on)) => on.saturating_sub(1),
        ("down", Some(on)) => on + 1,
        _ => return false,
    };
    let Some(next) = options.get(next) else {
        return false;
    };
    window.focus(next, cx);
    true
}

pub(super) fn option(label: &str, index: usize, chosen: Option<bool>, cx: &App) -> Div {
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
            true => insets_of_what_waits(cx).hover,
            false => insets_of_what_waits(cx).rest,
        })
        .type_body()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(SharedString::from(label.to_owned())),
        )
        .child(h_flex().flex_none().h(size::BODY_LINE).map(|end| {
            match is_chosen {
                true => end.child(row_icon(IconName::Check).text_color(theme.foreground)),
                false => end
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(SharedString::from((index + 1).to_string())),
            }
        }))
}
