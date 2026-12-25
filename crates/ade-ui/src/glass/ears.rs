use ade_devices::live::Live;
use ade_words as say;
use gpui_kit::{Context, SharedString, Task, Window};

use super::Pane;
use super::pointing::Pointing;
use super::screen::Screen;
use crate::ids;
use crate::toasts::{self, Toast};

impl Screen {
    pub(super) fn hear_pictures(pane: &Pane, cx: &mut Context<Self>) -> Task<()> {
        let mut shown = pane.shown();
        cx.spawn(async move |this, cx| {
            while shown.changed().await.is_ok() {
                if this.update(cx, |this, cx| this.arrived(cx)).is_err() {
                    return;
                }
            }
        })
    }

    pub(super) fn hear_the_painter(pane: &Pane, cx: &mut Context<Self>) -> Task<()> {
        let mut trouble = pane.trouble();
        cx.spawn(async move |this, cx| {
            while trouble.changed().await.is_ok() {
                let why = trouble.borrow_and_update().clone();
                let told = this.update(cx, |this, cx| {
                    let why = why.map(SharedString::from);
                    if this.unpainted != why {
                        this.unpainted = why;
                        cx.notify();
                    }
                });
                if told.is_err() {
                    return;
                }
            }
        })
    }

    pub(super) fn hear_status(live: &Live, cx: &mut Context<Self>) -> Task<()> {
        let mut status = live.status();
        cx.spawn(async move |this, cx| {
            loop {
                let now = status.borrow_and_update().clone();
                let slow = now.time_slow();
                let told = this.update(cx, |this, cx| {
                    this.status = now;
                    if !this.can_be_touched() {
                        this.pointing.update(cx, Pointing::ends);
                    }
                    cx.notify();
                });
                let changed = match slow {
                    None => status.changed().await,
                    Some(left) => {
                        let passed = cx.background_executor().timer(left);
                        tokio::select! {
                            changed = status.changed() => changed,
                            () = passed => Ok(()),
                        }
                    }
                };
                if told.is_err() || changed.is_err() {
                    return;
                }
            }
        })
    }

    pub(super) fn hear_trouble(live: &Live, window: &Window, cx: &mut Context<Self>) -> Task<()> {
        let mut trouble = live.hand().trouble();
        cx.spawn_in(window, async move |this, cx| {
            let mut said = None;
            while trouble.changed().await.is_ok() {
                let why = trouble.borrow_and_update().clone();
                let Some(why) = why.filter(|why| said.as_ref() != Some(why)) else {
                    continue;
                };
                let told = this.update_in(cx, |_, window, cx| {
                    let message = say::glass::restart_the_device(say::again(&why));
                    let toast = Toast::error(message)
                        .title(say::glass::touch_did_not_reach())
                        .key(ids::PREVIEW_TOUCH_LOST);
                    toasts::push(toast, window, cx);
                });
                if told.is_err() {
                    return;
                }
                said = Some(why);
            }
        })
    }
}
