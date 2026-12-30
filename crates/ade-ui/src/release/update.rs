use std::cell::Cell;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_release::{Arrival, Back, Errand, Fault, Going, Hold, Offer, Release, Staged};
use gpui_kit::{App, AppContext as _, Context, Entity, Global, Pixels, Point, Task, Window, point};

use super::ahead::Ahead;
use super::flight::{Flight, Slot};
use super::frame::{self, Frame};
use super::hands::{Brought, Hands, Way};
use super::known::{is_due, is_put_off, is_shown, newer, note};
use super::stage::{Stage, Trouble};
use super::stays::Stays;
use super::{Door, Heard, stays};
use crate::layout_memory;
use crate::motion::now;

const LOOKS_EVERY: Duration = Duration::from_secs(60 * 60);
const TELLS_EVERY: Duration = Duration::from_millis(100);

#[derive(Default)]
pub(crate) struct Update {
    here: Option<Release>,
    door: Option<Door>,
    hands: Option<Hands>,
    way: Option<Way>,
    pub(super) stage: Stage,
    pub(super) ahead: Ahead,
    pub(super) waits: Option<Task<()>>,
    pub(super) slot: Slot,
    flies_since: Option<Instant>,
    turns: Option<(frame::Way, Cell<Option<Instant>>)>,
    folds_at: Option<(f32, f32)>,
    work: Option<Task<()>>,
    _looks: Option<Task<()>>,
    _tells: Option<Task<()>>,
    pub(super) stays: Stays,
    hold: Option<Hold>,
}

pub(super) struct Shared(pub(super) Entity<Update>);

impl Global for Shared {}

pub(crate) fn update(cx: &mut App) -> Entity<Update> {
    if let Some(shared) = cx.try_global::<Shared>() {
        return shared.0.clone();
    }
    let update = cx.new(|_| Update::default());
    cx.set_global(Shared(update.clone()));
    cx.on_app_quit(|cx| {
        let work = update_work(cx);
        let stays = stays::leaves(cx);
        async move {
            stays.await;
            if let Some(work) = work {
                work.await;
            }
        }
    })
    .detach();
    update
}

fn update_work(cx: &mut App) -> Option<Task<()>> {
    update(cx).update(cx, |update, _| {
        update.call_off();
        update.work.take()
    })
}

pub fn watch(version: &str, build: Option<&str>, door: Door, hands: Hands, cx: &mut App) {
    let here = Release::installed(version, build);
    update(cx).update(cx, |update, cx| {
        update.here = here;
        update.door = Some(door);
        update.hands = Some(hands);
        update.way = None;
        update.follows_the_switch(cx);
        update._looks = Some(cx.spawn(async move |this, cx| {
            let mut is_a_start = true;
            loop {
                let asked = this.update(cx, |update, cx| {
                    update.learn_the_way(cx);
                    let is_a_start = std::mem::take(&mut is_a_start);
                    let asks = is_due(is_a_start, cx) || is_a_start && update.awaits(cx);
                    asks.then(|| update.ask(cx))
                });
                let Ok(asked) = asked else { return };
                if let Some(asked) = asked {
                    asked.await;
                }
                cx.background_executor().timer(LOOKS_EVERY).await;
            }
        }));
    });
}

impl Update {
    pub(super) fn here(&self) -> Option<&Release> {
        self.here.as_ref()
    }

    pub(super) fn way(&self) -> Option<Way> {
        self.way
    }

    pub(super) fn hands(&self) -> Option<Hands> {
        self.hands.clone()
    }

    pub(super) fn is_watching(&self) -> bool {
        self.door.is_some()
    }

    pub(super) fn flight(&self, cx: &App) -> Option<Flight> {
        let since = self.flies_since.filter(|_| !cx.reduce_motion())?;
        Flight::after(now(cx).saturating_duration_since(since))
    }

    pub(super) fn turns(&self) -> bool {
        self.turns.is_some()
    }

    pub(super) fn frame(&self, cx: &App) -> Option<Frame> {
        let (way, since) = self.turns.as_ref().filter(|_| !cx.reduce_motion())?;
        let now = now(cx);
        let begun = since.get().unwrap_or(now);
        since.set(Some(begun));
        Frame::new(*way, now.saturating_duration_since(begun))
    }

    pub(super) fn stands_at(&self, window: &Window) -> Point<Pixels> {
        let at = self.folds_at.map(|(x, y)| point(x.into(), y.into()));
        let size = window.viewport_size();
        at.unwrap_or_else(|| point(size.width / 2.0, size.height / 2.0))
    }

