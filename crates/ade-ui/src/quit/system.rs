use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{AnyWindowHandle, App, Entity, Task, Window};
use tokio::sync::oneshot;

use super::apart;
use super::words::Parting;
use super::{
    LAST_WORDS, LONGEST_SAVE, Why, is_asking, note_the_question, parting_of, ready_within,
    requested,
};
use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask_out_of_the_blue};
use crate::offscreen;

pub const PATIENCE: Duration = Duration::from_secs(25);
const PUT_BACK: Duration = Duration::from_secs(8);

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
                    if parting_of(&cockpit, why, cx).is_some() {
                        native::unfolds(window);
                    }
                    may_go(&cockpit, why, window, cx)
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
    let Some(parting) = parting_of(cockpit, why, cx) else {
        return once_ready(why, Task::ready(true), PATIENCE, cx);
    };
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
    let answered = answered(parting, time_to_answer(gives_back), window, cx);
    once_ready(why, answered, PATIENCE, cx)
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
                apart::stops_all_at_the_end(cx);
            }
            ready_within(left, cx)
        });
        if let Some(ready) = ready {
            ready.await;
        }
        true
    })
}

fn answered(parting: Parting, patience: Duration, window: &mut Window, cx: &mut App) -> Task<bool> {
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
            () = patience => {
                let _ = cx.update(|window, cx| {
                    if is_asking(window, cx) {
                        window.close_dialog(cx);
                    }
                });
                false
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_leaves_time_for_what_follows_a_yes() {
        assert_eq!(time_to_answer(false) + LAST_WORDS + LONGEST_SAVE, PATIENCE);
        assert_eq!(time_to_answer(true) + PUT_BACK, PATIENCE);
    }
}
