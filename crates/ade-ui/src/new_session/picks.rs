use std::time::Duration;

use ade_core::Lack;
use ade_core::forge::{Issue, IssueId, Repo};
use ade_forge::Sought;
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Focusable as _, Subscription, Task, Window};

use super::NewSessionForm;

pub(super) enum Listed {
    Reading,
    Missing(Lack),
    Here(Vec<Issue>),
}

pub(super) struct Picks {
    pub(super) repo: Repo,
    pub(super) search: Entity<InputState>,
    pub(super) mine: Listed,
    pub(super) all: Option<(String, Listed)>,
    pub(super) at: usize,
    _typed: Subscription,
    _reads: Task<()>,
}

fn has(issue: &Issue, words: &str) -> bool {
    let words = words.to_lowercase();
    let number = words.strip_prefix('#').unwrap_or(&words);
    let is_inside = |text: &str| text.to_lowercase().contains(&words);
    is_inside(&issue.title)
        || issue.labels.iter().any(|label| is_inside(label))
        || issue.number.to_string().starts_with(number)
}

impl Picks {
    pub(super) fn words(&self, cx: &App) -> String {
        self.search.read(cx).value().trim().to_owned()
    }

    pub(super) fn shown(&self, words: &str) -> Vec<&Issue> {
        let mine = match &self.mine {
            Listed::Here(mine) => mine.as_slice(),
            _ => &[],
        };
        let all = match &self.all {
            Some((sought, Listed::Here(all))) if sought == words => all.as_slice(),
            _ => &[],
        };
        let is_mine = |issue: &&Issue| mine.iter().any(|known| known.number == issue.number);
        let of_mine = mine.iter().filter(|issue| has(issue, words));
        of_mine
            .chain(all.iter().filter(|it| !is_mine(it)))
            .collect()
    }

    pub(super) fn may_search(&self, words: &str) -> bool {
        let is_asked = |(sought, _): &(String, Listed)| sought == words;
        !words.is_empty() && !self.all.as_ref().is_some_and(is_asked)
    }

    fn rows(&self, words: &str) -> usize {
        self.shown(words).len() + usize::from(self.may_search(words))
    }
}

impl NewSessionForm {
    pub(super) fn has_room_for_issues(&self, cx: &App) -> bool {
        let project = self.project.filter(|_| self.takes_a_task());
        let has_a_server =
            project.is_some_and(|project| self.cockpit.read(cx).server_of(project).is_some());
        has_a_server && self.issue.is_none()
    }

    pub(super) fn offers_issues(&self, cx: &App) -> bool {
        self.has_room_for_issues(cx) && self.task.read(cx).value().trim().is_empty()
    }

    pub(super) fn show_issues(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let project = self.project.filter(|_| !self.is_waiting());
        let server = project.and_then(|project| self.cockpit.read(cx).server_of(project).cloned());
        let Some(repo) = server else {
            return;
        };
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(say::issue::find()));
        let typed = cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                if let Some(picks) = &mut this.picks {
                    picks.at = 0;
                }
                cx.notify();
            }
        });
        let reads = self.read_a_list(repo.clone(), Sought::Mine, cx);
        search.focus_handle(cx).focus(window, cx);
        self.picks = Some(Picks {
            repo,
            search,
            mine: Listed::Reading,
            all: None,
            at: 0,
            _typed: typed,
            _reads: reads,
        });
        cx.notify();
    }

    fn read_a_list(&self, repo: Repo, sought: Sought, cx: &mut Context<Self>) -> Task<()> {
        let wanted = sought.clone();
        let cockpit = self.cockpit.clone();
        let read = cockpit.update(cx, |cockpit, cx| cockpit.reads_issues(repo, wanted, cx));
        cx.spawn(async move |this, cx| {
            let listed = match read.await {
                Ok(issues) => Listed::Here(issues),
                Err(lack) => Listed::Missing(lack),
            };
            this.update(cx, |this, cx| {
                if let Some(picks) = &mut this.picks {
                    match sought {
                        Sought::Mine => picks.mine = listed,
                        Sought::Words(words) => picks.all = Some((words, listed)),
                    }
                }
                cx.notify();
            })
            .ok();
        })
    }

    pub(super) fn search_all(&mut self, cx: &mut Context<Self>) {
        let Some(picks) = &self.picks else {
            return;
        };
        let (repo, words) = (picks.repo.clone(), picks.words(cx));
        if !picks.may_search(&words) {
            return;
        }
        let reads = self.read_a_list(repo, Sought::Words(words.clone()), cx);
        if let Some(picks) = &mut self.picks {
            picks.all = Some((words, Listed::Reading));
            picks._reads = reads;
        }
        cx.notify();
    }

    pub(super) fn hide_issues(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picks = None;
        self.task.focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    pub(super) fn step_over_issues(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(picks) = &self.picks else {
            return;
        };
        let last = picks.rows(&picks.words(cx)).saturating_sub(1);
        let at = match down {
            true => (picks.at + 1).min(last),
            false => picks.at.saturating_sub(1),
        };
        if let Some(picks) = &mut self.picks {
            picks.at = at;
        }
        cx.notify();
    }

    pub(super) fn take_the_chosen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picks) = &self.picks else {
            return;
        };
        let words = picks.words(cx);
        let chosen = picks.shown(&words).get(picks.at).map(|issue| issue.number);
        match chosen {
            Some(number) => self.take_an_issue(number, window, cx),
            None => self.search_all(cx),
        }
    }

    pub(super) fn take_an_issue(
        &mut self,
        number: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(project), Some(picks)) = (self.project, &self.picks) else {
            return;
        };
        let repo = picks.repo.clone();
        let id = IssueId { repo, number };
        self.hide_issues(window, cx);
        let written = self.task.read(cx).value().trim().to_owned();
        self.read_the_issue((project, id), (written, Duration::ZERO), window, cx);
    }
}

#[cfg(test)]
mod tests {
    use ade_core::forge::{Author, Standing};
    use ade_core::time;

    use super::*;

    #[test]
    fn an_issue_is_found_by_its_name_its_number_and_its_label() {
        let issue = Issue {
            number: 12,
            title: "Percent field accepts 120".to_owned(),
            url: None,
            labels: vec!["bug".to_owned()],
            author: Author {
                login: "devon".to_owned(),
                standing: Standing::Outsider,
            },
            is_open: true,
            changed_at: time::now(),
        };
        for words in ["", "percent", "FIELD", "bug", "12", "#1"] {
            assert!(has(&issue, words), "{words}");
        }
        for words in ["currency", "#2", "42"] {
            assert!(!has(&issue, words), "{words}");
        }
    }
}
