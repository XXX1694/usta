use ade_words as say;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, SharedString, TestSupportExt, Window, div};

use super::offered::{Said, said};
use super::perform;
use super::told::Act;
use super::update::update;
use crate::cockpit::Cockpit;
use crate::dialogs::{Proposal, Weight, propose};
use crate::tokens::space;
use crate::{ids, layout_memory};

fn body(why: Option<&SharedString>, news: &[SharedString], cx: &App) -> impl IntoElement + use<> {
    let is_silent = why.is_none() && news.is_empty();
    let said: Vec<&str> = why
        .into_iter()
        .chain(news)
        .map(SharedString::as_ref)
        .collect();
    let said = SharedString::from(said.join("\n"));
    v_flex()
        .id(ids::RELEASE_NEWS)
        .aria_label(said)
        .w_full()
        .gap(space::S2)
        .children(why.map(|why| div().text_color(cx.theme().foreground).child(why.clone())))
        .children(news.iter().map(|line| div().child(line.clone())))
        .when(is_silent, |body| body.child(say::update::nothing_told()))
        .test_support()
}

pub(crate) fn puts_off(cx: &mut App) {
    update(cx).update(cx, |update, cx| update.put_off(cx));
}

pub(crate) fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let Some(Said { name, spoken, told }) = said(cockpit, cx) else {
        return;
    };
    let why = told.why.map(SharedString::from);
    let news = layout_memory::current(cx).release_notes;
    let news: Vec<SharedString> = news.into_iter().map(SharedString::from).collect();
    let body = move |cx: &App| body(why.as_ref(), &news, cx);
    let act = match told.act {
        Some(Act::Details) => Act::Retry,
        Some(act) => act,
        None => return,
    };
    let is_repaired_first = matches!(act, Act::Show(_) | Act::Allow);
    let answer = match act {
        Act::Cancel => say::update::stop_the_download(),
        Act::Now => say::update::restart_now(),
        _ => act.label(),
    };
    let proposal = Proposal {
        title: match act {
            Act::Restart => spoken.into(),
            _ => name.into(),
        },
        answer,
        other: match is_repaired_first {
            true => Act::Retry.label(),
            false => say::update::later(),
        },
        weight: Weight::Usual,
    };
    let (cockpit, retries) = (cockpit.clone(), cockpit.clone());
    let other = move |window: &mut Window, cx: &mut App| match is_repaired_first {
        true => perform(&Act::Retry, &retries, window, cx),
        false => puts_off(cx),
    };
    propose(
        proposal,
        body,
        window,
        cx,
        move |window, cx| perform(&act, &cockpit, window, cx),
        other,
    );
}
