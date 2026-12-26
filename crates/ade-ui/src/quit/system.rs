use std::cell::Cell;
use std::future;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{AnyWindowHandle, App, AsyncWindowContext, Entity, Task, Window};
use tokio::sync::oneshot;

use super::apart;
use super::words::Parting;
use super::{
    LAST_WORDS, LONGEST_SAVE, Why, is_asking, makes_room_for_the_new_one, note_the_question,
    only_git_is_at_work, parting_of, ready_within, requested,
};
use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask_out_of_the_blue};
use crate::offscreen;

pub const PATIENCE: Duration = Duration::from_secs(25);
const PUT_BACK: Duration = Duration::from_secs(8);
const GIT_ENDS_SOON: Duration = Duration::from_secs(3);
const LOOKS_EVERY: Duration = Duration::from_millis(100);

#[cfg(target_os = "macos")]
pub fn heed(cockpit: &Entity<Cockpit>, handle: AnyWindowHandle, cx: &mut App) {
    use super::native;

    let Some(mut asked) = native::listens() else {
        return;
    };
    let cockpit = cockpit.clone();
    cx.spawn(async move |cx| {
        while let Some(why) = asked.recv().await {
            let goes = cx.update(|cx| {
                handle.update(cx, |_, window, cx| {
                    goes(&cockpit, why, native::unfolds, window, cx)
                })
            });
            let goes = match goes {
                Ok(goes) => goes.await,
                Err(_) => true,
            };
            native::answers(goes);
        }
    })
    .detach();
}

#[cfg(not(target_os = "macos"))]
pub fn heed(_: &Entity<Cockpit>, _: AnyWindowHandle, _: &mut App) {}

pub fn may_go(
    cockpit: &Entity<Cockpit>,
    why: Why,
    window: &mut Window,
    cx: &mut App,
) -> Task<bool> {
    goes(cockpit, why, |_| {}, window, cx)
}

fn goes(
    cockpit: &Entity<Cockpit>,
    why: Why,
    unfolds: fn(&Window),
    window: &mut Window,
    cx: &mut App,
) -> Task<bool> {
    if !only_git_is_at_work(cockpit, why, cx) {
        return goes_within(PATIENCE, cockpit, why, unfolds, window, cx);
    }
    let cockpit = cockpit.clone();
    let clock = cx.background_executor().clone();
    window.spawn(cx, async move |cx| {
        let begun = clock.now();
        let waited = || clock.now().saturating_duration_since(begun);
        while waited() < GIT_ENDS_SOON {
            clock.timer(LOOKS_EVERY).await;
            let waits = cx.update(|_, cx| only_git_is_at_work(&cockpit, why, cx));
            if !waits.unwrap_or_default() {
                break;
            }
        }
        let left = PATIENCE.saturating_sub(waited());
        let goes = cx.update(|window, cx| goes_within(left, &cockpit, why, unfolds, window, cx));
        match goes {
            Ok(goes) => goes.await,
            Err(_) => true,
        }
    })
}

fn goes_within(
    whole: Duration,
    cockpit: &Entity<Cockpit>,
    why: Why,
    unfolds: fn(&Window),
    window: &mut Window,
    cx: &mut App,
) -> Task<bool> {
    let Some(parting) = parting_of(cockpit, why, cx) else {
        if why == Why::Asked {
            apart::lets_an_idle_host_go(cockpit, cx);
        }
        return once_ready(why, Task::ready(true), whole, cx);
    };
    unfolds(window);
    offscreen::bring_forward(window, cx);
    if why == Why::Asked {
        requested(cockpit, true, window, cx);
        return Task::ready(false);
    }
    let gives_back = !cockpit
        .read(cx)
        .desk()
        .read(cx)
        .scenarios_going()
        .is_empty();
    let patience = time_to_answer(gives_back).saturating_sub(PATIENCE.saturating_sub(whole));
    let ends_with_git = only_git_is_at_work(cockpit, why, cx).then(|| (cockpit.clone(), why));
    let answered = answered(parting, patience, ends_with_git, window, cx);
    once_ready(why, answered, whole, cx)
}

fn time_to_answer(gives_back: bool) -> Duration {
    let saves = LAST_WORDS + LONGEST_SAVE;
    PATIENCE.saturating_sub(if gives_back { PUT_BACK } else { saves })
}

fn once_ready(why: Why, answered: Task<bool>, whole: Duration, cx: &mut App) -> Task<bool> {
    let clock = cx.background_executor().clone();
    let begun = clock.now();
    cx.spawn(async move |cx| {
        if !answered.await {
            return false;
        }
        let left = whole.saturating_sub(clock.now().saturating_duration_since(begun));
        let ready = cx.update(|cx| {
            if why != Why::Asked {
                apart::stops_all_at_the_end(false, cx);
            }
            ready_within(left, cx)
        });
        let is_whole = match ready {
            Some(ready) => ready.await,
            None => true,
        };
        if why == Why::Asked {
            cx.update(|cx| makes_room_for_the_new_one(is_whole, cx));
        }
        true
    })
}

async fn nothing_is_left(asked: Option<(Entity<Cockpit>, Why)>, mut cx: AsyncWindowContext) {
    let Some((cockpit, why)) = asked else {
        return future::pending().await;
    };
    loop {
        cx.background_executor().timer(LOOKS_EVERY).await;
        let is_at_work = cx.update(|_, cx| parting_of(&cockpit, why, cx).is_some());
        if !is_at_work.unwrap_or_default() {
            return;
        }
    }
}

fn takes_the_question_back(cx: &mut AsyncWindowContext) {
    let _ = cx.update(|window, cx| {
        if is_asking(window, cx) {
            window.close_dialog(cx);
        }
    });
}

fn answered(
    parting: Parting,
    patience: Duration,
    ends_with_git: Option<(Entity<Cockpit>, Why)>,
    window: &mut Window,
    cx: &mut App,
) -> Task<bool> {
    if is_asking(window, cx) {
        window.close_dialog(cx);
    }
    let asking = note_the_question(cx);
    let (says, said) = oneshot::channel();
    let says = Rc::new(Cell::new(Some(says)));
    let question = Question {
        title: parting.title.into(),
        note: parting.note.into(),
        answer: parting.answer,
        weight: Weight::Destructive,
    };
    ask_out_of_the_blue(question, window, cx, move |_, _| {
        let _open = &asking;
        if let Some(says) = says.take() {
            let _ = says.send(());
        }
    });
    let patience = cx.background_executor().timer(patience);
    window.spawn(cx, async move |cx| {
        tokio::select! {
            biased;
            said = said => said.is_ok(),
            () = nothing_is_left(ends_with_git, cx.clone()) => {
                takes_the_question_back(cx);
                true
            }
            () = patience => {
                takes_the_question_back(cx);
                false
            }
        }
    })
}

#[cfg(test)]
mod tests;
