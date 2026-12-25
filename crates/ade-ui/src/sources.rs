use std::collections::{HashMap, HashSet};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{ProjectId, SessionId, time};
use ade_project::{LogSource, LogSources};
use ade_services::{Log, Page, Pipe};
use chrono::{DateTime, Utc};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Subscription, Task, Window};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::terminals::{TabId, Terminals};
use crate::tokens::services;

const PIPES: &str = "pipes";
const ASKS_WITH: [char; 2] = [':', '?'];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    pub project: ProjectId,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flowing {
    Stopped,
    StoppedAt(DateTime<Utc>),
    StoppedWithTheWindow,
    Asks,
    Flows,
}

struct Running {
    session: SessionId,
    tab: TabId,
    log: Arc<Log>,
    hears: Task<()>,
    waits_for_its_end: Option<Task<()>>,
    _looks: Task<()>,
}

struct Begun {
    line: String,
    log: Log,
    poked: UnboundedReceiver<()>,
}

pub struct Sources {
    terminals: Entity<Terminals>,
    home: Option<PathBuf>,
    known: HashMap<ProjectId, Vec<LogSource>>,
    pages: HashMap<Place, Arc<Page>>,
    ended: HashMap<Place, DateTime<Utc>>,
    running: HashMap<Place, Running>,
    starting: Option<(Place, Task<()>)>,
    pretended: HashSet<Place>,
    left: HashMap<Place, (SessionId, TabId)>,
    saving: Option<Task<()>>,
    _follows: Subscription,
}

fn begins(folder: &std::path::Path, shell: &str, command: &str) -> io::Result<Begun> {
    let pipe = Pipe::made_in(folder)?;
    let line = pipe.line(shell, command);
    let (pokes, poked) = unbounded_channel();
    let log = Log::of_a_terminal(pipe, services::LOG_BEAT, move || {
        let _ = pokes.send(());
    })?;
    Ok(Begun { line, log, poked })
}

