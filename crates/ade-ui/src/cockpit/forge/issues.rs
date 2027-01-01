use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::forge::{Issue, IssueId, IssueLink, PrState, Repo, Standing};
use ade_core::given::{self, Given};
use ade_core::strangers::Strangers;
use ade_core::{Lack, ProjectId, SessionId, Store, StoreAsk, time};
use ade_forge::{Body, Door, Sought};
use gpui_kit::{App, AppContext as _, Context, Task};

use crate::cockpit::Cockpit;
use crate::forge::{name_of_the_file, text_of_an_issue};
use crate::tokens::waits;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakenIssue {
    pub link: IssueLink,
    pub issue: Issue,
    pub body: Body,
    pub file: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeenIssue {
    pub link: IssueLink,
    pub issue: Issue,
    pub body: Body,
}

#[derive(Default)]
pub(super) struct Issues {
    servers: HashMap<ProjectId, Option<Repo>>,
    linked: HashMap<SessionId, IssueLink>,
    watched: HashSet<SessionId>,
    still_open: HashSet<SessionId>,
    pub(super) writing: HashSet<SessionId>,
    others: HashMap<SessionId, Strangers>,
}

impl Issues {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.linked.remove(&session);
        self.watched.remove(&session);
        self.still_open.remove(&session);
        self.writing.remove(&session);
    }
}

fn with_what_is_kept(known: Option<IssueLink>, kept: IssueLink) -> IssueLink {
    match known {
        Some(known) if known.id == kept.id => IssueLink {
            closed_at: kept.closed_at.or(known.closed_at),
            told_at: kept.told_at.max(known.told_at),
            ..known
        },
        Some(known) if kept.closed_at.is_none() => known,
        _ => kept,
    }
}

fn taken(
    door: &dyn Door,
    id: IssueId,
    (home, root, session): (PathBuf, PathBuf, SessionId),
) -> Result<TakenIssue, Lack> {
    let (issue, body) = door.issue(&id.repo, id.number)?;
    let (name, from) = name_of_the_file(&id, &issue.author);
    let text = text_of_an_issue(&issue.title, &body.text);
    let what = given::letter(&text, &ade_git::secrets_of(&root));
    let given = Given {
        name: &name,
        from: &from,
        what: &what,
    };
    let file =
        given::write(&home, session, given).map_err(|error| Lack::Said(error.to_string()))?;
    let link = IssueLink {
        id,
        title: issue.title.clone(),
        closed_at: None,
        told_at: None,
    };
    Ok(TakenIssue {
        link,
        issue,
        body,
        file,
    })
}

fn seen(door: &dyn Door, id: IssueId, root: &Path) -> Result<SeenIssue, Lack> {
    let (issue, body) = door.issue(&id.repo, id.number)?;
    let secrets = ade_git::secrets_of(root);
    let text = given::letter(&body.text, &secrets);
    let title = issue.title.clone();
    let link = IssueLink {
        id,
        title: secrets.veiled(&title).unwrap_or(title),
        closed_at: None,
        told_at: None,
    };
    let hid_something = body.hid_something || text.had_hidden_text;
    let body = Body {
        text: text.text,
        hid_something,
        ..body
    };
    Ok(SeenIssue { link, issue, body })
}

impl Cockpit {
    pub fn server_of(&self, project: ProjectId) -> Option<&Repo> {
        self.forge.issues.servers.get(&project)?.as_ref()
    }

