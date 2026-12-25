use std::time::Duration;

use ade_release::Staged;
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Entity, Window};

use super::known::is_put_off;
use super::update::{Stage, update};
use crate::cockpit::Cockpit;
use crate::dialogs::{Proposal, Weight, propose};
use crate::quit::{self, Holding};
use crate::tokens::motion::FOLDED;

const LOOKS_EVERY: Duration = Duration::from_secs(1);
const CALM_LOOKS: usize = 3;

fn staged(cx: &mut App) -> Option<Staged> {
    match &update(cx).read(cx).stage {
        Stage::Leaving(_) => None,
        stage => stage.staged().cloned(),
    }
}

pub(super) fn restart(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let holding = Holding::by(cockpit, cx);
    match holding {
        _ if holding.is_nothing() => go(cockpit, cx),
        _ if holding.is_only_git() => wait_for(Holding::is_nothing, cockpit, window, cx),
        _ => ask_about(cockpit, window, cx),
    }
}

pub(super) fn ask_about(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let holding = Holding::by(cockpit, cx);
    if holding.is_nothing() {
        go(cockpit, cx);
        return;
    }
    let (title, note) = question(&holding);
    let proposal = Proposal {
        title: title.into(),
        answer: say::update::when_they_finish(),
        other: say::update::restart_now(),
        weight: Weight::Destructive,
    };
    let (patient, hasty) = (cockpit.clone(), cockpit.clone());
    propose(
        proposal,
        move |_| note.clone(),
        window,
        cx,
        move |window, cx| wait_for(Holding::is_nothing, &patient, window, cx),
        move |window, cx| match Holding::by(&hasty, cx).git {
            true => wait_for(|holding| !holding.git, &hasty, window, cx),
            false => go(&hasty, cx),
        },
    );
}

fn question(holding: &Holding) -> (String, String) {
    let stops = |count: usize| match count {
        1 => say::update::restart_stops_it(),
        _ => say::update::restart_stops_them(),
    };
    let (title, first, others) = match holding {
        Holding { agents, .. } if *agents > 0 => (
            say::update::agents_are_working(*agents),
            stops(*agents),
            holding.terminals,
        ),
        Holding { terminals, .. } if *terminals > 0 => (
            say::update::terminals_are_running(*terminals),
            stops(*terminals),
            0,
        ),
        _ => (
            say::update::a_scenario_plays().to_owned(),
            say::update::restart_stops_it(),
            0,
        ),
    };
    let more = (others > 0).then(|| say::update::terminals_stop_too(others));
    let note = [Some(first.to_owned()), more];
    let note: Vec<String> = note.into_iter().flatten().collect();
    (title, note.join(" "))
}

fn wait_for(
    is_over: fn(&Holding) -> bool,
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(staged) = staged(cx) else { return };
    let cockpit = cockpit.clone();
    let waits = window.spawn(cx, async move |cx| {
        let mut calm = 0;
        while calm < CALM_LOOKS {
            cx.background_executor().timer(LOOKS_EVERY).await;
            let is_calm = cx.update(|window, cx| {
                is_over(&Holding::by(&cockpit, cx)) && !window.has_active_dialog(cx)
            });
            calm = match is_calm {
                Ok(true) => calm + 1,
                Ok(false) => 0,
                Err(_) => return,
            };
        }
        cx.update(|_, cx| cx.defer(move |cx| go(&cockpit, cx))).ok();
    });
    update(cx).update(cx, |update, cx| {
        update.stands(Stage::Waiting(staged), cx);
        update.waits = Some(waits);
    });
}

fn go(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let Some(staged) = staged(cx) else { return };
    let is_seen = cockpit.read(cx).sidebar_shown() && !is_put_off(cx);
    let has_begun = update(cx).update(cx, |update, cx| {
        if !is_seen {
            update.slot.set(None);
        }
        update.starts_the_new_one(staged, cx)
    });
    if !has_begun {
        return;
    }
    if cx.reduce_motion() {
        quit::leave(cx);
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(FOLDED).await;
        cx.update(quit::leave);
    })
    .detach();
}
