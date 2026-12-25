mod acts;
mod face;
mod hem;
mod large;
mod load;

use std::sync::Arc;

use ade_board::{Pair, Stands};
use ade_core::SessionId;
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, EventEmitter, FocusHandle, RenderImage, Subscription, Task};

use crate::cockpit::{Cockpit, Comparison};
use crate::glass::Hung;
use hem::Hem;

pub(crate) use large::open_large;

pub struct Judging {
    cockpit: Entity<Cockpit>,
    session: SessionId,
    at: Option<usize>,
    hem: Hem,
    hung: Hung,
    prints: Option<Prints>,
    loading: Option<Task<()>>,
    focus: FocusHandle,
    has_to_yield: bool,
    _follows: Subscription,
}

struct Prints {
    run: String,
    of: usize,
    before: Option<Arc<RenderImage>>,
    after: Option<Arc<RenderImage>>,
}

pub struct AllJudged;

impl EventEmitter<AllJudged> for Judging {}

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

    pub fn pair(&self, cx: &App) -> Option<Pair> {
        let comparison = self.comparison(cx)?;
        Some(comparison.judged.get(self.at?)?.pair.clone())
    }

    pub fn is_drawn(&self) -> bool {
        self.prints.is_some()
    }

    pub fn share(&self) -> f32 {
        self.hem.rests_at()
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let Some(comparison) = self.comparison(cx) else {
            return;
        };
        let is_still_open = |at: &usize| {
            let judged = comparison.judged.get(*at);
            judged.is_some_and(crate::cockpit::Judged::is_open)
        };
        let is_this_run = self
            .prints
            .as_ref()
            .is_none_or(|prints| prints.run == comparison.run.id);
        if is_this_run && self.at.as_ref().is_some_and(is_still_open) {
            return;
        }
        let was = self.at.take().filter(|_| is_this_run);
        let lane = was.and_then(|at| Some(comparison.judged.get(at)?.pair.lane));
        let mut same_lane = comparison
            .open()
            .filter(|at| Some(comparison.judged[*at].pair.lane) == lane);
        match same_lane.next().or(comparison.open().next()) {
            Some(next) => self.goes_to(next, cx),
            None => {
                cx.emit(AllJudged);
                cx.notify();
            }
        }
    }

    fn goes_to(&mut self, at: usize, cx: &mut Context<Self>) {
        self.at = Some(at);
        self.loads(cx);
        cx.notify();
    }

    fn loads(&mut self, cx: &mut Context<Self>) {
        let Some((comparison, at)) = self.comparison(cx).zip(self.at) else {
            return;
        };
        let run = comparison.run.id.clone();
        let pair = comparison.judged[at].pair.clone();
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
                this.prints = Some(Prints {
                    run,
                    of: at,
                    before,
                    after,
                });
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
        let Some((comparison, at)) = self.comparison(cx).zip(self.at) else {
            return;
        };
        let lane = comparison.judged[at].pair.lane;
        let row = comparison.open();
        let row: Vec<usize> = row
            .filter(|it| comparison.judged[*it].pair.lane == lane)
            .collect();
        let here = row.iter().position(|known| *known == at);
        let next = here.and_then(|here| row.get(here.checked_add_signed(by)?));
        if let Some(next) = next {
            self.goes_to(*next, cx);
        }
    }
}

pub(crate) fn line_of(comparison: &Comparison) -> (String, bool) {
    let open: Vec<&Stands> = comparison
        .open()
        .map(|at| &comparison.judged[at].pair.stands)
        .collect();
    let count = |is: fn(&Stands) -> bool| open.iter().filter(|stands| is(stands)).count();
    let changed = count(|stands| matches!(stands, Stands::Changed(_)));
    let first = count(|stands| *stands == Stands::First);
    let is_accepted = comparison.judged.iter().any(|judged| judged.is_accepted);
    match (changed, first, open.len()) {
        (0, 0, 0) if is_accepted => (say::before::accepted().to_owned(), true),
        (0, 0, 0) => (say::before::looks_same().to_owned(), true),
        (0, 0, _) => (say::before::not_alike_short().to_owned(), false),
        (0, first, _) => (say::before::first_looks(first), false),
        (changed, _, _) => (say::before::screens_changed(changed), false),
    }
}
