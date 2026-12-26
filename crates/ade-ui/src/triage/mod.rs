mod hands;
mod run;
mod strip;

pub use run::{Kind, Matter, Tally};
pub(crate) use strip::strip;

use std::time::{Duration, Instant};

use ade_core::SessionId;
use ade_words as say;
use gpui_kit::{Context, Entity, FocusHandle, Subscription, Task, Window};

use self::hands::Hands;
use self::run::{Heard, Run};
use crate::cockpit::{Change, Cockpit, PanelStood, Place};
use crate::motion::{now, turned_at};
use crate::panel::Panel;
use crate::session::SessionView;
use crate::tips::{self, Tip};
use crate::toasts::{self, Toast};
use crate::tokens::{motion, waits};

const KEY: &str = "triage";
const LEAST: usize = 2;

pub struct Triage {
    cockpit: Entity<Cockpit>,
    session: Entity<SessionView>,
    panel: Entity<Panel>,
    run: Option<Run>,
    told: (usize, usize),
    turned: Option<Instant>,
    began_at: Option<Place>,
    panel_stood: Option<PanelStood>,
    lands_on: Option<FocusHandle>,
    hands: Hands,
    next: Option<Task<()>>,
    _subscriptions: [Subscription; 5],
}

impl Triage {
    pub(crate) fn new(
        cockpit: &Entity<Cockpit>,
        session: &Entity<SessionView>,
        panel: &Entity<Panel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe_in(cockpit, window, |this, _, window, cx| {
                this.follows(window, cx);
            }),
            cx.observe_in(session, window, |this, _, window, cx| {
                this.hears_an_answer(window, cx);
            }),
            cx.subscribe(cockpit, |this, _, change: &Change, _| {
                if let (Change::AnswerLost(card), Some(run)) = (change, &mut this.run) {
                    run.asks_again(*card);
                }
            }),
            Self::watches_the_keys(window, cx),
            Self::hears_an_escape_nobody_took(window, cx),
        ];
        Self {
            cockpit: cockpit.clone(),
            session: session.clone(),
            panel: panel.clone(),
            run: None,
            told: (0, 0),
            turned: None,
            began_at: None,
            panel_stood: None,
            lands_on: None,
            hands: Hands::default(),
            next: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn is_on(&self) -> bool {
        self.run.is_some()
    }

    pub fn place(&self) -> Option<(usize, usize)> {
        self.run.as_ref().map(Run::place)
    }

    pub fn here(&self) -> Option<Matter> {
        self.run.as_ref().and_then(Run::here)
    }

    pub fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.run {
            Some(_) => self.puts_off(window, cx),
            None => self.begins(window, cx),
        }
    }

    fn begins(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let (waiting, shown) = (view.all_that_waits(), view.shown_session());
        let place = view.stands_at();
        let run = Run::of(waiting, shown);
        let Some(first) = run.here() else {
            let nothing = Toast::info(say::home::nothing_needs_you()).key(KEY);
            toasts::push(nothing, window, cx);
            return;
        };
        tips::followed(Tip::NextNeedsYou, cx);
        if run.place().1 >= LEAST {
            toasts::dismiss_key(KEY, cx);
            self.began_at = Some(place);
            self.run = Some(run);
            self.turns(true, cx);
        }
        self.goes_to(first, window, cx);
    }

    pub(crate) fn puts_off(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.next = None;
        let Some(run) = &mut self.run else {
            return;
        };
        match run.puts_off() {
            Some(next) => self.goes_to(next, window, cx),
            None => self.is_over(window, cx),
        }
    }

    fn goes_on(&mut self, from: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        self.next = None;
        if self.has_gone_elsewhere(from, cx) {
            return self.leaves(cx);
        }
        let Some(run) = &mut self.run else {
            return;
        };
        match run.goes_on() {
            Some(next) => self.goes_to(next, window, cx),
            None => self.is_over(window, cx),
        }
    }

    fn has_gone_elsewhere(&self, from: SessionId, cx: &Context<Self>) -> bool {
        let view = self.cockpit.read(cx);
        view.state().session(from).is_some() && view.shown_session() != Some(from)
    }

