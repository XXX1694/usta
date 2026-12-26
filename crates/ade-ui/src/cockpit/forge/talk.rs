use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::enclosed::enclose;
use ade_core::forge::{Check, JobId, Outcome, Pr, PrId, Standing, Thread};
use ade_core::given::{self, Cleaned, Given};
use ade_core::strangers::Strangers;
use ade_core::{Lack, SessionId};
use ade_forge::cut;
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context};

use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::forge::{Label, quoted, to_answer_the_comments, to_fix_the_check};

const NEAR: usize = 12;
const MOST_COMMENTS: usize = 20;

#[derive(Clone, Debug)]
pub enum Heard<T> {
    Reading,
    Here(Arc<T>),
    Missing(Lack),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckLog {
    pub near: String,
    pub whole: Cleaned,
}

struct Threads {
    changed_at: DateTime<Utc>,
    read_at: Option<DateTime<Utc>>,
    has_failed: bool,
    heard: Heard<Vec<Thread>>,
}

impl Threads {
    fn are_of(&self, changed_at: DateTime<Utc>, read_at: Option<DateTime<Utc>>) -> bool {
        let is_the_same = self.changed_at == changed_at;
        is_the_same && !(self.has_failed && self.read_at != read_at)
    }
}

#[derive(Default)]
pub(super) struct Talk {
    logs: HashMap<JobId, Heard<Option<CheckLog>>>,
    threads: HashMap<PrId, Threads>,
    given: HashMap<(SessionId, String), PathBuf>,
}

impl Talk {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.given.retain(|(owner, _), _| *owner != session);
    }
}

fn first_to_read(pr: &Pr) -> Option<JobId> {
    pr.failed().find_map(|check| check.job)
}

enum Told {
    Cleaned(Cleaned, Option<Strangers>),
    AsWritten(String, Option<Strangers>),
}

fn others_in(threads: &[Thread]) -> Option<Strangers> {
    let notes = threads.iter().flat_map(|thread| &thread.notes);
    let others = notes.filter(|note| note.author.standing != Standing::Me);
    let mut people = others.map(|note| Strangers::person(&note.author.login));
    let mut all = people.next()?;
    people.for_each(|other| all.meet(&other));
    Some(all)
}

pub(crate) fn is_open(thread: &Thread) -> bool {
    !thread.is_resolved && !thread.notes.is_empty()
}

impl Cockpit {
    pub fn log_of(&self, job: JobId) -> Option<&Heard<Option<CheckLog>>> {
        self.forge.talk.logs.get(&job)
    }

    pub fn threads_of(&self, pr: &PrId) -> Vec<Thread> {
        match self.forge.talk.threads.get(pr) {
            Some(Threads {
                heard: Heard::Here(threads),
                ..
            }) => {
                let open = threads.iter().filter(|thread| is_open(thread));
                open.cloned().collect()
            }
            _ => Vec::new(),
        }
    }

    pub(super) fn read_what_is_shown(&mut self, cx: &mut Context<Self>) {
        if !Part::Links.is_open() || self.doors().is_none() {
            return;
        }
        let shown = self.shown_session();
        self.looks_for_a_way_in(shown, cx);
        let known = shown.and_then(|session| self.pr_of(session).cloned());
        let read_at = known.as_ref().and_then(|known| known.read_at);
        let seen = known.and_then(|known| known.seen.clone());
        let Some((session, pr)) = shown.zip(seen).filter(|(_, pr)| !pr.is_over()) else {
            return;
        };
        self.read_the_rules(&pr.id.repo, false, cx);
        if let Some(job) = first_to_read(&pr) {
            self.read_the_log(session, &pr.id, job, false, cx);
        }
        let known = self.forge.talk.threads.get(&pr.id);
        let is_known = known.is_some_and(|known| known.are_of(pr.changed_at, read_at));
        if pr.open_threads > 0 && !is_known {
            self.read_the_threads(&pr, read_at, cx);
        }
    }

