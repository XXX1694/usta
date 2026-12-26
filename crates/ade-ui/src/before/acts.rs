use std::io;

use ade_core::enclosed;
use ade_words as say;
use gpui_kit::{Context, KeyDownEvent, Pixels, Point, Task, Window};

use super::Judging;
use crate::cockpit::{Judged, LookAt};
use crate::toasts::{self, Toast};

const NOTE: &str = "look";

impl Judging {
    fn tells_of_failure(why: &io::Error, window: &mut Window, cx: &mut Context<Self>) {
        let note = Toast::error(why.to_string())
            .title(say::before::was_not_kept())
            .key(NOTE);
        toasts::push(note, window, cx);
    }

    fn accepts(&mut self, at: Vec<LookAt>, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.session;
        let kept = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.accept_the_look(session, at, cx));
        let Some(kept): Option<Task<io::Result<()>>> = kept else {
            return;
        };
        cx.spawn_in(window, async move |this, cx| {
            if let Err(why) = kept.await {
                this.update_in(cx, |_, window, cx| Self::tells_of_failure(&why, window, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn seen_now(&self) -> Option<LookAt> {
        self.at.clone().filter(|_| self.is_drawn())
    }

    pub fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(at) = self.seen_now() {
            self.accepts(vec![at], window, cx);
        }
    }

    pub fn accept_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let comparison = self.comparison(cx);
        let all = comparison.map(|it| it.open().map(Judged::at).collect());
        self.accepts(all.unwrap_or_default(), window, cx);
    }

    pub fn fix(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.session;
        let written = self.seen_now().and_then(|at| {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.writes_a_look(session, &at, cx))
        });
        let Some(written) = written else {
            return;
        };
        cx.spawn_in(window, async move |this, cx| {
            let written = written.await;
            this.update_in(cx, |this, window, cx| match written {
                Ok(file) => {
                    let draft = enclosed::enclose("", [file.to_string_lossy()]);
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.offer_draft(session, draft, cx));
                }
                Err(why) => Self::tells_of_failure(&why, window, cx),
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn holds_the_hem(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(picture) = self.hung.get() else {
            return;
        };
        self.hem
            .is_held_at((at.x - picture.left()) / picture.size.width);
        cx.notify();
    }

    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        match event.keystroke.key.as_str() {
            "left" => self.hem.steps(-1.),
            "right" => self.hem.steps(1.),
            "space" => self.hem.turns_over(cx),
            "up" => self.steps(-1, cx),
            "down" => self.steps(1, cx),
            "enter" if !event.is_held => self.accept(window, cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}
