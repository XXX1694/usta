mod acts;
mod face;
mod hem;
mod large;
mod line;
mod load;

use std::sync::Arc;

use ade_core::SessionId;
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, EventEmitter, FocusHandle, RenderImage, Subscription, Task};

use crate::cockpit::{Cockpit, Comparison, Judged, LookAt};
use crate::glass::Hung;
use hem::Hem;

pub(crate) use large::open_large;
pub(crate) use line::line_of;

const CHECK: &str = "Check: ";

pub struct Judging {
    cockpit: Entity<Cockpit>,
    session: SessionId,
    at: Option<LookAt>,
    hem: Hem,
    hung: Hung,
    prints: Option<Prints>,
    loading: Option<Task<()>>,
    focus: FocusHandle,
    has_to_yield: bool,
    _follows: Subscription,
}

struct Prints {
    of: LookAt,
    before: Option<Arc<RenderImage>>,
    after: Option<Arc<RenderImage>>,
}

pub struct AllJudged;

impl EventEmitter<AllJudged> for Judging {}

pub(crate) fn step_told(step: &str) -> String {
    let step = step.strip_prefix(CHECK).unwrap_or(step);
    say::again(step).into_owned()
}

fn beside(comparison: &Comparison, judged: &Judged) -> Vec<LookAt> {
    let row = comparison.open();
    row.filter(|other| other.is_on_the_device_of(judged))
        .map(Judged::at)
        .collect()
}

impl Judging {
    pub fn new(cockpit: Entity<Cockpit>, session: SessionId, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&cockpit, |this, _, cx| this.follow(cx));
        cx.on_release(|this, cx| this.let_the_prints_go(cx))
            .detach();
        let mut judging = Self {
            cockpit,
            session,
            at: None,
            hem: Hem::default(),
            hung: Hung::default(),
            prints: None,
            loading: None,
            focus: cx.focus_handle().tab_stop(true),
            has_to_yield: false,
            _follows: follows,
        };
        judging.follow(cx);
        judging
    }

    pub fn session(&self) -> SessionId {
        self.session
    }

    pub(crate) fn yields(&mut self, wanted: bool) {
        self.has_to_yield = wanted;
    }

    pub fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    fn comparison(&self, cx: &App) -> Option<Arc<Comparison>> {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.state().session(self.session)?;
        cockpit.looks_of(session).cloned()
    }

    fn judged(&self, comparison: &Comparison) -> Option<Judged> {
        comparison.find(self.at.as_ref()?).cloned()
    }

    fn shown(&self, cx: &App) -> Option<(Arc<Comparison>, Judged)> {
        let comparison = self.comparison(cx)?;
        let judged = self.judged(&comparison)?;
        Some((comparison, judged))
    }

    pub fn is_drawn(&self) -> bool {
        let of = self.prints.as_ref().map(|prints| &prints.of);
        of.is_some() && of == self.at.as_ref()
    }

    pub fn share(&self) -> f32 {
        self.hem.rests_at()
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let Some(comparison) = self.comparison(cx) else {
            return;
        };
        let known = self.judged(&comparison);
        if known.as_ref().is_some_and(Judged::is_open) {
            return;
        }
        let same_device = known.and_then(|known| beside(&comparison, &known).into_iter().next());
        match same_device.or_else(|| comparison.open().next().map(Judged::at)) {
            Some(next) => self.goes_to(next, cx),
            None => {
                self.at = None;
                cx.emit(AllJudged);
                cx.notify();
            }
        }
    }

    fn goes_to(&mut self, at: LookAt, cx: &mut Context<Self>) {
        self.at = Some(at);
        self.loads(cx);
        cx.notify();
    }

    fn loads(&mut self, cx: &mut Context<Self>) {
        let Some((_, judged)) = self.shown(cx) else {
            return;
        };
        let (of, pair) = (judged.at(), judged.pair);
        let rests = hem::over_the_change(&pair);
        let files = (pair.before.map(|look| look.file), pair.after.file);
        let read = cx.background_spawn(async move {
            let (before, after) = files;
            (
                before.and_then(|file| load::print(&file)),
                load::print(&after),
            )
        });
        self.loading = Some(cx.spawn(async move |this, cx| {
            let (before, after) = read.await;
            this.update(cx, |this, cx| {
                this.let_the_prints_go(cx);
                this.hem.sweeps_to(rests, cx);
                this.prints = Some(Prints { of, before, after });
                cx.notify();
            })
            .ok();
        }));
    }

    fn let_the_prints_go(&mut self, cx: &mut App) {
        let prints = self.prints.take();
        let images = prints.into_iter().flat_map(|it| [it.before, it.after]);
        for image in images.flatten() {
            cx.drop_image(image, None);
        }
    }

    fn steps(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some((comparison, judged)) = self.shown(cx) else {
            return;
        };
        let (row, at) = (beside(&comparison, &judged), judged.at());
        let here = row.iter().position(|known| *known == at);
        let next = here.and_then(|here| row.get(here.checked_add_signed(by)?));
        if let Some(next) = next {
            self.goes_to(next.clone(), cx);
        }
    }
}
