mod crew;
mod journey;
mod label;
mod marks;
mod pace;
mod paint;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
mod track;

use std::time::Instant;

use ade_mcp::{Caller, News};
use gpui_kit::prelude::*;
use gpui_kit::{Context, EventEmitter, Task, Window, canvas};

use self::crew::Crew;
use self::pace::Next;
use self::paint::{Easel, Inks};
use super::draw::Shared;
use crate::motion;

pub(super) struct SomebodyElse;

impl EventEmitter<SomebodyElse> for Cursors {}

pub struct Cursors {
    screen: String,
    laid: Shared,
    crew: Crew,
    known: Option<Caller>,
    wakes: Option<(Instant, Task<()>)>,
}

impl Cursors {
    pub(super) fn over(laid: Shared) -> Self {
        Self {
            screen: String::new(),
            laid,
            crew: Crew::default(),
            known: None,
            wakes: None,
        }
    }

    pub(super) fn belong_to(&mut self, screen: String) {
        self.screen = screen;
    }

    pub(super) fn hear(&mut self, news: News, cx: &mut Context<Self>) {
        if matches!(&news, News::Began(act) if act.screen != self.screen) {
            return;
        }
        self.crew.hear(news, motion::now(cx), cx.reduce_motion());
        self.tell_who(cx);
        cx.notify();
    }

    pub(super) fn forget(&mut self, cx: &mut Context<Self>) {
        self.crew.forget();
        self.tell_who(cx);
        cx.notify();
    }

    pub fn who(&self) -> Option<&Caller> {
        self.known.as_ref()
    }

    fn tell_who(&mut self, cx: &mut Context<Self>) {
        if self.known.as_ref() != self.crew.who() {
            self.known = self.crew.who().cloned();
            cx.emit(SomebodyElse);
        }
    }

    pub fn words(&mut self, cx: &mut Context<Self>) -> Vec<String> {
        let (shown, _) = self.crew.look(motion::now(cx), cx.reduce_motion());
        let said = shown.into_iter().filter_map(|one| one.said);
        said.map(|(words, _)| words).collect()
    }

    fn wake_for(&mut self, next: Next, window: &Window, cx: &mut Context<Self>) {
        match next {
            Next::Never => self.wakes = None,
            Next::Frame => {
                self.wakes = None;
                window.request_animation_frame();
            }
            Next::At(at) if self.wakes.as_ref().is_some_and(|(set, _)| *set == at) => {}
            Next::At(at) => {
                let pause = at.saturating_duration_since(motion::now(cx));
                let task = cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(pause).await;
                    this.update(cx, |this, cx| {
                        this.wakes = None;
                        cx.notify();
                    })
                    .ok();
                });
                self.wakes = Some((at, task));
            }
        }
    }
}

impl Render for Cursors {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (shown, next) = self.crew.look(motion::now(cx), cx.reduce_motion());
        self.wake_for(next, window, cx);
        self.tell_who(cx);
        let (laid, inks) = (self.laid.clone(), Inks::of(cx));
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                if let Some(laid) = laid.get().filter(|_| !shown.is_empty()) {
                    let easel = Easel { laid, inks: &inks };
                    easel.paint(&shown, window, cx);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
