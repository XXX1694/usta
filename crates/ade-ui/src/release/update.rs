use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::time;
use ade_release::{Came, Fault, Going, Offer, Place, Release, Staged};
use gpui_kit::{App, AppContext as _, Context, Entity, Global, Task};

use super::flight::{Flight, Slot};
use super::hands::{Brought, Hands, Way};
use super::{Door, Heard};
use crate::feather::Mood;
use crate::motion::now;
use crate::{layout_memory, prefs};

const A_DAY: i64 = 24 * 60 * 60;
const LOOKS_EVERY: Duration = Duration::from_secs(60 * 60);
const WHOLE: u8 = 100;
const TELLS_EVERY: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    Fault(Fault),
    DidNotStart,
}

#[derive(Clone, Debug, Default)]
pub(crate) enum Stage {
    #[default]
    Out,
    Coming(Arc<Going>),
    Ready(Staged),
    Waiting(Staged),
    Leaving(Staged),
    Downloaded(PathBuf),
    Failed(Trouble),
}

impl Stage {
    pub(super) fn mood(&self) -> Mood {
        let of = |percent: u8| f32::from(percent) / f32::from(WHOLE);
        match self {
            Stage::Coming(going) if going.is_checking() => Mood::Checked,
            Stage::Coming(going) => Mood::Filled(of(going.percent())),
            Stage::Failed(Trouble::Fault(Fault::Stopped { at })) => Mood::Broken(of(*at)),
            Stage::Failed(_) => Mood::Broken(1.0),
            _ => Mood::Whole,
        }
    }