    pub(super) fn stands(&mut self, stage: Stage, cx: &mut Context<Self>) {
        self.stage = stage;
        self.waits = None;
        self.speaks();
        if self.stage.staged().is_none() {
            self.hold = None;
        }
        cx.notify();
    }

    fn call_off(&self) {
        if let Stage::Coming(going) = &self.stage {
            going.cancel();
        }
    }

    pub(super) fn stops_the_download(&mut self, cx: &mut Context<Self>) {
        self.call_off();
        self.stands(Stage::Out, cx);
    }

    pub(super) fn is_spoiled(&mut self, cx: &mut Context<Self>) {
        if matches!(self.stage, Stage::Downloaded(_)) {
            self.stands(Stage::Failed(Trouble::Fault(Fault::Damaged)), cx);
        }
    }

    pub(super) fn is_back(&mut self, back: Back, cx: &mut Context<Self>) {
        match &back {
            Back::DidNotStart => {
                tracing::warn!("the new version did not start, the old one is back");
            }
            Back::Refused(fault) => {
                tracing::warn!(kind = fault.kind(), "the new version was not put in place");
            }
        }
        self.stands(Stage::Failed(back.into()), cx);
    }

    pub(super) fn ask(&mut self, cx: &mut Context<Self>) -> Task<Heard> {
        let Some(door) = self.door.clone() else {
            return Task::ready(Heard::Nobody);
        };
        cx.spawn(async move |this, cx| {
            let heard = cx.background_spawn(async move { door() }).await;
            this.update(cx, |update, cx| {
                note(&heard, cx);
                update.hears(&heard, cx);
                update.learn_the_way(cx);
                update.prepares(cx);
                cx.notify();
            })
            .ok();
            cx.update(flies_once);
            heard
        })
    }

    fn learn_the_way(&mut self, cx: &mut Context<Self>) {
        let is_known = self.way.is_some();
        let Some(hands) = self.hands.clone().filter(|_| !is_known) else {
            return;
        };
        let offers = cx.entity();
        cx.defer(move |cx| {
            if newer(cx).is_none() {
                return;
            }
            let found = cx.background_spawn(async move { (hands.finds)() });
            cx.spawn(async move |cx| {
                let found = found.await;
                offers.update(cx, |update, cx| {
                    update.way = Some(found);
                    update.prepares(cx);
                    cx.notify();
                });
                cx.update(flies_once);
            })
            .detach();
        });
    }

    pub(super) fn begin(&mut self, cx: &mut Context<Self>) {
        let is_ready_to_begin = self.hands.is_some() && self.here.is_some() && self.way.is_some();
        if !is_ready_to_begin || matches!(self.stage, Stage::Leaving(_)) {
            return;
        }
        self.is_wanted();
        if self.comes_to_light(cx) || matches!(self.stage, Stage::Coming(_)) {
            return;
        }
        layout_memory::change(cx, |kept| kept.release_later = None);
        let going = Arc::new(Going::default());
        self.stands(Stage::Coming(Arc::clone(&going)), cx);
        self.tell_how_far(&going, cx);
        self.brings(going, None, cx);
    }

    pub(super) fn brings(
        &mut self,
        going: Arc<Going>,
        offer: Option<Offer>,
        cx: &mut Context<Self>,
    ) {
        let (Some(hands), Some(here), Some(way)) = (self.hands(), self.here.clone(), self.way)
        else {
            return;
        };
        let before = self.work.take();
        let own = Arc::clone(&going);
        self.work = Some(cx.spawn(async move |this, cx| {
            if let Some(before) = before {
                before.await;
            }
            let offer = match offer {
                Some(offer) => Ok(offer),
                None => {
                    let Ok(asked) = this.update(cx, |update, cx| update.ask(cx)) else {
                        return;
                    };
                    offered(&asked.await, &here)
                }
            };
            let brought = cx.background_spawn(async move {
                let offer = offer?;
                let brought = (hands.brings)(&offer, way, &going)?;
                let hold = match &brought {
                    Brought::Staged(staged) => Some(Hold::on(&[&staged.bundle])),
                    Brought::Image(_) => None,
                };
                Ok::<_, Fault>((brought, hold))
            });
            let brought = brought.await;
            this.update(cx, |update, cx| update.has_brought(brought, &own, cx))
                .ok();
        }));
    }

