use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use ade_core::{GitCommand, ProjectId, SessionId, StoreError};
use ade_git::{CommitDetail, CommitId, History, Watch};
use gpui_kit::{App, AppContext as _, Context, Entity, Subscription, Task};

use super::book::{doing, listen, trouble};
use super::makers::{Makers, makers};
use crate::cockpit::{CenterView, Cockpit, ReadCommit};
use crate::fault::{Fault, about_git};
use crate::motion;

const KEPT: usize = 3;
const ARRIVE_AT_ONCE: usize = 5;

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

#[derive(Clone, Default)]
struct Known {
    commands: Vec<GitCommand>,
    kept: Vec<(String, SessionId)>,
    on_github: bool,
}

struct Book {
    project: ProjectId,
    root: PathBuf,
    page: Page,
    makers: Arc<Makers>,
    known: Arc<Known>,
    arrived: Option<Arrived>,
    turn: u64,
    watch: Option<Watch>,
    _listener: Task<()>,
}

pub(crate) struct Opened {
    pub(crate) read: ReadCommit,
    pub(crate) detail: Option<Result<Arc<CommitDetail>, Box<Fault>>>,
    pub(crate) page: Option<String>,
}

pub struct Chronicle {
    cockpit: Entity<Cockpit>,
    project: Option<ProjectId>,
    looked_at: bool,
    books: Vec<Book>,
    opened: Option<Opened>,
    heard: usize,
    _cockpit: Subscription,
}