    pub(super) fn staged(&self) -> Option<&Staged> {
        match self {
            Stage::Ready(staged) | Stage::Waiting(staged) | Stage::Leaving(staged) => Some(staged),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(crate) struct Update {
    here: Option<Release>,
    door: Option<Door>,
    hands: Option<Hands>,
    way: Option<Way>,
    pub(super) stage: Stage,
    pub(super) waits: Option<Task<()>>,
    pub(super) slot: Slot,
    flies_since: Option<Instant>,
    work: Option<Task<()>>,
    _looks: Option<Task<()>>,
    _tells: Option<Task<()>>,
}

struct Shared(Entity<Update>);

impl Global for Shared {}

pub(crate) fn update(cx: &mut App) -> Entity<Update> {
    if let Some(shared) = cx.try_global::<Shared>() {
        return shared.0.clone();
    }
    let update = cx.new(|_| Update::default());
    cx.set_global(Shared(update.clone()));
    cx.on_app_quit(|cx| {
        let work = update_work(cx);
        async move {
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

pub(super) fn known(cx: &App) -> Option<&Update> {
    Some(cx.try_global::<Shared>()?.0.read(cx))
}

pub fn watch(version: &str, build: Option<&str>, door: Door, hands: Hands, cx: &mut App) {
    let here = Release::installed(version, build);
    update(cx).update(cx, |update, cx| {
        update.here = here;
        update.door = Some(door);
        update.hands = Some(hands);
        update.way = None;
        update._looks = Some(cx.spawn(async move |this, cx| {
            loop {
                let asked = this.update(cx, |update, cx| {
                    update.learn_the_way(cx);
                    is_due(cx).then(|| update.ask(cx))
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

pub fn arrive(room: PathBuf, cx: &mut App) {
    let looked = cx.background_spawn(async move {
        let place = std::env::current_exe().ok();
        let place = place.and_then(|program| Place::of(&program).ok());
        ade_release::arrive(&room, place.as_ref())
    });
    let update = update(cx);
    cx.spawn(async move |cx| {
        let came = looked.await;
        update.update(cx, |update, cx| update.came(came, cx));
    })
    .detach();
}

fn is_due(cx: &App) -> bool {
    let asked = layout_memory::current(cx).release_asked_at;
    let now = time::now().timestamp();
    let is_old = asked.is_none_or(|asked| !(0..A_DAY).contains(&(now - asked)));
    prefs::read(cx).look_for_releases && is_old
}

fn note(heard: &Heard, cx: &mut App) {
    if *heard == Heard::Nobody {
        return;
    }
    let now = time::now().timestamp();
    layout_memory::change(cx, |kept| {
        kept.release_asked_at = Some(now);
        if let Heard::Answer(answer) = heard {
            kept.release = Offer::tag_in(answer).or(kept.release.take());
            kept.release_notes = Offer::notes_in(answer);
        }
    });
}

pub(super) fn newer(cx: &App) -> Option<Release> {
    let here = known(cx)?.here.as_ref()?;
    let tag = layout_memory::current(cx).release?;
    let there = Release::tagged(&tag)?;
    (prefs::read(cx).look_for_releases && there.is_newer_than(here)).then_some(there)
}

pub(super) fn is_shown(cx: &App) -> bool {
    let Some(own) = known(cx) else { return false };
    let is_here = own.stage.staged().is_some() || newer(cx).is_some();
    is_here && own.way.is_some()
}

pub(super) fn shown_release(cx: &App) -> Option<Release> {
    let staged = known(cx)?.stage.staged();
    let staged = staged.map(|staged| staged.release.clone());
    staged.or_else(|| newer(cx))
}

pub(super) fn is_put_off(cx: &App) -> bool {
    let kept = layout_memory::current(cx);
    kept.release.is_some() && kept.release_later == kept.release
}

impl Update {
    pub(super) fn here(&self) -> Option<&Release> {
        self.here.as_ref()
    }

    pub(super) fn way(&self) -> Option<Way> {
        self.way
    }

    pub(super) fn is_watching(&self) -> bool {
        self.door.is_some()
    }

    pub(super) fn flight(&self, cx: &App) -> Option<Flight> {
        let since = self.flies_since.filter(|_| !cx.reduce_motion())?;
        Flight::after(now(cx).saturating_duration_since(since))
    }

    pub(super) fn turns(&mut self, stage: Stage, cx: &mut Context<Self>) {
        self.stage = stage;
        self.waits = None;
        cx.notify();
    }

    fn call_off(&self) {
        if let Stage::Coming(going) = &self.stage {
            going.cancel();
        }
    }

    pub(super) fn cancel(&mut self, cx: &mut Context<Self>) {
        self.call_off();
        self.turns(Stage::Out, cx);
    }

    pub(super) fn put_off(&mut self, cx: &mut Context<Self>) {
        layout_memory::change(cx, |kept| kept.release_later.clone_from(&kept.release));
        match &self.stage {
            Stage::Waiting(staged) => self.turns(Stage::Ready(staged.clone()), cx),
            Stage::Coming(_) => self.cancel(cx),
            _ => cx.notify(),
        }
    }

    fn came(&mut self, came: Came, cx: &mut Context<Self>) {
        if came.did_not_start {
            tracing::warn!("the new version did not start, the old one is back");
            self.turns(Stage::Failed(Trouble::DidNotStart), cx);
        }
        if came.is_new {
            tracing::info!("the new version stands in its place");
        }
    }

    pub(super) fn ask(&mut self, cx: &mut Context<Self>) -> Task<Heard> {
        let Some(door) = self.door.clone() else {
            return Task::ready(Heard::Nobody);
        };
        cx.spawn(async move |this, cx| {
            let heard = cx.background_spawn(async move { door() }).await;
            this.update(cx, |update, cx| {
                note(&heard, cx);
                update.learn_the_way(cx);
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
                    cx.notify();
                });
                cx.update(flies_once);
            })
            .detach();
        });
    }

    pub(super) fn begin(&mut self, cx: &mut Context<Self>) {
        let (Some(hands), Some(here), Some(way)) =
            (self.hands.clone(), self.here.clone(), self.way)
        else {
            return;
        };
        if matches!(self.stage, Stage::Coming(_) | Stage::Leaving(_)) {
            return;
        }
        layout_memory::change(cx, |kept| kept.release_later = None);
        let going = Arc::new(Going::default());
        self.turns(Stage::Coming(Arc::clone(&going)), cx);
        self.tell_how_far(&going, cx);
        let before = self.work.take();
        let own = Arc::clone(&going);
        self.work = Some(cx.spawn(async move |this, cx| {
            if let Some(before) = before {
                before.await;
            }
            let Ok(asked) = this.update(cx, |update, cx| update.ask(cx)) else {
                return;
            };
            let heard = asked.await;
            let brought = cx.background_spawn(async move {
                let offer = offered(&heard, &here)?;
                (hands.brings)(&offer, way, &going)
            });
            let brought = brought.await;
            this.update(cx, |update, cx| update.has_brought(brought, &own, cx))
                .ok();
        }));
    }

    fn has_brought(
        &mut self,
        brought: Result<Brought, Fault>,
        own: &Arc<Going>,
        cx: &mut Context<Self>,
    ) {
        let is_ours = matches!(&self.stage, Stage::Coming(going) if Arc::ptr_eq(going, own));
        if !is_ours {
            return;
        }
        let stage = match brought {
            Ok(Brought::Staged(staged)) => Stage::Ready(staged),
            Ok(Brought::Image(image)) => Stage::Downloaded(image),
            Err(Fault::Cancelled) => Stage::Out,
            Err(fault) => {
                tracing::warn!(kind = fault.kind(), "the update did not come");
                Stage::Failed(Trouble::Fault(fault))
            }
        };
        self.turns(stage, cx);
    }

    fn tell_how_far(&mut self, going: &Arc<Going>, cx: &mut Context<Self>) {
        let own = Arc::clone(going);
        self._tells = Some(cx.spawn(async move |this, cx| {
            let mut told = (own.percent(), own.is_checking());
            loop {
                cx.background_executor().timer(TELLS_EVERY).await;
                let goes_on = this.update(cx, |update, cx| {
                    let now = (own.percent(), own.is_checking());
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
        let begun = (hands.begins)(&staged);
        let has_begun = begun.is_ok();
        let stage = match begun {
            Ok(()) => Stage::Leaving(staged),
            Err(_) => {
                tracing::warn!(kind = "start", "the update did not come");
                Stage::Failed(Trouble::Fault(Fault::Tool { tool: "start" }))
            }
        };
        self.turns(stage, cx);
        has_begun
    }
}

fn flies_once(cx: &mut App) {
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