    pub fn learn_the_server(&mut self, project: ProjectId, cx: &Context<Self>) {
        let is_known = self.server_of(project).is_some();
        let Some(root) = self.state().project(project).map(|it| it.root.clone()) else {
            return;
        };
        if is_known || self.doors().is_none() {
            return;
        }
        let read = cx.background_spawn(async move { ade_git::origin_address(&root) });
        cx.spawn(async move |this, cx| {
            let repo = read.await.as_deref().and_then(Repo::at);
            this.update(cx, |this, cx| {
                this.forge.issues.servers.insert(project, repo);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn takes_an_issue(
        &mut self,
        project: ProjectId,
        id: IssueId,
        cx: &Context<Self>,
    ) -> Task<Result<TakenIssue, Lack>> {
        let root = self.state().project(project).map(|it| it.root.clone());
        let (Some(doors), Some(home), Some(root)) = (self.doors(), self.home(), root) else {
            return Task::ready(Err(Lack::NoProgram));
        };
        let session = self.session_to_come(project);
        cx.background_spawn(async move {
            let door = doors.door(id.repo.kind)?;
            taken(&*door, id, (home, root, session))
        })
    }

    pub fn sees_an_issue(
        &self,
        project: ProjectId,
        id: IssueId,
        cx: &App,
    ) -> Task<Result<SeenIssue, Lack>> {
        let root = self.state().project(project).map(|it| it.root.clone());
        let (Some(doors), Some(root)) = (self.doors(), root) else {
            return Task::ready(Err(Lack::NoProgram));
        };
        cx.background_spawn(async move {
            let door = doors.door(id.repo.kind)?;
            seen(&*door, id, &root)
        })
    }

    pub(in crate::cockpit) fn knows_the_issues_of_the_queue(&mut self) {
        for task in self.state.queue().tasks() {
            if let Some((session, issue)) = task.session_id.zip(task.issue.as_ref()) {
                let linked = self.forge.issues.linked.entry(session);
                linked.or_insert_with(|| issue.link.clone());
            }
        }
    }

    pub fn reads_issues(
        &self,
        repo: Repo,
        sought: Sought,
        cx: &Context<Self>,
    ) -> Task<Result<Vec<Issue>, Lack>> {
        let Some(doors) = self.doors() else {
            return Task::ready(Err(Lack::NoProgram));
        };
        cx.background_spawn(async move { doors.door(repo.kind)?.issues(&repo, &sought) })
    }

    pub fn will_read(&mut self, project: ProjectId, taken: &TakenIssue) {
        let session = self.session_to_come(project);
        let author = &taken.issue.author;
        match author.standing {
            Standing::Me => self.forge.issues.others.remove(&session),
            _ => {
                let other = Strangers::person(&author.login);
                self.forge.issues.others.insert(session, other)
            }
        };
    }

    pub(in crate::cockpit) fn strangers_it_begins_with(
        &mut self,
        session: SessionId,
    ) -> Option<Strangers> {
        self.forge.issues.others.remove(&session)
    }

    pub fn forgets_the_text_of(&self, taken: &TakenIssue, cx: &Context<Self>) {
        let file = taken.file.clone();
        cx.background_spawn(async move {
            if let Err(error) = std::fs::remove_file(&file) {
                tracing::debug!(%error, "the text of an issue nobody took stays");
            }
        })
        .detach();
    }

    pub fn issue_of(&self, session: SessionId) -> Option<&IssueLink> {
        self.forge.issues.linked.get(&session)
    }

    pub fn issue_is_still_open(&self, session: SessionId) -> bool {
        self.forge.issues.still_open.contains(&session)
    }

    pub fn links_an_issue(&mut self, session: SessionId, link: IssueLink, cx: &mut Context<Self>) {
        let ask = StoreAsk::Issue {
            session,
            link: Box::new(link.clone()),
        };
        self.forge.issues.linked.insert(session, link);
        self.write_the_prs(vec![ask], cx);
        cx.notify();
    }

    pub(super) fn read_the_issues(&self, store: Arc<Store>, cx: &Context<Self>) {
        let read = cx.background_spawn(async move { store.issues() });
        cx.spawn(async move |this, cx| match read.await {
            Ok(linked) => {
                this.update(cx, |this, cx| {
                    for (session, kept) in linked {
                        let linked = &mut this.forge.issues.linked;
                        let known = linked.remove(&session);
                        linked.insert(session, with_what_is_kept(known, kept));
                    }
                    cx.notify();
                })
                .ok();
            }
            Err(error) => tracing::warn!(%error, "the issues of sessions could not be read"),
        })
        .detach();
    }

    pub(super) fn look_after_the_issues(&mut self, cx: &Context<Self>) {
        let merged = self
            .forge
            .followed
            .iter()
            .filter_map(|(session, followed)| {
                let seen = followed.seen.as_ref()?;
                (seen.state == PrState::Merged).then_some(*session)
            });
        let issues = &self.forge.issues;
        let waiting: Vec<(SessionId, IssueLink)> = merged
            .filter(|session| !issues.watched.contains(session))
            .filter_map(|session| Some((session, issues.linked.get(&session)?.clone())))
            .filter(|(_, link)| link.closed_at.is_none())
            .collect();
        for (session, link) in waiting {
            self.forge.issues.watched.insert(session);
            self.look_whether_it_closed(session, link, cx);
        }
    }

    fn look_whether_it_closed(&self, session: SessionId, link: IssueLink, cx: &Context<Self>) {
        let Some(doors) = self.doors() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            for pause in waits::AN_ISSUE_CLOSES {
                cx.background_executor().timer(pause).await;
                let (doors, id) = (Arc::clone(&doors), link.id.clone());
                let read = cx.background_spawn(async move {
                    let door = doors.door(id.repo.kind)?;
                    door.issue(&id.repo, id.number)
                });
                let Ok((issue, _)) = read.await else {
                    continue;
                };
                let told = this.update(cx, |this, cx| {
                    this.hears_of_the_issue(session, issue.is_open, cx);
                });
                if told.is_err() || !issue.is_open {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn close_the_issue(&self, session: SessionId, cx: &Context<Self>) {
        let link = self.issue_of(session).cloned();
        let (Some(doors), Some(link)) = (self.doors(), link) else {
            return;
        };
        let done = cx.background_spawn(async move {
            let door = doors.door(link.id.repo.kind)?;
            door.close_issue(&link.id.repo, link.id.number)
        });
        cx.spawn(async move |this, cx| {
            let done: Result<(), Lack> = done.await;
            this.update(cx, |this, cx| {
                this.hears_of_the_issue(session, done.is_err(), cx);
            })
            .ok();
        })
        .detach();
    }

    fn hears_of_the_issue(&mut self, session: SessionId, is_open: bool, cx: &mut Context<Self>) {
        let Some(link) = self.issue_of(session).cloned() else {
            return;
        };
        if is_open {
            self.forge.issues.still_open.insert(session);
            cx.notify();
            return;
        }
        self.forge.issues.still_open.remove(&session);
        let closed_at = Some(time::now());
        self.links_an_issue(session, IssueLink { closed_at, ..link }, cx);
    }
}
