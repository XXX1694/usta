use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_board::{Archived, BoardState, Kept, Limit, Order, RunIs, RunState, Shelf};
use ade_mcp::{BoardView, Listed, ScreenView};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{Context, EventEmitter, Task};

use super::form::Wish;
use super::unread::Unread;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Start,
    Run(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved;

#[derive(Clone, Debug)]
pub struct Past {
    pub id: String,
    pub run: Result<Arc<RunState>, String>,
}

impl From<Archived> for Past {
    fn from(kept: Archived) -> Self {
        Self {
            id: kept.id,
            run: kept.run.map(Arc::new),
        }
    }
}

type Saved = Result<Vec<Kept>, Unread>;

#[derive(Default)]
pub struct Desk {
    engine: Option<BoardView>,
    state: Arc<BoardState>,
    place: Place,
    wish: Wish,
    earlier: Vec<Past>,
    devices: Option<Vec<Listed>>,
    shelves: HashMap<PathBuf, Saved>,
    stand_ins: HashSet<PathBuf>,
    has_stand_in_runs: bool,
    trouble: Option<String>,
    is_starting: bool,
    attached: Option<Task<()>>,
    looking: Option<Task<()>>,
    reading: Option<Task<()>>,
    beginning: Option<Task<()>>,
}

impl EventEmitter<Moved> for Desk {}

fn gist(state: &BoardState) -> Vec<(&str, RunIs, usize)> {
    let over = |run: &RunState| run.lanes.iter().filter(|lane| lane.state.is_over()).count();
    let runs = state.runs.iter();
    runs.map(|run| (run.id.as_str(), run.is, over(run)))
        .collect()
}

impl Desk {
    pub fn attach(
        &mut self,
        engine: impl FnOnce() -> BoardView + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let made = cx.background_spawn(async move { engine() });
        self.attached = Some(cx.spawn(async move |this, cx| {
            let engine = made.await;
            let mut heard = engine.state();
            if this
                .update(cx, |this, cx| {
                    this.engine = Some(engine);
                    this.look_for_earlier(cx);
                })
                .is_err()
            {
                return;
            }
            loop {
                let state = heard.borrow_and_update().clone();
                if this.update(cx, |this, cx| this.receive(state, cx)).is_err()
                    || heard.changed().await.is_err()
                {
                    return;
                }
            }
        }));
    }

    pub fn receive(&mut self, state: Arc<BoardState>, cx: &mut Context<Self>) {
        let moved = gist(&self.state) != gist(&state);
        self.state = state;
        if moved {
            cx.emit(Moved);
        }
        cx.notify();
    }

    pub fn state(&self) -> &BoardState {
        &self.state
    }

    pub fn scenarios_going(&self) -> Vec<&str> {
        let going = self.state.runs.iter().filter(|run| run.is == RunIs::Going);
        going.map(|run| run.scenario.as_str()).collect()
    }

    pub fn limit(&self) -> Limit {
        self.engine
            .as_ref()
            .map_or(self.state.limit, BoardView::limit)
    }

    pub fn place(&self) -> &Place {
        &self.place
    }

    pub fn show(&mut self, place: Place, cx: &mut Context<Self>) {
        if self.place != place {
            self.place = place;
            self.trouble = None;
            cx.notify();
        }
    }

    pub fn wish(&self) -> &Wish {
        &self.wish
    }

    pub fn wish_for(&mut self, wish: Wish, cx: &mut Context<Self>) {
        self.wish = wish;
        self.show(Place::Start, cx);
        cx.notify();
    }

    pub fn shown(&self) -> Option<Arc<RunState>> {
        match &self.place {
            Place::Run(id) => self.run(id),
            Place::Start => None,
        }
    }

    pub fn run(&self, id: &str) -> Option<Arc<RunState>> {
        let known = self.state.run(id).cloned();
        known.or_else(|| {
            let kept = self.earlier.iter().find(|kept| kept.id == id)?;
            kept.run.as_ref().ok().cloned()
        })
    }

    pub fn going(&self, owner: Option<&str>) -> Option<&Arc<RunState>> {
        let going = |run: &&Arc<RunState>| run.is == RunIs::Going;
        let mut newest = self.state.runs.iter().rev().filter(going);
        match owner {
            Some(owner) => newest.find(|run| run.owner == owner),
            None => newest.next(),
        }
    }

    pub fn earlier(&self) -> Vec<Past> {
        let over = self.state.runs.iter().filter(|run| run.is != RunIs::Going);
        let over = over.map(|run| Past {
            id: run.id.clone(),
            run: Ok(Arc::clone(run)),
        });
        let mut all: Vec<Past> = over.collect();
        let kept = self.earlier.iter();
        all.extend(
            kept.filter(|kept| self.state.run(&kept.id).is_none())
                .cloned(),
        );
        all.sort_by(|one, other| other.id.cmp(&one.id));
        all
    }

    pub fn use_earlier(&mut self, earlier: Vec<Archived>, cx: &mut Context<Self>) {
        if !(self.earlier.is_empty() && earlier.is_empty()) {
            cx.emit(Moved);
        }
        self.earlier = earlier.into_iter().map(Past::from).collect();
        cx.notify();
    }

    pub fn stand_in_runs(&mut self, earlier: Vec<Archived>, cx: &mut Context<Self>) {
        self.has_stand_in_runs = true;
        self.use_earlier(earlier, cx);
    }

    fn look_for_earlier(&mut self, cx: &mut Context<Self>) {
        let Some(engine) = self.engine.clone().filter(|_| !self.has_stand_in_runs) else {
            return;
        };
        let found = cx.background_spawn(async move { engine.earlier() });
        self.reading = Some(cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |this, cx| this.use_earlier(found, cx)).ok();
        }));
    }

    pub fn devices(&self) -> Option<&[Listed]> {
        self.devices.as_deref()
    }

    pub fn use_devices(&mut self, devices: Vec<Listed>, cx: &mut Context<Self>) {
        self.devices = Some(devices);
        cx.notify();
    }

    pub fn saved(&self, root: &Path) -> Option<&Saved> {
        self.shelves.get(root)
    }

    pub(super) fn stands_in(&self, root: &Path) -> bool {
        self.stand_ins.contains(root)
    }

    pub fn use_saved(&mut self, root: PathBuf, saved: Saved, cx: &mut Context<Self>) {
        self.shelves.insert(root, saved);
        cx.notify();
    }

    pub fn stand_in(&mut self, root: PathBuf, saved: Vec<Kept>, cx: &mut Context<Self>) {
        self.stand_ins.insert(root.clone());
        self.use_saved(root, Ok(saved), cx);
    }

    pub fn look_around(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let engine = self.engine.clone();
        let folder = root.clone();
        let shelf = cx.background_spawn(async move {
            let read = Shelf::of(&folder).all();
            read.map_err(|said| Unread::of(&folder, said))
        });
        let devices = cx.background_spawn(async move { engine.map(|engine| engine.devices()) });
        self.looking = Some(cx.spawn(async move |this, cx| {
            let saved = shelf.await;
            let read = this.update(cx, |this, cx| {
                if !this.stand_ins.contains(&root) {
                    this.use_saved(root, saved, cx);
                }
            });
            if read.is_err() {
                return;
            }
            if let Some(devices) = devices.await {
                this.update(cx, |this, cx| this.use_devices(devices, cx))
                    .ok();
            }
        }));
    }

    pub fn screen(&self, run: &RunState, lane: usize) -> Option<ScreenView> {
        self.engine.as_ref()?.screen(run, run.lanes.get(lane)?)
    }

    pub fn trouble(&self) -> Option<&str> {
        self.trouble.as_deref()
    }

    pub fn is_starting(&self) -> bool {
        self.is_starting
    }

    pub fn start(&mut self, order: Order, cx: &mut Context<Self>) {
        let Some(engine) = self.engine.clone() else {
            self.trouble = Some(say::board::device_tools_of_usta().to_owned());
            cx.notify();
            return;
        };
        if self.is_starting {
            return;
        }
        (self.is_starting, self.trouble) = (true, None);
        cx.notify();
        let started = cx.background_spawn(async move {
            let started = engine.start(order);
            (started, engine.state().borrow().clone())
        });
        self.beginning = Some(cx.spawn(async move |this, cx| {
            let (started, state) = started.await;
            this.update(cx, |this, cx| {
                this.is_starting = false;
                match started {
                    Ok(id) => {
                        this.place = Place::Run(id);
                        this.receive(state, cx);
                    }
                    Err(why) => {
                        this.trouble = Some(why);
                        cx.notify();
                    }
                }
            })
            .ok();
        }));
    }

    pub fn stop(&self, run: &str, cx: &mut Context<Self>) {
        self.ask(cx, run, |engine, run| engine.stop(run));
    }

    pub fn stop_lane(&self, run: &str, lane: usize, cx: &mut Context<Self>) {
        self.ask(cx, run, move |engine, run| engine.stop_lane(run, lane));
    }

    fn ask(
        &self,
        cx: &mut Context<Self>,
        run: &str,
        ask: impl FnOnce(&BoardView, &str) -> bool + Send + 'static,
    ) {
        let (Some(engine), run) = (self.engine.clone(), run.to_owned()) else {
            return;
        };
        cx.background_spawn(async move {
            if !ask(&engine, &run) {
                tracing::debug!(run, "the run was over already");
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::TestAppContext;

    use super::*;

    #[gpui_kit::test]
    fn a_run_found_in_the_archive_reaches_the_chat(cx: &mut TestAppContext) {
        let desk = cx.update(|cx| cx.new(|_| Desk::default()));
        let told = Rc::new(Cell::new(0));
        let heard = Rc::clone(&told);
        let _listens =
            cx.update(|cx| cx.subscribe(&desk, move |_, _: &Moved, _| heard.set(heard.get() + 1)));
        let kept = Archived {
            id: "run-1".to_owned(),
            page: None,
            run: Ok(RunState::default()),
        };
        desk.update(cx, |desk, cx| desk.use_earlier(vec![kept], cx));
        assert!(desk.read_with(cx, |desk, _| desk.run("run-1").is_some()));
        assert_eq!(told.get(), 1, "the row of the run is drawn again");
        desk.update(cx, |desk, cx| desk.use_earlier(Vec::new(), cx));
        assert_eq!(told.get(), 2);
        desk.update(cx, |desk, cx| desk.use_earlier(Vec::new(), cx));
        assert_eq!(told.get(), 2, "nothing moved");
    }
}
