use ade_core::forge::IssueId;
use ade_core::queue::{Listed, listed};
use ade_core::{Lack, ProjectId, QueueDo, QueueDraft};
use ade_words as say;
use gpui_kit::{App, Context, SharedString, Task, Window};

use super::issue::Sighted;
use super::{NewTaskForm, Purpose};
use crate::cockpit::SeenIssue;
use crate::new_session::Found;

const AT_ONCE: usize = 2;

pub(super) struct Row {
    pub(super) text: String,
    pub(super) is_wanted: bool,
    pub(super) issue: Option<Sighted>,
}

pub(super) struct List {
    pub(super) rows: Vec<Row>,
    is_read: bool,
    _reads: Option<Task<()>>,
}

impl Row {
    fn of(listed: Listed) -> Self {
        Self {
            text: listed.text,
            is_wanted: !listed.is_ticked,
            issue: None,
        }
    }

    fn words(&self) -> String {
        let of_the_issue = self.issue.as_ref().and_then(Sighted::words);
        of_the_issue.unwrap_or_else(|| self.text.clone())
    }

    fn is_on_its_way(&self) -> bool {
        let issue = self.issue.as_ref();
        issue.is_some_and(|sighted| sighted.found.is_on_its_way())
    }

    fn is_out_of_reach(&self) -> bool {
        let issue = self.issue.as_ref();
        issue.is_some_and(|sighted| matches!(sighted.found, Found::Missing(_)))
    }
}

impl List {
    pub(super) fn ticks(&self) -> Vec<bool> {
        self.rows.iter().map(|row| row.is_wanted).collect()
    }

    pub(super) fn wanted(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|row| row.is_wanted)
    }

    pub(super) fn waits_for_an_issue(&self) -> bool {
        self.wanted().any(Row::is_on_its_way)
    }

    fn rows_about(&mut self, id: &IssueId) -> impl Iterator<Item = &mut Sighted> {
        let issues = self.rows.iter_mut().filter_map(|row| row.issue.as_mut());
        issues.filter(move |sighted| sighted.id == *id)
    }
}

fn lines_of(text: &str) -> usize {
    text.lines().filter(|line| !line.trim().is_empty()).count()
}

fn came_at_once(before: &str, now: &str) -> bool {
    let kept = before.trim();
    let is_new = kept.is_empty() || !now.contains(kept);
    is_new && lines_of(now) >= lines_of(before) + AT_ONCE
}

impl NewTaskForm {
    pub(super) fn was_written(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = self.text.read(cx).value().to_string();
        let before = std::mem::replace(&mut self.last, now.clone());
        if now.trim().is_empty() {
            self.stays_one = false;
        }
        if came_at_once(&before, &now) && self.offers_a_list(&now, window, cx) {
            return;
        }
        self.look_for_an_issue(window, cx);
    }

    pub(super) fn offers_a_list(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let may_be_several = self.purpose == Purpose::Add && !self.is_on_a_schedule();
        let is_asked = may_be_several && !self.stays_one && self.issue.is_none();
        let Some(tasks) = listed(text).filter(|_| is_asked) else {
            return false;
        };
        self.list = Some(List {
            rows: tasks.into_iter().map(Row::of).collect(),
            is_read: false,
            _reads: None,
        });
        self.reads_the_list(window, cx);
        self.takes_the_focus(window, cx);
        cx.notify();
        true
    }

    pub(super) fn stands_as_it_was_put_by(
        &mut self,
        (ticks, stays_one): (Option<Vec<bool>>, bool),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stays_one = stays_one;
        let text = self.last.clone();
        let Some(ticks) = ticks.filter(|_| self.offers_a_list(&text, window, cx)) else {
            return;
        };
        if let Some(list) = &mut self.list {
            for (row, is_wanted) in list.rows.iter_mut().zip(ticks) {
                row.is_wanted = is_wanted;
            }
        }
    }