    fn has_brought(
        &mut self,
        brought: Result<(Brought, Option<Hold>), Fault>,
        own: &Arc<Going>,
        cx: &mut Context<Self>,
    ) {
        let is_ours = matches!(&self.stage, Stage::Coming(going) if Arc::ptr_eq(going, own));
        if !is_ours {
            return;
        }
        let stage = match brought {
            Ok((Brought::Staged(staged), hold)) => {
                self.hold = hold;
                Stage::Ready(staged)
            }
            Ok((Brought::Image(image), _)) => Stage::Downloaded(image),
            Err(Fault::Cancelled) => Stage::Out,
            Err(fault) if self.is_quiet() => {
                self.gives_up(&fault, cx);
                match &fault {
                    Fault::Tool {
                        tool: "quit" | "exchange" | "start",
                    } => {
                        tracing::warn!(kind = fault.kind(), "the quiet update did not come");
                        Stage::Failed(Trouble::Fault(fault))
                    }
                    _ => Stage::Out,
                }
            }
            Err(fault) => {
                tracing::warn!(kind = fault.kind(), "the update did not come");
                Stage::Failed(Trouble::Fault(fault))
            }
        };
        self.stands(stage, cx);
        self.settles(cx);
    }

    pub(super) fn tell_how_far(&mut self, going: &Arc<Going>, cx: &mut Context<Self>) {
        let own = Arc::clone(going);
        self._tells = Some(cx.spawn(async move |this, cx| {
            let mut told = (own.percent(), own.is_checking(), own.phase());
            loop {
                cx.background_executor().timer(TELLS_EVERY).await;
                let goes_on = this.update(cx, |update, cx| {
                    let now = (own.percent(), own.is_checking(), own.phase());
                    if now != told {
                        told = now;
                        cx.notify();
                    }
                    matches!(&update.stage, Stage::Coming(going) if Arc::ptr_eq(going, &own))
                });
                if !goes_on.unwrap_or_default() {
                    return;
                }
            }
        }));
    }

    pub(super) fn starts_the_new_one(&mut self, staged: Staged, cx: &mut Context<Self>) -> bool {
        let Some(hands) = self.hands.clone() else {
            return false;
        };
        let begun = (hands.begins)(&staged, Errand::Restarts);
        let has_begun = begun.is_ok();
        let stage = match begun {
            Ok(()) => {
                self.folds_at = self.slot.get().map(|at| (at.x.into(), at.y.into()));
                self.turns = Some((frame::Way::Folds, Cell::default()));
                let left = Some(staged.release.tag());
                layout_memory::change(cx, |kept| {
                    kept.release_folds_at = self.folds_at;
                    kept.release_left = left;
                });
                Stage::Leaving(staged)
            }
            Err(_) => {
                tracing::warn!(kind = "start", "the update did not come");
                Stage::Failed(Trouble::Fault(Fault::Tool { tool: "start" }))
            }
        };
        self.stands(stage, cx);
        has_begun
    }
}

pub(crate) fn unfolds(room: &Path, cx: &mut App) {
    let program = std::env::current_exe().ok();
    let arrival = program.and_then(|program| Arrival::of(&program, room));
    let folds_at = layout_memory::current(cx).release_folds_at;
    if folds_at.is_none() {
        return;
    }
    layout_memory::change(cx, |kept| kept.release_folds_at = None);
    if !arrival.is_some_and(|arrival| arrival.is_new()) {
        return;
    }
    update(cx).update(cx, |update, _| {
        update.folds_at = folds_at;
        update.turns = Some((frame::Way::Unfolds, Cell::default()));
    });
}

pub(super) fn flies_once(cx: &mut App) {
    let kept = layout_memory::current(cx);
    if !is_shown(cx) || is_put_off(cx) || kept.release_flown == kept.release {
        return;
    }
    layout_memory::change(cx, |kept| kept.release_flown.clone_from(&kept.release));
    let since = now(cx);
    update(cx).update(cx, |update, cx| {
        update.flies_since = Some(since);
        cx.notify();
    });
}

fn offered(heard: &Heard, here: &Release) -> Result<Offer, Fault> {
    let Heard::Answer(answer) = heard else {
        return Err(Fault::Stopped { at: 0 });
    };
    Offer::from_answer(answer)
        .filter(|offer| offer.release.is_newer_than(here))
        .ok_or(Fault::AnotherVersion)
}
