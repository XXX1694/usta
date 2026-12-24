use std::cmp::Reverse;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{ProjectId, TaskSession, time};
use ade_git::{History, Log, View};
use chrono::TimeDelta;
use gpui_kit::{App, AppContext as _, Context, Task};

use super::chronicle::{Arrived, Chronicle, Page};
use super::demo_story::folder_of;
use super::live::Agent;
use crate::cockpit::is_moving;
use crate::demo;
use crate::motion;

const ARRIVE_AT_ONCE: usize = 5;
const LATELY: TimeDelta = TimeDelta::hours(24);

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

fn stands_in(session: &TaskSession, cx: &App) -> PathBuf {
    match &session.branch {
        Some(branch) if demo::is_here(cx) => folder_of(branch),
        _ => session.project_root.clone(),
    }
}

impl Chronicle {
    pub(super) fn open_folder(&self, project: ProjectId, cx: &App) -> Option<PathBuf> {
        let cockpit = self.cockpit.read(cx);
        let open = cockpit.state().session(cockpit.shown_session()?)?;
        let is_here = open.project_id == Some(project);
        is_here.then(|| stands_in(open, cx))
    }

    pub(super) fn agents(&self, project: ProjectId, cx: &App) -> Vec<Agent> {
        let state = self.cockpit.read(cx).state();
        let mut sessions: Vec<_> = state
            .sessions_in(project)
            .map(|session| (is_moving(session), session))
            .collect();
        sessions.sort_by_key(|(busy, session)| Reverse((*busy, session.created_at)));
        let mut agents: Vec<Agent> = Vec::new();
        for (busy, session) in sessions {
            let folder = stands_in(session, cx);
            match agents.iter_mut().find(|agent| agent.folder == folder) {
                Some(known) => known.busy |= busy,
                None => agents.push(Agent { folder, busy }),
            }
        }
        agents
    }

    fn view(&self, project: ProjectId, cx: &App) -> Option<View> {
        let book = self.book(project)?;
        let agents = self.agents(project, cx).into_iter();
        Some(View {
            open: self.open_folder(project, cx),
            at_work: agents.map(|agent| agent.folder).collect(),
            named: book.named.clone(),
            since: 0,
            every: book.every,
        })
    }

    pub(super) fn look_again(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let shown = self.book(project).map(|book| &book.view);
        if shown != self.view(project, cx).as_ref() {
            self.draw(project, cx);
        }
    }

    pub(super) fn branch_was_made(
        &mut self,
        project: ProjectId,
        name: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(book) = self.book_mut(project) {
            book.named.push(name);
            self.draw(project, cx);
        }
    }

    pub(crate) fn toggle_every_branch(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project else {
            return;
        };
        if let Some(book) = self.book_mut(project) {
            book.every = !book.every;
            self.draw(project, cx);
        }
    }

    pub(super) fn read(&mut self, project: ProjectId, log: Arc<Log>, cx: &mut Context<Self>) {
        let Some(book) = self.book_mut(project) else {
            return;
        };
        let had_a_server = book.log.as_deref().is_none_or(Log::has_server);
        book.only_origin = log.has_only_origin();
        let is_new = log.has_server() && !had_a_server;
        book.log = Some(log);
        if is_new {
            self.learn(project, cx);
        }
        self.find_makers(project, cx);
        self.draw(project, cx);
    }

    fn drawing(
        &mut self,
        project: ProjectId,
        cx: &App,
    ) -> Option<(u64, impl FnOnce() -> History + Send + use<>)> {
        let view = self.view(project, cx)?;
        let since = (time::now() - LATELY).timestamp();
        let book = self.book_mut(project)?;
        let log = book.log.clone()?;
        book.view = view.clone();
        book.asked += 1;
        let before = match &book.page {
            Page::Written(before) => Some(Arc::clone(before)),
            _ => None,
        };
        let view = View { since, ..view };
        Some((book.asked, move || log.seen(&view, before.as_deref())))
    }

    fn draw(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some((asked, drawing)) = self.drawing(project, cx) else {
            return;
        };
        let drawn = cx.background_spawn(async move { Arc::new(drawing()) });
        cx.spawn(async move |this, cx| {
            let history = drawn.await;
            this.update(cx, |this, cx| {
                if this.book(project).is_some_and(|book| book.asked == asked) {
                    this.write(project, Page::Written(history), cx);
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
                let is_the_same = before.commits() == after.commits();
                let still = book.arrived.filter(|_| is_the_same);
                (rows > 0).then_some(Arrived { rows, at: now }).or(still)
            }
            _ => None,
        };
        if !matches!(page, Page::Written(_)) {
            book.log = None;
        }
        book.page = page;
        book.turn += 1;
        cx.notify();
    }

    pub fn show(&mut self, project: ProjectId, log: Log, cx: &mut Context<Self>) {
        if self.book(project).is_none() {
            let root = self.root_of(project, cx).unwrap_or_default();
            self.put(project, root, Task::ready(()), cx);
        }
        self.project = Some(project);
        if let Some(book) = self.book_mut(project) {
            book.only_origin = log.has_only_origin();
            book.log = Some(Arc::new(log));
        }
        self.find_makers(project, cx);
        if let Some((_, drawing)) = self.drawing(project, cx) {
            self.write(project, Page::Written(Arc::new(drawing())), cx);
        }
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
