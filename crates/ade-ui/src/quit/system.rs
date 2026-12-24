use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{AnyWindowHandle, App, Entity, Task, Window};
use tokio::sync::oneshot;

use super::words::Parting;
use super::{Why, is_asking, note_the_question, parting_of, ready_to_leave, request};
use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::offscreen;

pub const PATIENCE: Duration = Duration::from_secs(40);

#[cfg(target_os = "macos")]
pub fn heed(cockpit: &Entity<Cockpit>, handle: AnyWindowHandle, cx: &mut App) {
    use super::native;

    let Some(mut asked) = native::listens() else {
        return;
    };
    let cockpit = cockpit.clone();
    cx.spawn(async move |cx| {
        while let Some(why) = asked.recv().await {
            let goes = cx
                .update(|cx| handle.update(cx, |_, window, cx| may_go(&cockpit, why, window, cx)));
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
        return once_ready(Task::ready(true), cx);
    };
    offscreen::bring_forward(window, cx);
    if why == Why::Asked {
        request(cockpit, window, cx);
        return Task::ready(false);
    }
    let answered = answered(parting, window, cx);
    once_ready(answered, cx)
}

fn once_ready(answered: Task<bool>, cx: &mut App) -> Task<bool> {
    cx.spawn(async move |cx| {
        if !answered.await {
            return false;
        }
        if let Some(ready) = cx.update(|cx| ready_to_leave(cx)) {
            ready.await;
        }
        true
    })
}

fn answered(parting: Parting, window: &mut Window, cx: &mut App) -> Task<bool> {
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
    ask(question, window, cx, move |_, _| {
        let _open = &asking;
        if let Some(says) = says.take() {
            let _ = says.send(());
        }
    });
    let patience = cx.background_executor().timer(PATIENCE);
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
