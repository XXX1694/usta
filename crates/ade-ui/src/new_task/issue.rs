use ade_core::forge::IssueId;
use ade_core::{Lack, TaskIssue};
use ade_words as say;
use gpui_kit::component::input::Position;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Task, Window};

use super::list::List;
use super::{NewTaskForm, Place};
use crate::cockpit::SeenIssue;
use crate::folio::labelled;
use crate::new_session::{Found, Shown, branch_for};
use crate::tokens::{space, waits};

pub(super) struct Taken {
    pub(super) issue: TaskIssue,
    is_open: bool,
    hid_something: bool,
}

pub(super) struct Sighted {
    pub(super) id: IssueId,
    pub(super) found: Found<Taken>,
    written: String,
    shows_whole: bool,
    _reads: Option<Task<()>>,
}

impl Taken {
    fn of(seen: SeenIssue) -> Self {
        let branch = branch_for(seen.link.id.number, &seen.link.title);
        Self {
            issue: TaskIssue {
                link: seen.link,
                author: seen.issue.author,
                text: seen.body.text,
                branch,
            },
            is_open: seen.issue.is_open,
            hid_something: seen.body.hid_something,
        }
    }
}

impl Sighted {
    fn at(id: IssueId, written: String, found: Found<Taken>) -> Self {
        Self {
            id,
            found,
            written,
            shows_whole: false,
            _reads: None,
        }
    }

    pub(super) fn taken_before(issue: TaskIssue) -> Self {
        let taken = Taken {
            is_open: true,
            hid_something: false,
            issue,
        };
        let id = taken.issue.link.id.clone();
        Self::at(id, String::new(), Found::Here(Box::new(taken)))
    }

    pub(super) fn hears(&mut self, read: Result<SeenIssue, Lack>) {
        self.found = match read {
            Ok(seen) => Found::Here(Box::new(Taken::of(seen))),
            Err(lack) => Found::Missing(lack),
        };
    }

    pub(super) fn words(&self) -> Option<String> {
        self.taken().map(|issue| issue.link.asks_for_work())
    }

    pub(super) fn beware(&self) -> Vec<String> {
        let Found::Here(taken) = &self.found else {
            return Vec::new();
        };
        let author = &taken.issue.author;
        let asks = Shown::asks_first(author);
        let is_outside = author.standing.is_outside();
        let of_the_author = asks.then(|| author.login.clone());
        let outside = is_outside.then(|| say::pr::outside().to_owned());
        let closed = (!taken.is_open).then(|| say::issue::closed_already(self.id.number));
        let hidden = taken.hid_something.then(say::pr::hidden_text_removed);
        let asks = asks.then(say::servers::claude_will_ask_here);
        let told = [of_the_author, outside, closed];
        let last = [hidden, asks].map(|told| told.map(str::to_owned));
        told.into_iter().chain(last).flatten().collect()
    }

    pub(super) fn taken(&self) -> Option<&TaskIssue> {
        match &self.found {
            Found::Here(taken) => Some(&taken.issue),
            _ => None,
        }
    }
}

impl NewTaskForm {
    pub(super) fn learn_the_server(&self, cx: &mut Context<Self>) {
        if let Some(project) = self.project {
            let cockpit = self.cockpit.clone();
            cockpit.update(cx, |cockpit, cx| cockpit.learn_the_server(project, cx));
        }
    }

    pub(super) fn names_an_issue(&self, written: &str, cx: &App) -> Option<Sighted> {
        let here = self.cockpit.read(cx).server_of(self.project?)?;
        let id = IssueId::named(written, Some(here))?;
        let found = match id.repo == *here {
            true => Found::Awaited,
            false => Found::Elsewhere(id.repo.clone()),
        };
        Some(Sighted::at(id, written.to_owned(), found))
    }

