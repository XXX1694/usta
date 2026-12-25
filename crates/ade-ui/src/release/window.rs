use ade_words as say;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, SharedString, TestSupportExt, Window, div};

use super::perform;
use super::told::Act;
use super::update::update;
use crate::cockpit::Cockpit;
use crate::dialogs::{Proposal, Weight, propose};
use crate::tokens::space;
use crate::{ids, layout_memory};

fn body(why: Option<&SharedString>, news: &[SharedString], cx: &App) -> impl IntoElement + use<> {
    let is_silent = why.is_none() && news.is_empty();
    v_flex()
        .id(ids::RELEASE_NEWS)
        .w_full()
        .gap(space::S2)
        .children(why.map(|why| div().text_color(cx.theme().foreground).child(why.clone())))
        .children(news.iter().map(|line| div().child(line.clone())))
        .when(is_silent, |body| body.child(say::update::nothing_told()))
        .test_support()
}

pub(super) fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let Some((name, told)) = super::row::said(cockpit, cx) else {
        return;
    };
    let why = told.why.map(SharedString::from);
    let news = layout_memory::current(cx).release_notes;
    let news: Vec<SharedString> = news.into_iter().map(SharedString::from).collect();
    let body = move |cx: &App| body(why.as_ref(), &news, cx);
    let later = |_: &mut Window, cx: &mut App| {
        update(cx).update(cx, |update, cx| update.put_off(cx));
    };
    let act = match told.act {
        Some(Act::Details | Act::Show(_) | Act::Allow) => Act::Retry,
        Some(act) => act,
        None => return,
    };
    let answer = match act {
        Act::Cancel => say::update::stop_the_download(),
        Act::Now => say::update::restart_now(),
        _ => act.label(),
    };
    let proposal = Proposal {
        title: name,
        answer,
        other: say::update::later(),
        weight: Weight::Usual,
    };
    let cockpit = cockpit.clone();
    propose(
        proposal,
        body,
        window,
        cx,
        move |window, cx| perform(&act, &cockpit, window, cx),
        later,
    );
}
