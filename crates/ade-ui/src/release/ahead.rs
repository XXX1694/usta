use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ade_release::{Errand, Fault, Going, Offer, Release};
use gpui_kit::{App, AppContext as _, Context, Subscription};

use super::Heard;
use super::hands::Way;
use super::known::newer_than;
use super::stage::{Stage, Trouble};
use super::update::{Shared, Update, flies_once};
use crate::prefs::AppPrefs;
use crate::{layout_memory, prefs};

const QUIT: &str = "quit";
static OUT: Stage = Stage::Out;

#[derive(Default)]
pub(crate) struct Ahead {
    offer: Option<Offer>,
    has_asked: bool,
    is_quiet: bool,
    is_switched_on: bool,
    tried: Option<String>,
    settled: Option<Release>,
    called_off: Option<Release>,
    is_wanted: Arc<AtomicBool>,
    follows: Option<Subscription>,
}

pub(super) fn by_itself(cx: &App) -> bool {
    let chosen = prefs::read(cx);
    chosen.look_for_releases && chosen.updates_itself && prefs::fault(cx).is_none()
}

fn is_refused(there: &Release, cx: &App) -> bool {
    let kept = layout_memory::current(cx).release_refused;
    kept.and_then(|tag| Release::tagged(&tag)).as_ref() == Some(there)
}

pub(super) fn hears_what_came_of_it(is_condemned: bool, cx: &mut App) {
    layout_memory::change(cx, |kept| {
        let left = kept.release_left.take();
        if is_condemned {
            kept.release_refused = left.or_else(|| kept.release.clone());
        }
    });
}

pub(crate) fn goes_in_at_the_end(cx: &mut App) {
    let Some(shared) = cx.try_global::<Shared>() else {
        return;
    };
    let own = shared.0.clone();
    own.update(cx, Update::goes_in);
}

impl Update {
    fn there(&self, cx: &App) -> Option<Release> {
        newer_than(self.here()?, cx)
    }

    fn comes_by_itself(&self, there: &Release, cx: &App) -> bool {
        by_itself(cx)
            && self.way() == Some(Way::Itself)
            && self.ahead.called_off.as_ref() != Some(there)
            && !is_refused(there, cx)
    }

    pub(super) fn is_quiet(&self) -> bool {
        self.ahead.is_quiet
    }

    pub(super) fn speaks(&mut self) {
        self.ahead.is_quiet = false;
    }

    pub(super) fn face(&self) -> &Stage {
        match self.ahead.is_quiet {
            true => &OUT,
            false => &self.stage,
        }
    }

    pub(super) fn is_kept_back(&self, there: &Release, cx: &App) -> bool {
        matches!(self.face(), Stage::Out)
            && self.comes_by_itself(there, cx)
            && self.ahead.settled.as_ref() != Some(there)
    }

    pub(super) fn awaits(&self, cx: &App) -> bool {
        let there = self.there(cx);
        by_itself(cx) && there.is_some_and(|there| !is_refused(&there, cx))
    }

    pub(super) fn hears(&mut self, heard: &Heard, cx: &Context<Self>) {
        self.ahead.has_asked = true;
        let Heard::Answer(answer) = heard else { return };
        self.ahead.offer = Offer::from_answer(answer);
        if matches!(self.stage, Stage::Out) && self.there(cx).is_none() {
            self.sweeps(cx);
        }
    }

    fn sweeps(&self, cx: &App) {
        if let Some(hands) = self.hands() {
            cx.background_spawn(async move { (hands.forgets)() })
                .detach();
        }
    }

    fn has_room_for(&self, there: &Release) -> bool {
        match &self.stage {
            Stage::Out => true,
            Stage::Failed(Trouble::Fault(fault)) => match fault {
                Fault::Stopped { .. } | Fault::Refused | Fault::Taken { .. } => true,
                Fault::Tool { tool } => *tool == QUIT,
                _ => false,
            },
            Stage::Ready(staged) => staged.release != *there,
            _ => false,
        }
    }

