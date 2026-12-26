use std::time::Duration;

use ade_core::enclosed::enclose;
use ade_core::forge::{IssueId, Repo};
use ade_core::{Lack, ProjectId, SessionId};
use ade_project::slug;
use gpui_kit::component::input::Position;
use gpui_kit::{App, Context, Task, Window};

use super::{NewSessionForm, Written};
use crate::cockpit::TakenIssue;
use crate::forge::work_on;
use crate::tokens::waits;

const WORDS_OF_A_BRANCH: usize = 3;

pub(super) enum Found {
    Awaited,
    Reading,
    Elsewhere(Repo),
    Missing(Lack),
    Here(Box<TakenIssue>),
}

pub(super) struct Sighted {
    pub(super) id: IssueId,
    pub(super) found: Found,
    pub(super) shows_whole: bool,
    written: String,
    branch: Option<String>,
    _reads: Option<Task<()>>,
}

impl Sighted {
    fn at(id: IssueId, written: String, found: Found) -> Self {
        Self {
            id,
            found,
            shows_whole: false,
            written,
            branch: None,
            _reads: None,
        }
    }

    pub(super) fn taken_before(taken: TakenIssue) -> Self {
        let id = taken.link.id.clone();
        Self::at(id, String::new(), Found::Here(Box::new(taken)))
    }

    pub(super) fn taken(&self) -> Option<&TakenIssue> {
        match &self.found {
            Found::Here(taken) => Some(taken),
            _ => None,
        }
    }
}

fn branch_for(number: u64, title: &str) -> String {
    let name = slug(title);
    let words: Vec<&str> = name.split('-').take(WORDS_OF_A_BRANCH).collect();
    format!("issue-{number}-{}", words.join("-"))
}

impl NewSessionForm {
    pub(super) fn learn_the_server(&self, cx: &mut Context<Self>) {
        if let Some(project) = self.project {
            let cockpit = self.cockpit.clone();
            cockpit.update(cx, |cockpit, cx| cockpit.learn_the_server(project, cx));
        }
    }

    pub(super) fn look_for_an_issue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.task.read(cx).value().trim().to_owned();
        if let Some(sighted) = &self.issue {
            let is_as_it_was = sighted.written == written;
            let is_taken = sighted.taken().is_some();
            match (is_as_it_was, is_taken) {
                (true, true) => {
                    self.left = Some(written);
                    self.let_the_issue_go(window, cx);
                    return;
                }
                (true, false) | (false, true) => return,
                (false, false) => self.issue = None,
            }
        }
        if self.is_waiting() || !self.takes_a_task() || self.left.as_ref() == Some(&written) {
            return;
        }
        let Some(project) = self.project else {
            return;
        };
        let here = self.cockpit.read(cx).server_of(project).cloned();
        let Some(id) = here
            .as_ref()
            .and_then(|here| IssueId::named(&written, Some(here)))
        else {
            return;
        };
        if here.as_ref() != Some(&id.repo) {
            let found = Found::Elsewhere(id.repo.clone());
            self.issue = Some(Sighted::at(id, written, found));
            cx.notify();
            return;
        }
        self.read_the_issue((project, id), (written, waits::HANDS_REST), window, cx);
    }

    pub(super) fn read_the_issue(
        &mut self,
        (project, id): (ProjectId, IssueId),
        (written, pause): (String, Duration),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut sighted = Sighted::at(id.clone(), written, Found::Awaited);
        sighted._reads = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(pause).await;
            let read = this.update(cx, |this, cx| {
                if let Some(sighted) = &mut this.issue {
                    sighted.found = Found::Reading;
                }
                cx.notify();
                let wanted = id.clone();
                let cockpit = this.cockpit.clone();
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.takes_an_issue(project, wanted, cx)
                })
            });
            let Ok(read) = read else {
                return;
            };
            let read = read.await;
            this.update_in(cx, |this, window, cx| this.has_read(&id, read, window, cx))
                .ok();
        }));
        self.issue = Some(sighted);
        cx.notify();
    }

    fn has_read(
        &mut self,
        id: &IssueId,
        read: Result<TakenIssue, Lack>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_free = self.written_branch(cx).is_empty();
        let Some(sighted) = self.issue.as_mut().filter(|sighted| sighted.id == *id) else {
            return;
        };
        let taken = match read {
            Ok(taken) => taken,
            Err(lack) => {
                sighted.found = Found::Missing(lack);
                cx.notify();
                return;
            }
        };
        let words = work_on(&taken.link);
        let branch = is_free.then(|| branch_for(id.number, &taken.issue.title));
        sighted.branch.clone_from(&branch);
        sighted.found = Found::Here(Box::new(taken.clone()));
        cx.default_global::<Written>().issue = Some(taken);
        let end = u32::try_from(words.encode_utf16().count()).unwrap_or(u32::MAX);
        self.task.update(cx, |task, cx| {
            task.replace_all(words, window, cx);
            task.set_cursor_position(Position::new(0, end), window, cx);
        });
        if let Some(branch) = branch {
            self.set_branch(&branch, window, cx);
        }
        cx.notify();
    }

    pub(super) fn let_the_issue_go(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let gone = self.issue.take();
        cx.default_global::<Written>().issue = None;
        if let Some(taken) = gone.as_ref().and_then(Sighted::taken) {
            let cockpit = self.cockpit.clone();
            cockpit.update(cx, |cockpit, cx| cockpit.forgets_the_text_of(taken, cx));
        }
        let offered = gone.and_then(|sighted| sighted.branch);
        if offered.is_some_and(|branch| branch == self.written_branch(cx)) {
            self.set_branch("", window, cx);
        }
        cx.notify();
    }

    pub(super) fn whole_task(&self, cx: &App) -> Option<String> {
        let words = self.asked_task(cx)?;
        let taken = self.issue.as_ref().and_then(Sighted::taken);
        Some(match taken {
            Some(taken) => enclose(&words, [taken.file.to_string_lossy()]),
            None => words,
        })
    }

    pub(super) fn tell_whose_text_it_is(&self, project: ProjectId, cx: &mut Context<Self>) {
        let taken = self.issue.as_ref().and_then(Sighted::taken);
        if let Some(taken) = taken.filter(|_| self.takes_a_task()) {
            let cockpit = self.cockpit.clone();
            cockpit.update(cx, |cockpit, _| cockpit.will_read(project, taken));
        }
    }

    pub(super) fn link_the_issue(&self, session: SessionId, cx: &mut Context<Self>) {
        let taken = self.issue.as_ref().and_then(Sighted::taken);
        let link = taken.filter(|_| self.takes_a_task());
        if let Some(link) = link.map(|taken| taken.link.clone()) {
            let cockpit = self.cockpit.clone();
            cockpit.update(cx, |cockpit, cx| cockpit.links_an_issue(session, link, cx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_branch_is_named_after_the_number_and_the_first_words() {
        let title = "Percent field accepts 120";
        assert_eq!(branch_for(12, title), "issue-12-percent-field-accepts");
        assert_eq!(branch_for(3, "Поле"), "issue-3-pole");
    }
}