    fn sights(&self, written: &str, window: &Window, cx: &Context<Self>) -> Option<Sighted> {
        let project = self.project?;
        let mut sighted = self.names_an_issue(written, cx)?;
        if !sighted.found.is_on_its_way() {
            return Some(sighted);
        }
        let id = sighted.id.clone();
        sighted._reads = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(waits::HANDS_REST).await;
            let read = this.update(cx, |this, cx| {
                if let Some(sighted) = this.issue.as_mut().filter(|it| it.id == id) {
                    sighted.found = Found::Reading;
                }
                cx.notify();
                let cockpit = this.cockpit.read(cx);
                cockpit.sees_an_issue(project, id.clone(), cx)
            });
            let Ok(read) = read else {
                return;
            };
            let read = read.await;
            this.update_in(cx, |this, window, cx| this.has_read(&id, read, window, cx))
                .ok();
        }));
        Some(sighted)
    }

    pub(super) fn look_for_an_issue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.written(cx);
        if let Some(sighted) = &self.issue {
            let is_as_it_was = sighted.written == written;
            let is_taken = sighted.taken().is_some();
            match (is_as_it_was, is_taken) {
                (true, true) => {
                    self.left = Some(written);
                    self.issue = None;
                    cx.notify();
                    return;
                }
                (true, false) | (false, true) => return,
                (false, false) => {
                    self.issue = None;
                    self.is_hurried = false;
                }
            }
        }
        if self.is_sending || self.left.as_ref() == Some(&written) {
            return;
        }
        self.issue = self.sights(&written, window, cx);
        if self.issue.is_some() {
            cx.notify();
        }
    }

    fn has_read(
        &mut self,
        id: &IssueId,
        read: Result<SeenIssue, Lack>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_hurried = std::mem::take(&mut self.is_hurried);
        let Some(sighted) = self.issue.as_mut().filter(|sighted| sighted.id == *id) else {
            return;
        };
        cx.notify();
        sighted.hears(read);
        let Some(words) = sighted.words() else {
            return;
        };
        self.says_instead(words, window, cx);
        if is_hurried {
            self.send(window, cx);
        }
    }

    fn says_instead(&self, words: String, window: &mut Window, cx: &mut Context<Self>) {
        let end = u32::try_from(words.encode_utf16().count()).unwrap_or(u32::MAX);
        self.text.update(cx, |text, cx| {
            text.replace_all(words, window, cx);
            text.set_cursor_position(Position::new(0, end), window, cx);
        });
    }

    pub(super) fn leaves_the_issue_behind(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.left = None;
        let gone = self.issue.take();
        let untouched = gone.as_ref().and_then(Sighted::taken);
        let written = self.written(cx);
        let page = untouched.filter(|issue| issue.link.asks_for_work() == written);
        if let Some(page) = page.map(|issue| issue.link.id.page()) {
            self.says_instead(page, window, cx);
        }
    }

    pub(super) fn taken_issue(&self) -> Option<Box<TaskIssue>> {
        let taken = self.issue.as_ref().and_then(Sighted::taken);
        taken.cloned().map(Box::new)
    }

    pub(super) fn waits_for_an_issue(&mut self) -> bool {
        let on_its_way = |sighted: &Sighted| sighted.found.is_on_its_way();
        let of_the_list = self.list.as_ref().is_some_and(List::waits_for_an_issue);
        self.is_hurried = of_the_list || self.issue.as_ref().is_some_and(on_its_way);
        self.is_hurried
    }

    pub(super) fn works_in_a_new_copy(&self, cx: &App) -> bool {
        match self.place {
            _ if self.is_on_a_schedule() => true,
            Place::NewCopy => true,
            Place::SameCopy => !self.may_share_a_copy(cx),
            Place::Folder => false,
        }
    }

    pub(super) fn issue_row(&self, cx: &Context<Self>) -> Option<Div> {
        let sighted = self.issue.as_ref()?;
        let below = match &sighted.found {
            Found::Here(taken) => {
                let issue = &taken.issue;
                let shown = Shown {
                    number: issue.link.id.number,
                    title: &issue.link.title,
                    author: &issue.author,
                    text: &issue.text,
                    is_open: taken.is_open,
                    hid_something: taken.hid_something,
                    shows_whole: sighted.shows_whole,
                    branch: self
                        .works_in_a_new_copy(cx)
                        .then_some(issue.branch.as_str()),
                    asks: Shown::asks_first(&issue.author),
                };
                let away = cx.listener(|form, _, _, cx| {
                    form.issue = None;
                    cx.notify();
                });
                let turns = cx.listener(|form, _, _, cx| {
                    if let Some(sighted) = &mut form.issue {
                        sighted.shows_whole = !sighted.shows_whole;
                    }
                    cx.notify();
                });
                shown.block(away, turns, cx)
            }
            found => found.line(&sighted.id, &self.cockpit, cx)?,
        };
        Some(labelled("", below, cx).pb(space::S2))
    }
}