fn arrived(before: &History, after: &History) -> usize {
    let new = after
        .commits()
        .iter()
        .take(ARRIVE_AT_ONCE + 1)
        .take_while(|commit| before.place_of(commit.id).is_none())
        .count();
    let next = after.commit(new).map(|commit| commit.id);
    let goes_on = next.is_some() && next == before.commit(0).map(|commit| commit.id);
    if goes_on && new <= ARRIVE_AT_ONCE {
        new
    } else {
        0
    }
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

    fn book(&self, project: ProjectId) -> Option<&Book> {
        self.books.iter().find(|book| book.project == project)
    }

    fn book_mut(&mut self, project: ProjectId) -> Option<&mut Book> {
        self.books.iter_mut().find(|book| book.project == project)
    }

    fn shown(&self) -> Option<&Book> {
        self.book(self.project?)
    }

    pub(crate) fn page(&self) -> Option<Page> {
        self.shown().map(|book| book.page.clone())
    }

    pub(super) fn history_of(&self, project: ProjectId) -> Option<Arc<History>> {
        match &self.book(project)?.page {
            Page::Written(history) => Some(Arc::clone(history)),
            _ => None,
        }
    }

    pub fn history(&self) -> Option<Arc<History>> {
        self.history_of(self.project?)
    }

    pub(crate) fn makers(&self) -> Arc<Makers> {
        self.shown()
            .map(|book| Arc::clone(&book.makers))
            .unwrap_or_default()
    }

    pub fn maker_of(&self, id: CommitId) -> Option<SessionId> {
        self.shown()?.makers.get(&id).copied()
    }

    pub(super) fn is_on_github(&self) -> bool {
        self.shown().is_some_and(|book| book.known.on_github)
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

    fn root_of(&self, project: ProjectId, cx: &App) -> Option<PathBuf> {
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

    fn follow(&mut self, cx: &mut Context<Self>) {
        let wanted = self.wanted(cx);
        if self.project != wanted {
            self.project = wanted;
            cx.notify();
        }
        self.follow_opened(cx);
        self.hear(cx);
        let Some(project) = wanted.filter(|_| self.looked_at) else {
            return;
        };
        let Some(root) = self.root_of(project, cx) else {
            return;
        };
        if self.book(project).is_none_or(|book| book.root != root) {
            self.begin(project, root, cx);
        }
    }

    fn put(&mut self, project: ProjectId, root: PathBuf, listener: Task<()>, cx: &App) {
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
            page: Page::Reading,
            makers: Arc::default(),
            known: Arc::default(),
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

    fn learn(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(root) = self.root_of(project, cx) else {
            return;
        };
        let store = self.cockpit.read(cx).kept_history();
        let read = cx.background_spawn(async move {
            let on_github = ade_git::home_page(&root).is_some();
            let (commands, kept) = match store {
                Some(store) => (store.git_commands(project)?, store.commits_made(project)?),
                None => Default::default(),
            };
            Ok::<_, StoreError>(Known {
                commands,
                kept,
                on_github,
            })
        });
        cx.spawn(async move |this, cx| {
            let known = read.await;
            this.update(cx, |this, cx| match known {
                Ok(known) => {
                    if let Some(book) = this.book_mut(project) {
                        book.known = Arc::new(known);
                    }
                    this.find_makers(project, cx);
                }
                Err(error) => tracing::warn!(%error, "who made the commits is not known"),
            })
            .ok();
        })
        .detach();
    }

    fn hear(&mut self, cx: &mut Context<Self>) {
        let heard = self.cockpit.read(cx).commits_heard();
        if heard == self.heard {
            return;
        }
        self.heard = heard;
        let projects: Vec<ProjectId> = self.books.iter().map(|book| book.project).collect();
        for project in projects {
            self.find_makers(project, cx);
        }
    }

    fn find_makers(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(history) = self.history_of(project) else {
            return;
        };
        let Some((known, turn)) = self
            .book(project)
            .map(|book| (Arc::clone(&book.known), book.turn))
        else {
            return;
        };
        let (commands, kept) = self.cockpit.read(cx).commits_told();
        let found = cx.background_spawn(async move {
            let commands = [known.commands.as_slice(), &commands].concat();
            let kept = [known.kept.as_slice(), &kept].concat();
            makers(&history, &commands, &kept)
        });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |this, cx| {
                let book = this.book_mut(project).filter(|book| book.turn == turn);
                if let Some(book) = book.filter(|book| *book.makers != found) {
                    book.makers = Arc::new(found);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn write(&mut self, project: ProjectId, page: Page, cx: &mut Context<Self>) {
        let now = motion::now(cx);
        let Some(book) = self.book_mut(project) else {
            return;
        };
        book.arrived = match (&book.page, &page) {
            (Page::Written(before), Page::Written(after)) if before.is_whole() => {
                let rows = arrived(before, after);
                (rows > 0).then_some(Arrived { rows, at: now })
            }
            _ => None,
        };
        book.page = page;
        book.turn += 1;
        self.find_makers(project, cx);
        cx.notify();
    }

    pub fn show(&mut self, project: ProjectId, history: History, cx: &mut Context<Self>) {
        if self.book(project).is_none() {
            let root = self.root_of(project, cx).unwrap_or_default();
            self.put(project, root, Task::ready(()), cx);
        }
        self.project = Some(project);
        self.write(project, Page::Written(Arc::new(history)), cx);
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
                Err(error) => this.write(project, trouble(&error, &root), cx),
            })
            .ok();
        })
        .detach();
    }

    fn follow_opened(&mut self, cx: &mut Context<Self>) {
        let read = self.cockpit.read(cx).commit_read();
        if self.opened.as_ref().map(|opened| opened.read) == read {
            return;
        }
        self.opened = read.map(|read| Opened {
            read,
            detail: None,
            page: None,
        });
        cx.notify();
        let Some(read) = read else {
            return;
        };
        let Some(root) = self.root_of(read.project, cx) else {
            return;
        };
        let told = cx.background_spawn(async move {
            let detail = ade_git::commit_detail(&root, read.id)
                .map(Arc::new)
                .map_err(|error| Box::new(about_git(&error, &doing(&root))));
            (detail, ade_git::commit_page(&root, read.id))
        });
        cx.spawn(async move |this, cx| {
            let (detail, page) = told.await;
            this.update(cx, |this, cx| {
                let opened = this.opened.as_mut().filter(|opened| opened.read == read);
                if let Some(opened) = opened {
                    opened.detail = Some(detail);
                    opened.page = page;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commits::sample::told;

    #[test]
    fn only_what_came_on_top_of_the_same_history_arrives() {
        let before = told(&[("one", 1), ("two", 2)]);
        let after = told(&[("one", 1), ("two", 2), ("three", 3)]);
        assert_eq!(arrived(&before, &after), 1);
        assert_eq!(arrived(&after, &before), 0, "a commit that went");
        assert_eq!(arrived(&before, &before), 0);
        let many: Vec<(&str, i64)> = (1..=9).map(|at| ("more", at)).collect();
        assert_eq!(arrived(&before, &told(&many)), 0, "too many to watch");
        assert_eq!(arrived(&told(&[]), &before), 0, "nothing to come on top of");
    }
}
