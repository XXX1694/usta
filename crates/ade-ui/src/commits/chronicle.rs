use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use ade_core::{ProjectId, SessionId};
use ade_git::{CommitId, History, Log, View, Watch};
use gpui_kit::{App, AppContext as _, Context, Entity, Subscription, Task};

use super::book::{listen, trouble};
use super::makers::{Known, Makers};
use super::opened::Opened;
use super::server::Server;
use crate::cockpit::{CenterView, Cockpit};
use crate::demo;
use crate::fault::Fault;

const KEPT: usize = 3;

#[derive(Clone)]
pub(crate) enum Page {
    Reading,
    NoGit,
    Failed(Box<Fault>),
    Written(Arc<History>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Arrived {
    pub(crate) rows: usize,
    pub(crate) at: Instant,
}

pub(super) struct Book {
    pub(super) project: ProjectId,
    root: PathBuf,
    pub(super) log: Option<Arc<Log>>,
    pub(super) view: View,
    pub(super) every: bool,
    pub(super) named: Vec<String>,
    pub(super) asked: u64,
    pub(super) page: Page,
    pub(super) makers: Arc<Makers>,
    pub(super) known: Arc<Known>,
    pub(super) only_origin: bool,
    pub(super) arrived: Option<Arrived>,
    pub(super) turn: u64,
    watch: Option<Watch>,
    _listener: Task<()>,
}

pub struct Chronicle {
    pub(super) cockpit: Entity<Cockpit>,
    pub(super) project: Option<ProjectId>,
    looked_at: bool,
    pub(super) books: Vec<Book>,
    pub(super) opened: Option<Opened>,
    pub(super) heard: usize,
    pub(super) pretended: usize,
    _cockpit: Subscription,
}

impl Chronicle {
    pub fn new(cockpit: Entity<Cockpit>, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&cockpit, |this, _, cx| this.follow(cx));
        Self {
            cockpit,
            project: None,
            looked_at: false,
            books: Vec::new(),
            opened: None,
            heard: 0,
            pretended: 0,
            _cockpit: follows,
        }
    }

    pub(crate) fn cockpit(&self) -> &Entity<Cockpit> {
        &self.cockpit
    }

    pub fn project(&self) -> Option<ProjectId> {
        self.project
    }

    pub(crate) fn opened(&self) -> Option<&Opened> {
        self.opened.as_ref()
    }

    pub fn set_looked_at(&mut self, looked_at: bool, cx: &mut Context<Self>) {
        if self.looked_at != looked_at {
            self.looked_at = looked_at;
            self.follow(cx);
        }
    }

    pub(super) fn book(&self, project: ProjectId) -> Option<&Book> {
        self.books.iter().find(|book| book.project == project)
    }

    pub(super) fn book_mut(&mut self, project: ProjectId) -> Option<&mut Book> {
        self.books.iter_mut().find(|book| book.project == project)
    }

    pub(super) fn shown(&self) -> Option<&Book> {
        self.book(self.project?)
    }

    pub(crate) fn has_a_fault(&self) -> bool {
        matches!(self.page(), Some(Page::Failed(_)))
    }

    pub(crate) fn page(&self) -> Option<Page> {
        self.shown().map(|book| book.page.clone())
    }

    pub fn is_known(&self) -> bool {
        self.has_a_tree().is_some()
    }

    pub(crate) fn has_a_tree(&self) -> Option<bool> {
        match self.page()? {
            Page::Written(_) => Some(self.log().is_some_and(|log| !log.is_empty())),
            Page::NoGit => Some(false),
            Page::Reading | Page::Failed(_) => None,
        }
    }

    pub(super) fn is_looked_at(&self, project: ProjectId) -> bool {
        self.looked_at && self.project == Some(project)
    }

    pub fn history(&self) -> Option<Arc<History>> {
        match &self.shown()?.page {
            Page::Written(history) => Some(Arc::clone(history)),
            _ => None,
        }
    }

    pub(super) fn log_of(&self, project: ProjectId) -> Option<Arc<Log>> {
        self.book(project)?.log.clone()
    }

    pub fn log(&self) -> Option<Arc<Log>> {
        self.log_of(self.project?)
    }

    pub(super) fn makers(&self) -> Arc<Makers> {
        let shown = self.shown().map(|book| Arc::clone(&book.makers));
        shown.unwrap_or_default()
    }

    pub fn maker_of(&self, id: CommitId) -> Option<SessionId> {
        self.shown()?.makers.get(&id).copied()
    }

    pub(super) fn is_on_github(&self) -> bool {
        self.shown().is_some_and(|book| book.known.on_github)
    }

    pub(super) fn server(&self) -> Server {
        let known = self.shown().filter(|book| book.only_origin);
        known.map_or_else(Server::default, |book| book.known.server)
    }

    pub(super) fn root(&self, cx: &App) -> Option<PathBuf> {
        self.root_of(self.project?, cx)
    }

    pub(crate) fn turn(&self) -> (Option<ProjectId>, u64) {
        (self.project, self.shown().map_or(0, |book| book.turn))
    }

    pub(crate) fn arrived(&self) -> Option<Arrived> {
        self.shown()?.arrived
    }

    pub(super) fn keep(&mut self, project: ProjectId, watch: Watch) {
        if let Some(book) = self.book_mut(project) {
            book.watch = Some(watch);
        }
    }

    pub(super) fn root_of(&self, project: ProjectId, cx: &App) -> Option<PathBuf> {
        let state = self.cockpit.read(cx).state();
        state.project(project).map(|project| project.root.clone())
    }

    fn wanted(&self, cx: &App) -> Option<ProjectId> {
        let view = self.cockpit.read(cx);
        let state = view.state();
        let known = |project: &ProjectId| state.project(*project).is_some();
        let open = match view.view() {
            CenterView::Session => view.selected_project().map(|project| project.id),
            CenterView::Project(project) => Some(project),
            _ => None,
        };
        let latest = || {
            let sessions = state.sessions().iter();
            let latest = sessions.max_by_key(|session| session.updated_at)?;
            latest.project_id
        };
        open.or(self.project)
            .filter(known)
            .or_else(latest)
            .filter(known)
            .or_else(|| state.projects().first().map(|project| project.id))
    }

    fn is_made_up(&self, cx: &App) -> bool {
        demo::is_here(cx) || self.cockpit.read(cx).is_walked()
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let wanted = self.wanted(cx);
        if self.project != wanted {
            self.project = wanted;
            cx.notify();
        }
        self.follow_opened(cx);
        self.hear(cx);
        let Some((project, root)) = wanted.and_then(|id| Some((id, self.root_of(id, cx)?))) else {
            return;
        };
        if self.book(project).is_some_and(|book| book.root == root) {
            if self.is_made_up(cx) {
                self.hears_the_demo(project, cx);
            }
            self.look_again(project, cx);
            return;
        }
        if !self.looked_at {
            return;
        }
        if self.is_made_up(cx) {
            self.tell_the_demo(project, &root, cx);
        } else {
            self.begin(project, root, cx);
        }
    }

    pub(super) fn put(&mut self, project: ProjectId, root: PathBuf, listener: Task<()>, cx: &App) {
        let mut watches: Vec<Watch> = Vec::new();
        let stays = self.books.len().saturating_sub(KEPT - 1);
        let mut at = 0;
        self.books.retain_mut(|book| {
            at += 1;
            let keeps = at > stays && book.project != project;
            if !keeps {
                watches.extend(book.watch.take());
            }
            keeps
        });
        cx.background_spawn(async move { drop(watches) }).detach();
        self.books.push(Book {
            project,
            root,
            log: None,
            view: View::default(),
            every: false,
            named: Vec::new(),
            asked: 0,
            page: Page::Reading,
            makers: Arc::default(),
            known: Arc::default(),
            only_origin: false,
            arrived: None,
            turn: 0,
            watch: None,
            _listener: listener,
        });
    }

    fn begin(&mut self, project: ProjectId, root: PathBuf, cx: &mut Context<Self>) {
        let folder = root.clone();
        let listener = cx.spawn(async move |this, cx| listen(this, project, folder, cx).await);
        self.put(project, root, listener, cx);
        self.learn(project, cx);
        cx.notify();
    }

    pub fn set_up_git(&mut self, cx: &mut Context<Self>) {
        let Some((project, root)) = self.shown().map(|book| (book.project, book.root.clone()))
        else {
            return;
        };
        let folder = root.clone();
        let begun = cx.background_spawn(async move { ade_git::begin(&folder) });
        cx.spawn(async move |this, cx| {
            let begun = begun.await;
            this.update(cx, |this, cx| match begun {
                Ok(_) => {
                    this.cockpit.update(cx, |cockpit, cx| {
                        cockpit.review_worktrees(project, false, cx);
                    });
                    this.begin(project, root, cx);
                }
                Err(error) => this.write(project, trouble(project, &error, &root), cx),
            })
            .ok();
        })
        .detach();
    }
}