    pub(super) fn takes_the_focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        match self.list.is_some() {
            true => self.add_focus.focus(window, cx),
            false => self.text.update(cx, |text, cx| text.focus(window, cx)),
        }
    }

    pub(super) fn keeps_it_as_one(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        (self.list, self.is_hurried, self.stays_one) = (None, false, true);
        self.takes_the_focus(window, cx);
        cx.notify();
    }

    pub(super) fn turns_a_row(&mut self, at: usize, is_wanted: bool, cx: &mut Context<Self>) {
        let list = self.list.as_mut();
        if let Some(row) = list.and_then(|list| list.rows.get_mut(at)) {
            row.is_wanted = is_wanted;
            (self.is_hurried, self.problem) = (false, None);
            cx.notify();
        }
    }

    pub(super) fn looks_at_the_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.list.is_some() {
            true => self.reads_the_list(window, cx),
            false => self.look_for_an_issue(window, cx),
        }
    }

    pub(super) fn reads_the_list_anew(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(list) = &mut self.list {
            list.rows.iter_mut().for_each(|row| row.issue = None);
            (list.is_read, list._reads) = (false, None);
            self.reads_the_list(window, cx);
        }
    }

    fn reads_the_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let server = |project| self.cockpit.read(cx).server_of(project).is_some();
        let Some(project) = self.project.filter(|project| server(*project)) else {
            return;
        };
        let Some(list) = self.list.as_ref().filter(|list| !list.is_read) else {
            return;
        };
        let rows = list.rows.iter();
        let named: Vec<_> = rows.map(|row| self.names_an_issue(&row.text, cx)).collect();
        let mut wanted: Vec<IssueId> = Vec::new();
        for sighted in named.iter().flatten() {
            if sighted.found.is_on_its_way() && !wanted.contains(&sighted.id) {
                wanted.push(sighted.id.clone());
            }
        }
        let reads = cx.spawn_in(window, async move |this, cx| {
            for id in wanted {
                let read = this.update(cx, |this, cx| this.begins_to_read(project, &id, cx));
                let Ok(read) = read else {
                    return;
                };
                let read = read.await;
                let told = this.update(cx, |this, cx| this.rows_have_read(&id, &read, cx));
                if told.is_err() {
                    return;
                }
            }
            this.update_in(cx, |this, window, cx| this.has_read_the_list(window, cx))
                .ok();
        });
        if let Some(list) = &mut self.list {
            for (row, issue) in list.rows.iter_mut().zip(named) {
                row.issue = issue;
            }
            (list.is_read, list._reads) = (true, Some(reads));
        }
        cx.notify();
    }

    fn begins_to_read(
        &mut self,
        project: ProjectId,
        id: &IssueId,
        cx: &mut Context<Self>,
    ) -> Task<Result<SeenIssue, Lack>> {
        if let Some(list) = &mut self.list {
            list.rows_about(id)
                .for_each(|sighted| sighted.found = Found::Reading);
        }
        cx.notify();
        self.cockpit.read(cx).sees_an_issue(project, id.clone(), cx)
    }

    fn rows_have_read(
        &mut self,
        id: &IssueId,
        read: &Result<SeenIssue, Lack>,
        cx: &mut Context<Self>,
    ) {
        if let Some(list) = &mut self.list {
            list.rows_about(id)
                .for_each(|sighted| sighted.hears(read.clone()));
        }
        cx.notify();
    }

    fn has_read_the_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_hurried = std::mem::take(&mut self.is_hurried);
        let is_whole = |list: &List| !list.wanted().any(Row::is_out_of_reach);
        if is_hurried && self.list.as_ref().is_some_and(is_whole) {
            self.send(window, cx);
        }
    }

    pub(super) fn takes_nothing_of_the_list(&self) -> bool {
        let list = self.list.as_ref();
        list.is_some_and(|list| list.wanted().next().is_none())
    }

    pub(super) fn label_for_the_list(&self) -> Option<SharedString> {
        let many = self.list.as_ref()?.wanted().count();
        (many > 1).then(|| say::queue::add_so_many(many).into())
    }

    pub(super) fn wants_all_of(&self, list: &List, cx: &App) -> Result<QueueDo, &'static str> {
        let drafts = list.wanted().map(|row| {
            let issue = row.issue.as_ref().and_then(Sighted::taken);
            self.draft_of(row.words(), issue.cloned().map(Box::new), cx)
        });
        let mut drafts = drafts.collect::<Result<Vec<QueueDraft>, _>>()?;
        Ok(match (drafts.len(), drafts.pop()) {
            (1, Some(only)) => QueueDo::Add(only),
            (_, Some(last)) => {
                drafts.push(last);
                QueueDo::Several(drafts)
            }
            (_, None) => return Err(say::queue::refused_empty()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_came_in_one_piece_is_a_list() {
        assert!(came_at_once("", "one\ntwo"));
        assert!(came_at_once("old", "one\ntwo\nthree"), "over the old words");
        assert!(!came_at_once("one", "one\ntwo"), "typed line by line");
        assert!(!came_at_once("Fix this:", "Fix this:\none\ntwo\nthree"));
        assert!(!came_at_once("one\ntwo\nthree", "one\ntwo"), "a line went");
    }
}
