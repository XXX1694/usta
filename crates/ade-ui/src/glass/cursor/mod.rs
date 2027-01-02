mod crew;
mod journey;
mod label;
mod marks;
mod pace;
mod paint;
mod says;
mod steps;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
mod track;

use std::sync::Arc;
use std::time::Instant;

use ade_devices::live::Area;
use ade_mcp::{Caller, News};
use gpui_kit::prelude::*;
use gpui_kit::{Context, EventEmitter, Task, Window, canvas};
use tokio::sync::watch;

use self::crew::Crew;
use self::pace::Next;
use self::paint::{Easel, Inks};
use super::Shown;
use super::draw::Shared;
use super::glance::Glance;
use crate::agent_look::Sign;
use crate::motion;

pub(super) struct SomebodyElse;

impl EventEmitter<SomebodyElse> for Cursors {}

type Pictures = watch::Receiver<Option<Arc<Shown>>>;

struct Framed {
    act: u64,
    area: Area,
    before: Glance,
}

pub struct Cursors {
    screen: String,
    laid: Shared,
    is_silent: bool,
    crew: Crew,
    pictures: Pictures,
    framed: Vec<Framed>,
    known: Option<Caller>,
    wakes: Option<(Instant, Task<()>)>,
}

impl Cursors {
    pub(super) fn over(laid: Shared, pictures: Pictures) -> Self {
        Self {
            pictures,
            framed: Vec::new(),
            screen: String::new(),
            laid,
            is_silent: false,
            crew: Crew::default(),
            known: None,
            wakes: None,
        }
    }

    pub(super) fn say_nothing(&mut self) {
        self.is_silent = true;
    }

    pub(super) fn belong_to(&mut self, screen: String) {
        self.screen = screen;
    }

    pub(super) fn hear(&mut self, news: News, cx: &mut Context<Self>) {
        let elsewhere = match &news {
            News::Began(act) => act.screen != self.screen,
            News::Heads { screen, .. } => *screen != self.screen,
            _ => false,
        };
        if elsewhere {
            return;
        }
        match &news {
            News::Began(act) => self.frame(act.id, act.area),
            News::At { act, area } => self.frame(*act, Some(*area)),
            News::Landed { act } | News::Failed { act, .. } => {
                self.framed.retain(|framed| framed.act != *act);
            }
            News::By { .. } | News::Heads { .. } => {}
        }
        self.crew.hear(news, motion::now(cx), cx.reduce_motion());
        self.tell_who(cx);
        cx.notify();
    }

    fn frame(&mut self, act: u64, area: Option<Area>) {
        let before = self.pictures.borrow().as_ref().and_then(|it| it.glance());
        self.framed.extend(
            area.zip(before)
                .map(|(area, before)| Framed { act, area, before }),
        );
    }

    pub fn is_framing(&self) -> bool {
        !self.framed.is_empty()
    }

    pub(super) fn look_again(&mut self, cx: &mut Context<Self>) {
        let Some(now) = self.pictures.borrow().as_ref().and_then(|it| it.glance()) else {
            return;
        };
        let crew = &mut self.crew;
        let known = self.framed.len();
        self.framed.retain(|framed| {
            let another = framed.before.is_another(&now, framed.area);
            if another {
                crew.unframe(framed.act);
            }
            !another
        });
        if self.framed.len() < known {
            cx.notify();
        }
    }

    pub(super) fn forget(&mut self, cx: &mut Context<Self>) {
        self.crew.forget();
        self.framed.clear();
        self.tell_who(cx);
        cx.notify();
    }

    pub fn who(&self) -> Option<&Caller> {
        self.known.as_ref()
    }

    pub fn sign(&self) -> Sign {
        let who = self.known.clone().unwrap_or_default();
        self.crew.sign_of(&who)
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
        let is_silent = self.is_silent;
        self.wake_for(next, window, cx);
        self.tell_who(cx);
        let (laid, inks) = (self.laid.clone(), Inks::of(cx));
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                if let Some(laid) = laid.get().filter(|_| !shown.is_empty()) {
                    let easel = Easel {
                        laid,
                        inks: &inks,
                        is_silent,
                    };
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
