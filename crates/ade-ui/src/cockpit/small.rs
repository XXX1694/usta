use std::collections::{HashMap, HashSet};
use std::future::Future;

use ade_core::{AgentKind, AgentStatus, SessionId, TaskSession, TimelineItem, title_of};
use ade_git::to_commit;
use ade_small::{Door, Job, Line, runs_low};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::Context;
use tokio::sync::oneshot;

use super::{Change, Cockpit};
use crate::prefs;
use crate::session::body_of;

const NEW_FOR: TimeDelta = TimeDelta::minutes(5);
const ANSWERS_TOLD: usize = 6;

type DraftKey = (Option<i64>, u32, u32, u32);

#[derive(Default)]
pub(super) struct Small {
    line: Line,
    asked_titles: HashSet<SessionId>,
    titles: HashMap<SessionId, (String, String)>,
    drafts: HashMap<SessionId, (DraftKey, Option<String>)>,
    summaries: HashMap<SessionId, (DateTime<Utc>, Option<String>)>,
}

pub(crate) fn away_from_the_window<T: Send + 'static>(
    work: impl Future<Output = Option<T>> + Send + 'static,
) -> oneshot::Receiver<Option<T>> {
    let (tell, told) = oneshot::channel();
    let begun = std::thread::Builder::new()
        .name("usta-small".to_owned())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let done = runtime.ok().and_then(|runtime| runtime.block_on(work));
            drop(tell.send(done));
        });
    if let Err(error) = begun {
        tracing::warn!(%error, "a small job has no thread");
    }
    told
}

async fn done(line: Line, door: Door, model: String, job: Job) -> Option<String> {
    let _turn = line.turn().await?;
    if runs_low().await || !door.is_open().await {
        return None;
    }
    match door.ask(&model, &job).await {
        Ok(told) => Some(told),
        Err(error) => {
            tracing::info!(%error, "the local model did not help this time");
            None
        }
    }
}

impl Cockpit {
    fn helper(&self, cx: &Context<Self>) -> Option<(Door, String)> {
        let chosen = &prefs::read(cx).local_model;
        let is_ready = chosen.on && !chosen.name.is_empty();
        is_ready.then(|| (Door::on(chosen.port), chosen.name.clone()))
    }

    fn ask_small(
        &mut self,
        job: impl Future<Output = Option<Job>> + Send + 'static,
        cx: &mut Context<Self>,
        hears: impl FnOnce(&mut Self, Option<String>, &mut Context<Self>) + 'static,
    ) {
        let Some((door, model)) = self.helper(cx) else {
            return;
        };
        let line = self.small.line.clone();
        let told = away_from_the_window(async move {
            let job = job.await?;
            done(line, door, model, job).await
        });
        cx.spawn(async move |this, cx| {
            let told = told.await.ok().flatten();
            this.update(cx, |this, cx| {
                hears(this, told, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn follow_small_jobs(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        self.put_small_titles_on(changes);
        if self.helper(cx).is_none() {
            return;
        }
        for change in changes {
            let Change::Session(id) = change else {
                continue;
            };
            let Some(session) = self.state.session(*id).cloned() else {
                continue;
            };
            if session.agent == AgentKind::Claude {
                self.ask_for_a_title(&session, cx);
                self.ask_for_a_summary(&session, cx);
                self.ask_for_a_draft(&session, cx);
            }
        }
    }

    fn put_small_titles_on(&mut self, changes: &[Change]) {
        for change in changes {
            let Change::Session(id) = change else {
                continue;
            };
            let Some((first_line, better)) = self.small.titles.get(id).cloned() else {
                continue;
            };
            self.state.mark(*id, |session| {
                if session.given_title.is_none() && session.title == first_line {
                    session.title = better;
                }
            });
        }
    }

    fn ask_for_a_title(&mut self, session: &TaskSession, cx: &mut Context<Self>) {
        let id = session.id;
        let is_new = ade_core::time::now() - session.created_at < NEW_FOR;
        let is_first_line = title_of(&session.prompt).as_ref() == Some(&session.title);
        let is_asked_for = is_new && is_first_line && session.given_title.is_none();
        if !is_asked_for || !self.small.asked_titles.insert(id) {
            return;
        }
        let (first_line, job) = (session.title.clone(), Job::title(&session.prompt));
        self.ask_small(async { Some(job) }, cx, move |this, told, _| {
            if let Some(better) = told {
                this.small.titles.insert(id, (first_line, better));
                this.put_small_titles_on(&[Change::Session(id)]);
            }
        });
    }

    fn ask_for_a_summary(&mut self, session: &TaskSession, cx: &mut Context<Self>) {
        let is_over = matches!(
            session.agent_status,
            AgentStatus::Done | AgentStatus::ReadyForReview
        );
        let Some(rested) = session.rested_at.filter(|_| is_over) else {
            return;
        };
        let id = session.id;
        if self
            .small
            .summaries
            .get(&id)
            .is_some_and(|(at, _)| *at == rested)
        {
            return;
        }
        let answers = self.answers_of(id);
        if answers.is_empty() {
            return;
        }
        self.small.summaries.insert(id, (rested, None));
        let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
        let job = Job::summary(&answers);
        self.ask_small(async { Some(job) }, cx, move |this, told, _| {
            if let Some((at, summary)) = this.small.summaries.get_mut(&id)
                && *at == rested
            {
                *summary = told;
            }
        });
    }

    fn answers_of(&self, id: SessionId) -> Vec<String> {
        let Some(timeline) = self.state.timeline(id) else {
            return Vec::new();
        };
        let mut answers: Vec<String> = timeline
            .items()
            .iter()
            .rev()
            .filter_map(|item| match item {
                TimelineItem::Text(event) => Some(body_of(event).to_owned()),
                _ => None,
            })
            .take(ANSWERS_TOLD)
            .collect();
        answers.reverse();
        answers
    }

    fn draft_key(&self, session: &TaskSession) -> Option<DraftKey> {
        let git = self.git_of(session)?;
        let diff = session.diff;
        (!git.files.is_empty()).then_some((
            git.snapshot.committed_at,
            diff.files,
            diff.added,
            diff.removed,
        ))
    }

    fn ask_for_a_draft(&mut self, session: &TaskSession, cx: &mut Context<Self>) {
        let id = session.id;
        let is_named = self.commit_subject(session).is_some();
        let Some(key) = self.draft_key(session).filter(|_| is_named) else {
            return;
        };
        if self
            .small
            .drafts
            .get(&id)
            .is_some_and(|(known, _)| *known == key)
        {
            return;
        }
        self.small.drafts.insert(id, (key, None));
        let root = session.project_root.clone();
        let job = async move {
            let told = to_commit(&root).ok()?;
            (!told.diff.is_empty()).then(|| Job::commit(&told.files, &told.diff))
        };
        self.ask_small(job, cx, move |this, told, _| {
            if let Some((known, draft)) = this.small.drafts.get_mut(&id)
                && *known == key
            {
                *draft = told;
            }
        });
    }

    pub fn commit_draft(&self, session: &TaskSession) -> Option<String> {
        let plain = self.commit_subject(session)?;
        let key = self.draft_key(session);
        let known = self.small.drafts.get(&session.id);
        let drafted = known.filter(|(known, _)| Some(*known) == key);
        Some(
            drafted
                .and_then(|(_, draft)| draft.clone())
                .unwrap_or(plain),
        )
    }

    pub fn small_summary(&self, session: &TaskSession) -> Option<&str> {
        let (at, summary) = self.small.summaries.get(&session.id)?;
        summary
            .as_deref()
            .filter(|_| session.rested_at == Some(*at))
    }
}