    pub(super) fn prepares(&mut self, cx: &mut Context<Self>) {
        let (Some(there), Some(hands)) = (self.there(cx), self.hands()) else {
            return;
        };
        let is_told_of_the_last = layout_memory::current(cx).release_left.is_none();
        let may_begin = self.ahead.has_asked && is_told_of_the_last && self.stays.is_tidy();
        if !may_begin || !self.comes_by_itself(&there, cx) || !self.has_room_for(&there) {
            return;
        }
        let offer = self.ahead.offer.clone();
        let Some(offer) = offer.filter(|offer| offer.release == there) else {
            self.settles(cx);
            return;
        };
        let is_wanted = Arc::new(AtomicBool::new(false));
        self.ahead.is_wanted = Arc::clone(&is_wanted);
        let may_load = move || is_wanted.load(Ordering::Relaxed) || (hands.may_load)();
        let going = Arc::new(Going::only_while(may_load));
        self.stands(Stage::Coming(Arc::clone(&going)), cx);
        self.ahead.is_quiet = true;
        self.ahead.tried = Some(offer.tag.clone());
        self.brings(going, Some(offer), cx);
    }

    pub(super) fn settles(&mut self, cx: &mut Context<Self>) {
        self.ahead.settled = self.there(cx);
        cx.notify();
        cx.defer(flies_once);
    }

    pub(super) fn gives_up(&self, fault: &Fault, cx: &mut Context<Self>) {
        tracing::info!(
            kind = fault.kind(),
            "the new version did not come by itself"
        );
        if fault.is_of_the_file() {
            layout_memory::change(cx, |kept| {
                kept.release_refused.clone_from(&self.ahead.tried);
            });
            self.sweeps(cx);
        }
    }

    pub(super) fn is_wanted(&mut self) {
        self.ahead.called_off = None;
        self.ahead.is_wanted.store(true, Ordering::Relaxed);
    }

    pub(super) fn cancel(&mut self, cx: &mut Context<Self>) {
        self.ahead.called_off = self.there(cx);
        self.stops_the_download(cx);
    }

    pub(super) fn put_off(&mut self, cx: &mut Context<Self>) {
        layout_memory::change(cx, |kept| kept.release_later.clone_from(&kept.release));
        let there = self.there(cx);
        let goes_on = there.is_some_and(|there| self.comes_by_itself(&there, cx));
        match self.stage.clone() {
            Stage::Waiting(staged) => self.stands(Stage::Ready(staged), cx),
            Stage::Coming(_) if !goes_on => self.stops_the_download(cx),
            Stage::Coming(_) => {
                self.ahead.is_quiet = true;
                cx.notify();
            }
            _ => cx.notify(),
        }
    }

    pub(crate) fn comes_to_light(&mut self, cx: &mut Context<Self>) -> bool {
        let Stage::Coming(going) = &self.stage else {
            return false;
        };
        let going = Arc::clone(going);
        let was_quiet = std::mem::take(&mut self.ahead.is_quiet);
        if was_quiet {
            self.tell_how_far(&going, cx);
            cx.notify();
            cx.defer(flies_once);
        }
        was_quiet
    }

    pub(super) fn follows_the_switch(&mut self, cx: &mut Context<Self>) {
        self.ahead.is_switched_on = by_itself(cx);
        self.ahead.follows = Some(cx.observe_global::<AppPrefs>(|update, cx| {
            let is_on = by_itself(cx);
            if std::mem::replace(&mut update.ahead.is_switched_on, is_on) == is_on {
                return;
            }
            match is_on {
                true if update.there(cx).is_some() => update.ask(cx).detach(),
                false if update.ahead.is_quiet => update.stops_the_download(cx),
                _ => cx.notify(),
            }
        }));
    }

    fn goes_in(&mut self, cx: &mut Context<Self>) {
        let (Stage::Ready(staged) | Stage::Waiting(staged)) = &self.stage else {
            return;
        };
        let staged = staged.clone();
        let Some(hands) = self.hands() else { return };
        if !by_itself(cx) || is_refused(&staged.release, cx) {
            return;
        }
        match (hands.begins)(&staged, Errand::Leaves) {
            Ok(()) => {
                let left = Some(staged.release.tag());
                layout_memory::change(cx, |kept| kept.release_left = left);
                self.stands(Stage::Leaving(staged), cx);
            }
            Err(error) => tracing::warn!(%error, "the new version waits for another time"),
        }
    }
}