    fn goes_to(&mut self, matter: Matter, window: &mut Window, cx: &mut Context<Self>) {
        self.hands.arrive(now(cx));
        self.lands_on = None;
        let reads_changes = matches!(matter.kind, Kind::Changes | Kind::Pr);
        let is_a_run = self.is_on();
        let stood = self.panel_stood.take();
        let kept = self.cockpit.update(cx, |cockpit, cx| {
            if !reads_changes {
                if let Some(stood) = stood {
                    cockpit.puts_the_panel_back(stood, cx);
                }
                cockpit.open_session(matter.session, cx);
                return None;
            }
            let stands = stood.unwrap_or_else(|| cockpit.the_panel_stands());
            cockpit.review_session(matter.session, cx);
            is_a_run.then_some(stands)
        });
        self.panel_stood = kept;
        let this = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            this.update(cx, |this, cx| this.hands_over(matter, window, cx))
                .ok();
        });
        cx.notify();
    }

    fn hands_over(&mut self, matter: Matter, window: &mut Window, cx: &mut Context<Self>) {
        match (matter.kind, matter.card) {
            (Kind::Changes | Kind::Pr, _) if self.cockpit.read(cx).panel_is_apart() => self
                .session
                .update(cx, |session, cx| session.focus_composer(window, cx)),
            (Kind::Changes | Kind::Pr, _) => self
                .panel
                .update(cx, |panel, cx| panel.is_read_from_the_top(window, cx)),
            (_, Some(card)) => self
                .session
                .update(cx, |session, cx| session.reach_card(card, window, cx)),
            (_, None) => self
                .session
                .update(cx, |session, cx| session.reach_the_notice(window, cx)),
        }
        self.lands_on = window.focused(cx);
    }

    fn follows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(here) = self.here().filter(|_| self.next.is_none()) else {
            return;
        };
        if self.has_gone_elsewhere(here.session, cx) {
            return self.leaves(cx);
        }
        let waiting = self.cockpit.read(cx).all_that_waits();
        let Some(run) = &mut self.run else {
            return;
        };
        let before = run.place();
        match run.hears(&waiting) {
            Heard::Waits => {}
            Heard::AnsweredElsewhere => self.goes_on_after(motion::TURN, window, cx),
            Heard::Decided => {
                run.decides();
                self.goes_on_after(waits::A_DEED_IS_SEEN, window, cx);
            }
        }
        if self.place() != Some(before) {
            cx.notify();
        }
    }

    fn hears_an_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(card) = self.here().and_then(|here| here.card) else {
            return;
        };
        let is_answered = self.session.read(cx).has_replied(card);
        let Some(run) = self.run.as_mut().filter(|run| !run.is_answered()) else {
            return;
        };
        if is_answered {
            run.decides();
            self.hands.answer();
            self.goes_on_after(motion::TURN, window, cx);
        }
    }

    fn goes_on_after(&mut self, pause: Duration, window: &Window, cx: &mut Context<Self>) {
        let Some(from) = self.here().map(|here| here.session) else {
            return;
        };
        let over = cx.background_executor().timer(pause);
        self.next = Some(cx.spawn_in(window, async move |this, cx| {
            over.await;
            loop {
                let waits = this.update_in(cx, |this, window, cx| {
                    let waits =
                        !this.has_gone_elsewhere(from, cx) && this.somebody_writes(window, cx);
                    if !waits {
                        this.goes_on(from, window, cx);
                    }
                    waits
                });
                if !waits.unwrap_or(false) {
                    return;
                }
                cx.background_executor()
                    .timer(waits::THE_HANDS_ARE_SEEN)
                    .await;
            }
        }));
    }

    fn is_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tally = self.run.as_ref().map(Run::tally).unwrap_or_default();
        if let Some(said) = said(tally) {
            toasts::push(Toast::info(said).key(KEY), window, cx);
        }
        let (place, stood) = (self.began_at.take(), self.panel_stood.take());
        self.leaves(cx);
        self.cockpit.update(cx, |cockpit, cx| {
            if let Some(stood) = stood {
                cockpit.puts_the_panel_back(stood, cx);
            }
            if let Some(place) = place {
                cockpit.goes_back_to(place, cx);
            }
        });
        if self.cockpit.read(cx).shown_session().is_some() {
            let session = self.session.clone();
            window.defer(cx, move |window, cx| {
                session.update(cx, |session, cx| session.focus_composer(window, cx));
            });
        }
    }

    pub(crate) fn leaves(&mut self, cx: &mut Context<Self>) {
        if let Some(run) = self.run.take() {
            let (at, all) = run.place();
            self.told = (at.min(all), all);
            self.turns(false, cx);
        }
        self.next = None;
        self.lands_on = None;
        self.panel_stood = None;
        cx.notify();
    }

    fn turns(&mut self, is_on: bool, cx: &mut Context<Self>) {
        self.turned = Some(turned_at(is_on, self.turned, now(cx)));
        cx.notify();
    }
}

fn said(tally: Tally) -> Option<String> {
    let decided = (tally.decided > 0).then(|| say::triage::decided(tally.decided));
    let put_off = (tally.put_off > 0).then(|| say::triage::put_off(tally.put_off));
    let parts: Vec<String> = decided.into_iter().chain(put_off).collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_line_says_only_what_there_was() {
        let line = |decided, put_off| said(Tally { decided, put_off });
        assert_eq!(line(5, 2).as_deref(), Some("5 decided. 2 put off."));
        assert_eq!(line(3, 0).as_deref(), Some("3 decided."));
        assert_eq!(line(0, 0), None);
    }
}
