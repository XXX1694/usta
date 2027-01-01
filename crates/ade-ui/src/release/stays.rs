use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_release::{Arrival, Back, Pulse, came_back};
use gpui_kit::{App, AppContext as _, Context, Entity, Task, Window};

use super::ahead::hears_what_came_of_it;
use super::told::reason;
use super::update::{Update, update};
use crate::cockpit::Cockpit;
use crate::toasts::{self, Toast};

pub const PROVES_ITSELF: Duration = Duration::from_secs(5);
pub const BEATS_EVERY: Duration = Duration::from_secs(5);
const KEY: &str = "update-came-back";

#[derive(Default)]
pub(crate) struct Stays {
    arrival: Option<Arc<Arrival>>,
    has_its_history: bool,
    proves: Option<Task<()>>,
    has_to_tidy: bool,
    pulse: Option<Task<()>>,
}

impl Stays {
    pub(super) fn is_tidy(&self) -> bool {
        !self.has_to_tidy
    }
}

pub(crate) fn has_to_tidy_first(cx: &mut App) {
    update(cx).update(cx, |update, _| update.stays.has_to_tidy = true);
}

pub fn shows_that_it_lives(pulse: Pulse, cx: &mut App) {
    let beats = cx.spawn(async move |cx| {
        loop {
            pulse.beats();
            cx.background_executor().timer(BEATS_EVERY).await;
        }
    });
    update(cx).update(cx, |update, _| update.stays.pulse = Some(beats));
}

pub fn begins(program: PathBuf, room: PathBuf, cx: &mut App) -> Task<Option<Back>> {
    let looked = cx.background_spawn(async move {
        let arrival = Arrival::of(&program, &room).map(Arc::new);
        let is_new = arrival.as_ref().is_some_and(|arrival| arrival.is_new());
        (arrival, is_new, came_back(&room))
    });
    let update = update(cx);
    cx.spawn(async move |cx| {
        let (arrival, is_new, back) = looked.await;
        let old = arrival.clone().filter(|_| !is_new);
        let tidies = cx.background_spawn(async move {
            if let Some(old) = old {
                old.tidies_soon();
            }
        });
        let own = update.clone();
        cx.spawn(async move |cx| {
            tidies.await;
            own.update(cx, |update, cx| {
                update.stays.has_to_tidy = false;
                update.prepares(cx);
            });
        })
        .detach();
        update.update(cx, |update, cx| {
            update.stays.arrival = arrival;
            let is_condemned = back.as_ref().is_some_and(Back::speaks_against_the_version);
            hears_what_came_of_it(is_condemned, cx);
            if let Some(back) = back.clone() {
                update.is_back(back, cx);
            }
            update.proves_itself(cx);
        });
        back
    })
}

pub(crate) fn begins_here(
    cockpit: &Entity<Cockpit>,
    room: PathBuf,
    window: &mut Window,
    cx: &mut App,
) {
    let Ok(program) = std::env::current_exe() else {
        return;
    };
    let begun = begins(program, room, cx);
    let cockpit = cockpit.clone();
    window
        .spawn(cx, async move |cx| {
            let Some(back) = begun.await else { return };
            cx.update(|window, cx| {
                if cockpit.read(cx).stands_alone() {
                    let toast = Toast::error(reason(back.into())).key(KEY);
                    toasts::push(toast, window, cx);
                }
            })
            .ok();
        })
        .detach();
}

pub fn has_its_history(cx: &mut App) {
    update(cx).update(cx, |update, cx| {
        update.stays.has_its_history = true;
        update.proves_itself(cx);
    });
}

pub(super) fn leaves(cx: &mut App) -> Task<()> {
    let arrival = update(cx).read(cx).stays.arrival.clone();
    cx.background_spawn(async move {
        if let Some(arrival) = arrival {
            arrival.stays();
        }
    })
}

impl Update {
    fn proves_itself(&mut self, cx: &mut Context<Self>) {
        let Some(arrival) = self.stays.arrival.clone() else {
            return;
        };
        if !self.stays.has_its_history || self.stays.proves.is_some() {
            return;
        }
        self.stays.proves = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PROVES_ITSELF).await;
            let stays = cx.background_spawn(async move {
                let is_new = arrival.stays();
                if is_new {
                    arrival.tidies_soon();
                }
                is_new
            });
            if stays.await {
                tracing::info!("the new version stands in its place");
            }
            this.update(cx, |update, _| update.stays.pulse = None).ok();
        }));
    }
}