    pub fn read_the_log(
        &mut self,
        session: SessionId,
        pr: &PrId,
        job: JobId,
        once_more: bool,
        cx: &mut Context<Self>,
    ) {
        let known = self.forge.talk.logs.get(&job);
        let is_missing = matches!(known, Some(Heard::Missing(_)));
        if known.is_some() && !(once_more && is_missing) {
            return;
        }
        let root = self
            .state
            .session(session)
            .map(|it| it.project_root.clone());
        let (Some(doors), Some(root)) = (self.doors(), root) else {
            return;
        };
        self.forge.talk.logs.insert(job, Heard::Reading);
        let pr = pr.clone();
        let read = cx.background_spawn(async move {
            let log = doors.door(pr.repo.kind)?.log(&pr, job)?;
            let found = cut(&String::from_utf8_lossy(&log), NEAR);
            let values = ade_git::secrets_of(&root);
            Ok(found.map(|cut| CheckLog {
                near: given::log(&cut.near, &values).text,
                whole: given::log(&cut.text, &values),
            }))
        });
        cx.spawn(async move |this, cx| {
            let heard = match read.await {
                Ok(log) => Heard::Here(Arc::new(log)),
                Err(lack) => Heard::Missing(lack),
            };
            this.update(cx, |this, cx| {
                this.forge.talk.logs.insert(job, heard);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn read_the_threads(
        &mut self,
        pr: &Pr,
        read_at: Option<DateTime<Utc>>,
        cx: &mut Context<Self>,
    ) {
        let Some(doors) = self.doors() else {
            return;
        };
        let (id, changed_at) = (pr.id.clone(), pr.changed_at);
        let before = self.forge.talk.threads.remove(&id);
        let known = Threads {
            changed_at,
            read_at,
            has_failed: false,
            heard: before.map_or(Heard::Reading, |before| before.heard),
        };
        self.forge.talk.threads.insert(id.clone(), known);
        let asked = id.clone();
        let read = cx.background_spawn(async move { doors.door(asked.repo.kind)?.threads(&asked) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                let known = this.forge.talk.threads.get_mut(&id);
                let known = known.filter(|known| known.changed_at == changed_at);
                match (known, read) {
                    (Some(known), Ok(threads)) => known.heard = Heard::Here(Arc::new(threads)),
                    (Some(known), Err(lack)) => {
                        known.has_failed = true;
                        if matches!(known.heard, Heard::Reading) {
                            known.heard = Heard::Missing(lack);
                        }
                    }
                    (None, _) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn log_to_give(&self, pr: &Pr) -> Option<(Check, Arc<Option<CheckLog>>)> {
        let mut failed = pr.failed();
        failed.find_map(|check| match self.forge.talk.logs.get(&check.job?)? {
            Heard::Here(log) if log.is_some() => Some((check.clone(), Arc::clone(log))),
            _ => None,
        })
    }

    pub fn give_the_log(&mut self, session: SessionId, pr: &Pr, cx: &mut Context<Self>) -> bool {
        let Some((check, log)) = self.log_to_give(pr) else {
            return false;
        };
        let Some(log) = log.as_ref().clone() else {
            return false;
        };
        let label = Label::of_a_check(&pr.id, &check.name, &log.whole.text);
        let words = to_fix_the_check(&pr.id, &pr.head, &check.name);
        let of_a_fork = pr
            .from_a_fork
            .then(|| Strangers::place(pr.id.repo.kind.name()));
        self.give(
            session,
            (label, words),
            Told::Cleaned(log.whole, of_a_fork),
            cx,
        );
        true
    }

    pub fn give_the_comments(
        &mut self,
        session: SessionId,
        pr: &Pr,
        only: Option<&str>,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut threads = self.threads_of(&pr.id);
        threads.retain(|thread| only.is_none_or(|only| thread.id == only));
        threads.truncate(MOST_COMMENTS);
        if threads.is_empty() {
            return false;
        }
        let one = threads.first().filter(|_| only.is_some());
        let text = quoted(&threads);
        let words = to_answer_the_comments(&pr.id, one.is_some());
        let label = Label::of_comments(&pr.id, one, &text);
        let others = others_in(&threads);
        self.give(session, (label, words), Told::AsWritten(text, others), cx);
        true
    }

    fn give(
        &mut self,
        session: SessionId,
        (label, words): (Label, String),
        told: Told,
        cx: &mut Context<Self>,
    ) {
        let root = self
            .state
            .session(session)
            .map(|it| it.project_root.clone());
        let (Some(home), Some(root)) = (self.home(), root) else {
            return;
        };
        let Label { name, from } = label;
        let key = (session, name.clone());
        let known = self.forge.talk.given.get(&key).cloned();
        let strangers = match &told {
            Told::AsWritten(_, strangers) | Told::Cleaned(_, strangers) => strangers.clone(),
        };
        let written = cx.background_spawn(async move {
            if let Some(path) = known.filter(|path| path.exists()) {
                return Ok(path);
            }
            let what = match told {
                Told::Cleaned(what, _) => what,
                Told::AsWritten(text, _) => given::letter(&text, &ade_git::secrets_of(&root)),
            };
            let given = Given {
                name: &name,
                from: &from,
                what: &what,
            };
            given::write(&home, session, given)
        });
        cx.spawn(async move |this, cx| {
            let written = written.await;
            this.update(cx, |this, cx| match written {
                Ok(path) => {
                    let draft = enclose(&words, [path.to_string_lossy()]);
                    this.forge.talk.given.insert(key, path);
                    if let Some(strangers) = strangers {
                        this.tell_of_strangers(session, strangers, cx);
                    }
                    this.offer_draft(session, draft, cx);
                }
                Err(error) => tracing::warn!(%error, "a text for an agent was not written"),
            })
            .ok();
        })
        .detach();
    }
}

pub(crate) fn order_of(outcome: &Outcome) -> u8 {
    match outcome {
        Outcome::Failed => 0,
        Outcome::NotRun => 1,
        Outcome::NeedsAPerson => 2,
        Outcome::Unknown(_) => 3,
        Outcome::Runs => 4,
        Outcome::Waits => 5,
        Outcome::Passed => 6,
        Outcome::Cancelled => 7,
        Outcome::Skipped => 8,
    }
}
