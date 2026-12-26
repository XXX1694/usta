use ade_core::SessionId;
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Role, SharedString, Stateful, TestSupportExt, div};

use super::qr;
use super::reason::{Act, reason};
use super::stand::Stand;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::pulse::in_time;
use crate::tokens::{Type, motion, press, space, width};
use crate::widgets::Idle as _;
use crate::words::Words as _;

const ALL_DOTS: &str = "…";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Do {
    This(Act),
    TakeBack,
    Disconnect,
}

pub(super) struct Told {
    pub(super) headline: String,
    pub(super) quiet: Vec<String>,
    pub(super) act: Option<(&'static str, Do)>,
    pub(super) is_shut: bool,
}

pub(super) fn clock(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local).format("%H:%M").to_string()
}

fn of(headline: impl Into<String>, quiet: &[&str], act: Option<(&'static str, Do)>) -> Told {
    Told {
        headline: headline.into(),
        quiet: quiet.iter().map(|line| (*line).to_owned()).collect(),
        act,
        is_shut: false,
    }
}

fn leaves(is_busy: bool, told: Told) -> Told {
    let label = match is_busy {
        true => say::phone::disconnect_after(),
        false => say::phone::disconnect(),
    };
    Told {
        act: Some((label, Do::Disconnect)),
        is_shut: is_busy,
        ..told
    }
}

pub(super) fn told(stand: &Stand, title: &str) -> Told {
    match stand {
        Stand::Off => of(
            say::phone::invites(),
            &[say::phone::what_it_sees()],
            Some((say::phone::send(), Do::This(Act::Send))),
        ),
        Stand::AfterTheTurn => of(
            say::phone::after_this_turn(),
            &[],
            Some((say::common::cancel(), Do::TakeBack)),
        ),
        Stand::AfterTheDraft => of(
            say::phone::after_the_draft(),
            &[say::phone::after_the_draft_told()],
            Some((say::common::cancel(), Do::TakeBack)),
        ),
        Stand::Connecting => of(say::phone::connecting(), &[], None),
        Stand::On {
            quiet_since,
            beside,
            is_busy,
            ..
        } => {
            let headline = match quiet_since {
                Some(at) => say::phone::last_heard(clock(*at)),
                None => say::phone::is_on().to_owned(),
            };
            let place = say::phone::where_it_is(title);
            let mut quiet = vec![place.as_str()];
            quiet.extend(beside.on_battery.then(say::phone::may_sleep));
            quiet.extend(beside.every_session.then(say::phone::every_session));
            leaves(*is_busy, of(headline, &quiet, None))
        }
        Stand::Leaving { is_busy } => {
            let quiet = [say::phone::it_is_in_the_terminal()];
            leaves(*is_busy, of(say::phone::until_you_press(), &quiet, None))
        }
        Stand::Lost => of(
            say::phone::is_lost(),
            &[say::phone::questions_wait_here()],
            Some((say::phone::connect_again(), Do::This(Act::Send))),
        ),
        Stand::Lacking(lack) => {
            let reason = reason(lack);
            Told {
                headline: reason.headline,
                quiet: reason.advice.into_iter().collect(),
                act: reason.act.map(|act| (act.label(), Do::This(act))),
                is_shut: false,
            }
        }
    }
}

fn connecting(headline: String, cx: &App) -> AnyElement {
    if cx.reduce_motion() {
        return div().child(headline + ALL_DOTS).into_any_element();
    }
    let headline = SharedString::from(headline);
    in_time(motion::DOTS, move |at| {
        let dots = match at {
            at if at < 1. / 3. => ".",
            at if at < 2. / 3. => "..",
            _ => "...",
        };
        h_flex().child(headline).child(dots).into_any_element()
    })
    .into_any_element()
}

fn words(told: &Told, is_connecting: bool, cx: &App) -> Div {
    let headline = match is_connecting {
        true => connecting(told.headline.clone(), cx),
        false => div()
            .child(SharedString::from(told.headline.clone()))
            .into_any_element(),
    };
    let quiet = told.quiet.iter().map(|line| {
        div()
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(SharedString::from(line.clone()))
    });
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(space::S1)
        .child(div().type_body().child(headline))
        .children(quiet)
}

pub(crate) fn face(
    stand: &Stand,
    title: &str,
    act: impl FnOnce(Do, Button) -> Button,
    copy: impl FnOnce(Button) -> Button,
    cx: &App,
) -> Stateful<Div> {
    let ink = cx.theme().foreground;
    let told = told(stand, title);
    let code = match stand {
        Stand::On { url: Some(url), .. } => qr::modules(url),
        _ => None,
    };
    let button = told.act.clone().map(|(label, does)| {
        let is_after_a_limit = does == Do::This(Act::Send);
        let button = Button::new(ids::PHONE_ACT).small().label(label);
        let button = match does {
            Do::TakeBack => button.word(ink, cx).ml(-press::PAD_SM),
            Do::This(_) | Do::Disconnect => button.offered(ink, cx).idle(cx, told.is_shut),
        };
        let button = act(does, button);
        match is_after_a_limit {
            true => button.tooltip(say::phone::after_a_limit()),
            false => button,
        }
    });
    let has_a_link = matches!(stand, Stand::On { url: Some(_), .. });
    let copy = has_a_link.then(|| {
        let button = Button::new(ids::PHONE_COPY)
            .small()
            .label(say::phone::copy_link())
            .word(ink, cx)
            .ml(-press::PAD_SM);
        copy(button)
    });
    let picture = code.map(|code| {
        qr::picture(&code)
            .id(ids::PHONE_CODE)
            .role(Role::Image)
            .aria_label(say::phone::link_as_a_picture())
            .test_support()
    });
    let words = words(&told, *stand == Stand::Connecting, cx);
    let words = words.child(h_flex().children(copy));
    v_flex()
        .id(ids::PHONE_CARD)
        .w(width::PHONE)
        .gap(space::S3)
        .child(
            h_flex()
                .items_start()
                .gap(space::S4)
                .children(picture)
                .child(words),
        )
        .children(button.map(|button| h_flex().child(button)))
}

pub fn card(cockpit: &Entity<Cockpit>, id: SessionId, cx: &App) -> AnyElement {
    let view = cockpit.read(cx);
    let title = view.state().session(id);
    let title = title.map(|session| session.shown_title().to_owned());
    let Some((stand, title)) = view.phone_stand(id, cx).zip(title) else {
        return div().into_any_element();
    };
    let (acts, copies) = (cockpit.clone(), cockpit.clone());
    let act = move |does: Do, button: Button| {
        button.on_click(move |_, window, cx| {
            acts.update(cx, |cockpit, cx| match &does {
                Do::This(act) => cockpit.acts_for_the_phone(id, act, window, cx),
                Do::TakeBack => cockpit.takes_the_wish_back(id),
                Do::Disconnect => cockpit.disconnects_the_phone(id, window, cx),
            });
        })
    };
    let copy = move |button: Button| {
        button.on_click(move |_, _, cx| {
            copies.update(cx, |cockpit, cx| cockpit.copies_the_link(id, cx));
        })
    };
    face(&stand, &title, act, copy, cx)
        .test_support()
        .into_any_element()
}
