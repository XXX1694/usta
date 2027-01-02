mod book;
mod letter;
mod shared;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::forge::PrState;
use ade_core::{AgentStatus, SessionId, TaskSession};
use ade_git::Met;
use gpui_kit::{AppContext as _, Context};

use self::book::{Book, Seat};
use self::letter::letter;
use self::shared::{Read, Shared};
use super::Cockpit;
use super::sharing::works_there;
use crate::closed::Part;
use crate::fault::{Fault, about_a_collision};

const BETWEEN_LOOKS: Duration = Duration::from_millis(400);

pub type Both = [SessionId; 2];
pub type Files = Arc<[Met]>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ground {
    OneFolder,
    TwoCopies,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collision {
    pub both: Both,
    pub ground: Ground,
    pub files: Files,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Between {
    pub roots: [PathBuf; 2],
    pub files: Files,
}

#[derive(Default)]
pub(super) struct Collisions {
    found: Vec<Between>,
    book: Book,
    is_looking: bool,
    again: bool,
    put_away: HashMap<Both, BTreeSet<String>>,
    shared: RefCell<Shared>,
}

fn is_at_work(session: &TaskSession) -> bool {
    matches!(
        session.agent_status,
        AgentStatus::Working | AgentStatus::NeedsYou
    )
}

impl Collisions {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.put_away.retain(|both, _| !both.contains(&id));
    }
}

impl Collision {
    pub fn clashes(&self) -> impl Iterator<Item = &Met> {
        let may_clash: &[Met] = match self.ground {
            Ground::OneFolder => &[],
            Ground::TwoCopies => &self.files,
        };
        may_clash.iter().filter(|met| met.collides())
    }

    fn places(&self) -> u32 {
        self.clashes().map(|met| met.places).sum()
    }

    fn told(&self) -> BTreeSet<String> {
        let is_told = |met: &&Met| self.ground == Ground::OneFolder || met.collides();
        let told = self.files.iter().filter(is_told);
        told.map(|met| met.path.clone()).collect()
    }

    pub(crate) fn beside(&self, id: SessionId) -> Option<SessionId> {
        let [one, other] = self.both;
        match id {
            id if id == one => Some(other),
            id if id == other => Some(one),
            _ => None,
        }
    }
}

impl Cockpit {
    pub(super) fn look_for_collisions(&mut self, cx: &mut Context<Self>) {
        if !Part::Collisions.is_open() {
            return;
        }
        if self.collisions.is_looking {
            self.collisions.again = true;
            return;
        }
        self.collisions.is_looking = true;
        cx.spawn(async move |this, cx| {
            loop {
                let begins = this.update(cx, |this, cx| this.begins_to_look(cx));
                let Ok(Some((book, seats, before))) = begins else {
                    return;
                };
                let looked = cx.background_spawn(async move { book.looks(seats, &before) });
                let (found, book) = looked.await;
                let goes_on = this.update(cx, |this, cx| this.has_compared(found, book, cx));
                if !goes_on.unwrap_or_default() {
                    return;
                }
                cx.background_executor().timer(BETWEEN_LOOKS).await;
            }
        })
        .detach();
    }

    fn begins_to_look(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<(Book, Vec<Seat>, Vec<Between>)> {
        self.collisions.again = false;
        let seats = self.seats();
        if seats.len() < 2 {
            self.has_compared(Vec::new(), Book::default(), cx);
            return None;
        }
        let before = self.collisions.found.clone();
        Some((std::mem::take(&mut self.collisions.book), seats, before))
    }

    fn has_compared(&mut self, found: Vec<Between>, book: Book, cx: &mut Context<Self>) -> bool {
        self.collisions.book = book;
        self.show_collisions(found, cx);
        self.collisions.is_looking = self.collisions.again;
        self.collisions.is_looking
    }

    pub fn show_collisions(&mut self, found: Vec<Between>, cx: &mut Context<Self>) {
        if self.collisions.found != found {
            self.collisions.found = found;
            cx.notify();
        }
    }

    fn seats(&self) -> Vec<Seat> {
        let mut seats: Vec<Seat> = Vec::new();
        for (root, tracked) in &self.gits.roots {
            let Some(view) = tracked.view.as_ref().filter(|_| !tracked.missing) else {
                continue;
            };
            if self.who_is_in(root).next().is_some() {
                seats.push(Seat {
                    root: root.clone(),
                    view: Arc::clone(view),
                    since: tracked.first_head.clone().flatten(),
                });
            }
        }
        seats.sort_by(|one, other| one.root.cmp(&other.root));
        seats
    }

    fn who_is_in(&self, root: &Path) -> impl Iterator<Item = &Arc<TaskSession>> {
        self.state.sessions().iter().filter(move |session| {
            session.project_root == root && works_there(session) && !self.left_its_worktree(session)
        })
    }

    fn who_changes(&self, root: &Path, files: &[Met]) -> Option<SessionId> {
        let paths: Vec<PathBuf> = files.iter().map(|met| root.join(&met.path)).collect();
        let edited = |session: &TaskSession| {
            let stands = paths.iter();
            let stands = stands.filter_map(|path| self.sharing.edited(session.id, path));
            stands.max()
        };
        let there = self.who_is_in(root);
        let there = there.max_by_key(|session| {
            let began = (session.created_at, session.id);
            (edited(session), is_at_work(session), began)
        });
        there.map(|session| session.id)
    }

    fn has_landed(&self, root: &Path) -> bool {
        let tracked = self.gits.roots.get(root);
        let known = tracked.and_then(|it| Some((it.view.as_ref()?, it.first_head.as_ref()?)));
        let Some((view, first)) = known.filter(|(view, _)| view.files.is_empty()) else {
            return false;
        };
        let has_commits = view.snapshot.head != *first;
        let is_on_its_own = view.base.is_some() && !view.on_base();
        let is_in_the_base = has_commits && is_on_its_own && view.unmerged == 0;
        let head = view.snapshot.head.as_deref();
        let is_merged = |session: &Arc<TaskSession>| {
            let seen = self.pr_of(session.id).and_then(|known| known.seen.as_ref());
            seen.is_some_and(|pr| {
                pr.state == PrState::Merged && head.is_some_and(|head| pr.head.starts_with(head))
            })
        };
        is_in_the_base || self.who_is_in(root).any(is_merged)
    }

    pub(crate) fn branch_is_in_its_base(&self, session: &TaskSession) -> bool {
        let head = self.git_of(session).filter(|view| view.files.is_empty());
        let head = head.and_then(|view| view.snapshot.head.as_deref());
        let seen = self.pr_of(session.id).and_then(|known| known.seen.as_ref());
        let is_merged = head
            .zip(seen)
            .is_some_and(|(head, pr)| pr.state == PrState::Merged && pr.head.starts_with(head));
        let tracked = self.gits.roots.get(&session.project_root);
        let has_landed = tracked.is_some_and(|tracked| tracked.work.has_landed());
        is_merged || (head.is_some() && has_landed)
    }

    fn still_differ(&self) -> impl Iterator<Item = &Between> {
        let found = self.collisions.found.iter();
        found.filter(|between| !between.roots.iter().any(|root| self.has_landed(root)))
    }

    fn between_copies(&self) -> impl Iterator<Item = Collision> {
        let found = self.still_differ();
        let found = found.filter(|between| between.files.iter().any(Met::collides));
        found.filter_map(move |between| {
            let [one, other] = &between.roots;
            Some(Collision {
                both: self.in_order(
                    self.who_changes(one, &between.files)?,
                    self.who_changes(other, &between.files)?,
                ),
                ground: Ground::TwoCopies,
                files: Arc::clone(&between.files),
            })
        })
    }

    fn in_order(&self, one: SessionId, other: SessionId) -> Both {
        let began = |id: SessionId| self.state.session(id).map(|session| session.created_at);
        match (began(one), one) <= (began(other), other) {
            true => [one, other],
            false => [other, one],
        }
    }

    fn in_one_folder(&self) -> Vec<Collision> {
        let sessions = self.state.sessions().iter();
        let is_there =
            |session: &&Arc<TaskSession>| works_there(session) && !self.left_its_worktree(session);
        let there: Vec<&Arc<TaskSession>> = sessions.filter(is_there).collect();
        let mut found = Vec::new();
        for (at, one) in there.iter().enumerate() {
            for other in &there[at + 1..] {
                let is_one_folder = one.project_root == other.project_root;
                let shared = is_one_folder.then(|| self.both_change(one, other));
                let Some(shared) = shared.flatten() else {
                    continue;
                };
                found.push(Collision {
                    both: self.in_order(one.id, other.id),
                    ground: Ground::OneFolder,
                    files: shared,
                });
            }
        }
        self.collisions.shared.borrow_mut().keeps_what_was_asked();
        found
    }

    fn both_change(&self, one: &TaskSession, other: &TaskSession) -> Option<Files> {
        if !(is_at_work(one) || is_at_work(other)) {
            return None;
        }
        let shared = self.shared_by([one, other]);
        let changed = |session: &TaskSession| self.sharing.has_changed_files(session.id);
        let both_at_work = is_at_work(one) && is_at_work(other);
        let is_told = !shared.is_empty() || (both_at_work && (changed(one) || changed(other)));
        is_told.then_some(shared)
    }

    fn shared_by(&self, both: [&TaskSession; 2]) -> Files {
        let ids = both.map(|session| session.id);
        let [Some(one), Some(other)] = ids.map(|id| self.sharing.last_turn_of(id)) else {
            return Files::default();
        };
        let read = Read {
            turns: [one, other],
            root: both[0].project_root.clone(),
            view: self.git_of(both[0]).cloned(),
        };
        let mut shared = self.collisions.shared.borrow_mut();
        shared.of(ids, read, |read| self.loose_files_of(ids, read))
    }

    fn loose_files_of(&self, [one, other]: Both, read: &Read) -> Files {
        let loose: Option<HashSet<&str>> = read.view.as_ref().map(|view| {
            let files = view.files.iter();
            files.map(|file| file.path.as_str()).collect()
        });
        let is_loose = |path: &&str| loose.as_ref().is_none_or(|loose| loose.contains(path));
        let shared = self.sharing.edited_by_both(one, other).map(|path| {
            let path = Path::new(path);
            path.strip_prefix(&read.root).unwrap_or(path)
        });
        let shared = shared.filter_map(Path::to_str);
        let mut shared: Vec<&str> = shared.filter(is_loose).collect();
        shared.sort_unstable();
        let shared = shared.into_iter().map(|path| Met {
            path: path.to_owned(),
            places: 0,
        });
        shared.collect()
    }

    pub fn collisions(&self) -> Vec<Collision> {
        if !Part::Collisions.is_open() {
            return Vec::new();
        }
        let all = self.in_one_folder().into_iter();
        let all = all.chain(self.between_copies());
        let ways = self.state.ways();
        let may_go_nowhere = |id: &SessionId| ways.stands_behind(*id);
        let all = all.filter(|it| !it.both.iter().any(may_go_nowhere));
        let mut all: Vec<Collision> = all.filter(|it| !self.is_put_away(it)).collect();
        all.sort_by_cached_key(|collision| (u32::MAX - collision.places(), collision.both));
        all
    }

    fn is_put_away(&self, collision: &Collision) -> bool {
        let known = self.collisions.put_away.get(&collision.both);
        known.is_some_and(|known| collision.told().is_subset(known))
    }

    pub fn hides_collision(&mut self, collision: &Collision, cx: &mut Context<Self>) {
        let known = self.collisions.put_away.entry(collision.both).or_default();
        known.extend(collision.told());
        cx.notify();
    }

    pub(super) fn clash_of(&self, id: SessionId) -> Option<Collision> {
        let mut all = self.collisions().into_iter();
        all.find(|it| it.both.contains(&id) && it.ground == Ground::TwoCopies)
    }

    pub(super) fn fault_of_collision(&self, id: SessionId) -> Option<Fault> {
        let collision = self.clash_of(id)?;
        let first = collision.clashes().next()?;
        let other = self.state.session(collision.beside(id)?)?;
        Some(about_a_collision(
            other.shown_title(),
            &first.path,
            other.id,
        ))
    }

    pub fn also_changes(&self, id: SessionId, path: &str) -> Option<(&Arc<TaskSession>, u32)> {
        let root = &self.state.session(id)?.project_root;
        self.still_differ().find_map(|between| {
            let met = between.files.iter().find(|met| met.path == path)?;
            let [one, other] = &between.roots;
            let there = match root {
                root if root == one => other,
                root if root == other => one,
                _ => return None,
            };
            let who = self.who_changes(there, std::slice::from_ref(met))?;
            Some((self.state.session(who)?, met.places))
        })
    }

    pub fn open_both(&mut self, [one, other]: Both, cx: &mut Context<Self>) {
        self.open_session(one, cx);
        self.open_beside(other, cx);
    }

    pub fn warn_both(&mut self, collision: &Collision, cx: &mut Context<Self>) {
        for id in collision.both {
            let other = collision.beside(id).and_then(|it| self.state.session(it));
            if let Some(other) = other {
                let words = letter(collision, other);
                self.offer_draft(id, words, cx);
            }
        }
        self.open_both(collision.both, cx);
    }
}