impl Sources {
    pub fn new(terminals: Entity<Terminals>, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&terminals, |this, _, cx| this.mind(cx));
        Self {
            terminals,
            home: None,
            known: HashMap::new(),
            pages: HashMap::new(),
            ended: HashMap::new(),
            running: HashMap::new(),
            starting: None,
            pretended: HashSet::new(),
            left: HashMap::new(),
            saving: None,
            _follows: follows,
        }
    }

    pub fn use_home(&mut self, home: PathBuf) {
        self.home = Some(home);
    }

    pub fn of(&self, project: ProjectId) -> &[LogSource] {
        self.known.get(&project).map_or(&[], Vec::as_slice)
    }

    pub fn page(&self, place: &Place) -> Option<&Arc<Page>> {
        self.pages.get(place)
    }

    pub fn look(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(home) = self.home.clone() else {
            return;
        };
        if self.known.contains_key(&project) {
            return;
        }
        let reads = cx.background_spawn(async move { LogSources::at(&home).load(project) });
        cx.spawn(async move |this, cx| {
            let read = reads.await;
            let read = read.unwrap_or_else(|error| {
                tracing::warn!(%error, "the logs of a project were not read");
                Vec::new()
            });
            let _ = this.update(cx, |this, cx| {
                let known = this.known.entry(project).or_default();
                for source in read {
                    if !known.iter().any(|known| known.name == source.name) {
                        known.push(source);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(home) = self.home.clone() else {
            return;
        };
        let sources = self.of(project).to_vec();
        let before = self.saving.take();
        self.saving = Some(cx.background_spawn(async move {
            if let Some(before) = before {
                before.await;
            }
            if let Err(error) = LogSources::at(&home).save(project, &sources) {
                tracing::warn!(%error, "the logs of a project were not kept");
            }
        }));
    }

    pub fn keep(&mut self, project: ProjectId, source: LogSource, cx: &mut Context<Self>) {
        let known = self.known.entry(project).or_default();
        match known.iter_mut().find(|known| known.name == source.name) {
            Some(known) => known.command = source.command,
            None => known.push(source),
        }
        self.save(project, cx);
        cx.notify();
    }

    pub fn forget(&mut self, place: &Place, cx: &mut Context<Self>) {
        self.stop(place, cx);
        self.pages.remove(place);
        self.ended.remove(place);
        if let Some(known) = self.known.get_mut(&place.project) {
            known.retain(|known| known.name != place.name);
        }
        self.save(place.project, cx);
        cx.notify();
    }

    fn source(&self, place: &Place) -> Option<&LogSource> {
        let mut known = self.of(place.project).iter();
        known.find(|known| known.name == place.name)
    }

    fn is_on(&mut self, place: &Place, is_on: bool, cx: &mut Context<Self>) {
        let known = self.known.get_mut(&place.project);
        let known = known.and_then(|all| all.iter_mut().find(|known| known.name == place.name));
        if let Some(known) = known.filter(|known| known.was_on != is_on) {
            known.was_on = is_on;
            self.save(place.project, cx);
        }
    }

    pub fn flowing(&self, place: &Place, cx: &App) -> Flowing {
        if let Some(running) = self.running.get(place) {
            let has_come = self.page(place).is_some_and(|page| !page.lines.is_empty());
            let asks = !has_come && self.asks(running, cx);
            return if asks { Flowing::Asks } else { Flowing::Flows };
        }
        if self.is_starting(place) || self.pretended.contains(place) {
            return Flowing::Flows;
        }
        if let Some(at) = self.ended.get(place) {
            return Flowing::StoppedAt(*at);
        }
        match self.source(place).is_some_and(|source| source.was_on) {
            true => Flowing::StoppedWithTheWindow,
            false => Flowing::Stopped,
        }
    }

    fn asks(&self, running: &Running, cx: &App) -> bool {
        let terminals = self.terminals.read(cx);
        let tab = terminals.tab(running.session, running.tab);
        let last = tab.and_then(|tab| tab.view.read(cx).last_lines(1));
        last.is_some_and(|last| last.trim_end().ends_with(ASKS_WITH))
    }

    fn is_starting(&self, place: &Place) -> bool {
        let starting = self.starting.as_ref();
        starting.is_some_and(|(known, _)| known == place)
    }

    pub fn start(
        &mut self,
        place: Place,
        session: SessionId,
        root: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.starting.is_some() || self.running.contains_key(&place) {
            return;
        }
        let command = self.source(&place).map(|source| source.command.clone());
        let (Some(home), Some(command)) = (self.home.clone(), command) else {
            return;
        };
        let shell = self.terminals.read(cx).shell().to_owned();
        let begins =
            cx.background_spawn(async move { begins(&home.join(PIPES), &shell, &command) });
        let starts = place.clone();
        let task = cx.spawn_in(window, async move |this, cx| {
            let begun = begins.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.starting = None;
                match begun {
                    Ok(begun) => this.flows(starts, session, root, begun, window, cx),
                    Err(error) => {
                        tracing::warn!(%error, "a log was not begun");
                        this.ended.insert(starts, time::now());
                    }
                }
                cx.notify();
            });
        });
        self.pages.remove(&place);
        self.starting = Some((place, task));
        cx.notify();
    }

    fn flows(
        &mut self,
        place: Place,
        session: SessionId,
        root: PathBuf,
        begun: Begun,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Begun {
            line,
            log,
            mut poked,
        } = begun;
        let name = place.name.clone();
        let left = self.left.remove(&place);
        let tab = self.terminals.update(cx, |terminals, cx| {
            if let Some((session, tab)) = left {
                terminals.close(session, tab, cx);
            }
            terminals.open_log(session, &root, name, &line, window, cx)
        });
        let log = Arc::new(log);
        let (of, reads) = (place.clone(), Arc::clone(&log));
        let hears = cx.spawn(async move |this, cx| {
            while poked.recv().await.is_some() {
                while poked.try_recv().is_ok() {}
                let read = Arc::clone(&reads);
                let page = cx.background_spawn(async move { Arc::new(read.page()) });
                let page = page.await;
                let told = this.update(cx, |this, cx| this.turns(&of, page, cx));
                if told.is_err() {
                    return;
                }
            }
        });
        let running = Running {
            session,
            tab,
            log,
            hears,
            waits_for_its_end: None,
            _looks: Self::looks_until_it_speaks(place.clone(), cx),
        };
        self.ended.remove(&place);
        self.running.insert(place.clone(), running);
        self.is_on(&place, true, cx);
    }

    fn looks_until_it_speaks(place: Place, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                let beat = cx.background_executor().timer(services::ASKS_BEAT);
                beat.await;
                let is_silent = this.update(cx, |this, cx| {
                    let page = this.page(&place);
                    let is_silent = page.is_none_or(|page| page.lines.is_empty());
                    if is_silent {
                        cx.notify();
                    }
                    is_silent
                });
                if !is_silent.unwrap_or(false) {
                    return;
                }
            }
        })
    }

    fn turns(&mut self, place: &Place, page: Arc<Page>, cx: &mut Context<Self>) {
        let is_over = page.is_over;
        self.pages.insert(place.clone(), page);
        if is_over {
            self.ends(place, cx);
        }
        cx.notify();
    }

    fn ends(&mut self, place: &Place, cx: &mut Context<Self>) {
        if let Some(running) = self.running.remove(place) {
            let Running { log, hears, .. } = running;
            self.left
                .insert(place.clone(), (running.session, running.tab));
            drop(hears);
            cx.background_spawn(async move { drop(log) }).detach();
            self.ended.insert(place.clone(), time::now());
            self.is_on(place, false, cx);
        }
    }

    pub fn stop(&mut self, place: &Place, cx: &mut Context<Self>) {
        let Some((session, tab)) = self.tab(place) else {
            return;
        };
        self.ends(place, cx);
        self.left.remove(place);
        self.terminals
            .update(cx, |terminals, cx| terminals.close(session, tab, cx));
        cx.notify();
    }

    pub fn tab(&self, place: &Place) -> Option<(SessionId, TabId)> {
        let running = self.running.get(place)?;
        Some((running.session, running.tab))
    }

    fn waits_for_the_end_of(&mut self, place: Place, cx: &mut Context<Self>) {
        let Some(running) = self.running.get_mut(&place) else {
            return;
        };
        if running.waits_for_its_end.is_some() {
            return;
        }
        running.waits_for_its_end = Some(cx.spawn(async move |this, cx| {
            let waits = cx.background_executor().timer(services::LAST_LINES_COME);
            waits.await;
            let _ = this.update(cx, |this, cx| {
                this.ends(&place, cx);
                cx.notify();
            });
        }));
    }

    pub fn have_logs(&self) -> HashSet<ProjectId> {
        let known = self.known.iter();
        let known = known.filter(|(_, sources)| !sources.is_empty());
        known.map(|(project, _)| *project).collect()
    }

    pub fn pretend(&mut self, place: Place, source: LogSource, page: Page, cx: &mut Context<Self>) {
        self.known.entry(place.project).or_default().push(source);
        self.pages.insert(place.clone(), Arc::new(page));
        self.pretended.insert(place);
        cx.notify();
    }

    fn mind(&mut self, cx: &mut Context<Self>) {
        let terminals = self.terminals.read(cx);
        let is_gone = |running: &Running| {
            let tab = terminals.tab(running.session, running.tab);
            tab.is_none_or(|tab| tab.view.read(cx).has_ended())
        };
        let gone = self.running.iter().filter(|(_, running)| is_gone(running));
        let gone: Vec<Place> = gone.map(|(place, _)| place.clone()).collect();
        let has_quiet = self
            .running
            .keys()
            .any(|place| !self.pages.contains_key(place));
        for place in gone {
            self.waits_for_the_end_of(place, cx);
        }
        if has_quiet {
            cx.notify();
        }
    }
}
