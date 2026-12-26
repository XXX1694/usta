use std::path::PathBuf;
use std::sync::Arc;

use ade_core::program::ProgramError;
use ade_core::{
    AgentKind, BusEvent, EventId, SessionId, StoreAsk, TaskSession, TimelineItem, TraceEvent,
};
use ade_git::{CommitId, Holders};
use ade_host::copies::{Equipped, Named, Yard};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, AsyncWindowContext, Context, WeakEntity, Window};

use super::arrival::Vantage;
use super::problem::told;
use super::work::explain;
use crate::cockpit::{Cockpit, Trouble};
use crate::demo;
use crate::fault::Fault;
use crate::session::body_of;
use crate::terminals::Copier;
use crate::toasts::{self, Toast};
use crate::tokens::waits;

const KEY: &str = "fork";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fork {
    pub of: SessionId,
    pub after: EventId,
    pub in_its_own: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Forks {
    pub here: bool,
    pub in_its_own: bool,
}

#[derive(Clone)]
struct Next {
    words: String,
    said_at: DateTime<Utc>,
}

struct Copy {
    copier: Copier,
    from: String,
    to: String,
    transcript: PathBuf,
    next: Option<Next>,
    folder: PathBuf,
    title: String,
    own: Option<(Yard, Holders)>,
}

struct Made {
    equipped: Option<Equipped>,
    edits: usize,
}

struct Forked {
    session: TaskSession,
    edits: usize,
}

enum Refused {
    PlaceIsLost,
    NoWorktree(Box<Fault>),
    NoCopy(ProgramError),
}

impl Copy {
    fn makes(self, session: SessionId) -> Result<Made, Refused> {
        let until = match &self.next {
            None => None,
            Some(next) => {
                let found = ade_bridge::answer_before(&self.transcript, &next.words, next.said_at);
                let found = found.map_err(|error| Refused::NoCopy(error.into()))?;
                Some(found.ok_or(Refused::PlaceIsLost)?)
            }
        };
        let equipped = match &self.own {
            None => None,
            Some((yard, in_use)) => {
                let head = CommitId::head_of(&self.folder);
                let named = Named {
                    task: &self.title,
                    ..Named::default()
                };
                let made = head.and_then(|head| yard.prepares(session, (named, head), in_use));
                Some(made.map_err(|error| Refused::NoWorktree(explain(&error, yard, None)))?)
            }
        };
        let own = equipped.as_ref().map(|equipped| &equipped.slot.path);
        let folder = own.unwrap_or(&self.folder);
        let ids = (self.from.as_str(), self.to.as_str());
        let copied = self.copier.copies(ids, until.as_deref(), folder);
        copied.map_err(Refused::NoCopy)?;
        let brought = own.filter(|_| self.next.is_none());
        let brought = brought.map(|own| ade_git::bring_edits(&self.folder, own));
        let brought = brought.transpose().unwrap_or_else(|error| {
            tracing::warn!(kind = %error.in_short(), "the edits did not go along");
            None
        });
        let brought = brought.unwrap_or_default();
        if let Some(error) = &brought.first_failure {
            tracing::warn!(kind = %error.in_short(), "some of the edits did not go along");
        }
        Ok(Made {
            equipped,
            edits: brought.files,
        })
    }
}

fn is_a_message(item: &TimelineItem) -> Option<&TraceEvent> {
    match item {
        TimelineItem::Prompt(event) => Some(event),
        _ => None,
    }
}

impl Cockpit {
    pub fn may_go_on_apart(&self, of: SessionId) -> Forks {
        let Some(session) = self.state.session(of) else {
            return Forks::default();
        };
        if self.stands_in(of) {
            return Forks {
                here: session.slot.is_none(),
                in_its_own: true,
            };
        }
        let is_known = session.agent_session.is_some() && session.transcript.is_some();
        if session.agent != AgentKind::Claude || !is_known {
            return Forks::default();
        }
        let git = self.git_of(session);
        let has_commits = git.is_some_and(|git| git.snapshot.head.is_some());
        Forks {
            here: session.slot.is_none(),
            in_its_own: has_commits && session.project_id.is_some() && self.slots.home.is_some(),
        }
    }

    fn message_after(&self, fork: Fork) -> Option<Next> {
        let timeline = self.state.timeline(fork.of)?;
        let mut messages = timeline.items().iter().filter_map(is_a_message);
        messages.find(|message| message.id == fork.after)?;
        let next = messages.next()?;
        Some(Next {
            words: body_of(next).to_owned(),
            said_at: next.started_at,
        })
    }

    fn name_of_a_fork(&self, title: &str) -> String {
        let is_taken = |name: &str| {
            let mut sessions = self.state.sessions().iter();
            sessions.any(|session| session.shown_title() == name)
        };
        let name = say::fork::named(title);
        let again = |at: usize| say::fork::named_again(title, at);
        let mut names = std::iter::once(name).chain((2..).map(again));
        names.find(|name| !is_taken(name)).unwrap_or_default()
    }

    pub fn goes_on_apart(
        &mut self,
        fork: Fork,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if demo::refuses(window, cx) {
            return false;
        }
        let may = self.may_go_on_apart(fork.of);
        let is_possible = match fork.in_its_own {
            true => may.in_its_own && self.slots.preparing.is_none(),
            false => may.here,
        };
        let known = self.state.session(fork.of).cloned();
        let known = known.filter(|_| is_possible && !self.slots.forking);
        let Some((known, from, transcript)) = known.and_then(|known| {
            let (from, transcript) = (known.agent_session.clone()?, known.transcript.clone()?);
            Some((known, from, transcript))
        }) else {
            return false;
        };
        let (id, to) = (SessionId::new(), SessionId::new().to_string());
        let own = known.project_id.filter(|_| fork.in_its_own);
        let own = own.and_then(|project| {
            let yard = self.yard(project)?;
            Some((project, (yard, self.holders(cx))))
        });
        if fork.in_its_own && own.is_none() {
            return false;
        }
        if let Some((project, _)) = &own {
            self.slots.preparing = Some((*project, id));
            self.slots.arriving.insert(id);
        }
        let next = self.message_after(fork);
        let until = next.as_ref().map(|next| next.said_at);
        let copy = Copy {
            copier: self.terminals.read(cx).copier(),
            from,
            to: to.clone(),
            transcript,
            next,
            folder: known.project_root.clone(),
            title: known.shown_title().to_owned(),
            own: own.map(|(_, own)| own),
        };
        self.slots.forking = true;
        let begins = Toast::info(say::fork::begins()).key(KEY);
        toasts::push(begins.stays(waits::A_TALK_IS_COPIED), window, cx);
        let vantage = self.vantage(window, cx);
        let made = cx.background_spawn(async move { copy.makes(id) });
        cx.spawn_in(window, async move |this, cx| {
            let made = made.await;
            let forked = this.update_in(cx, |this, window, cx| {
                toasts::dismiss_key(KEY, cx);
                this.settles_the_fork(id, made, &known, window, cx)
            });
            let Ok(Some(mut forked)) = forked else {
                return;
            };
            forked.session.agent_session = Some(to);
            Self::brings_the_history((fork.of, until), &forked.session, &this, cx).await;
            this.update_in(cx, |this, window, cx| {
                this.opens_the_fork(forked, &known, &vantage, window, cx);
            })
            .ok();
        })
        .detach();
        true
    }

    fn settles_the_fork(
        &mut self,
        id: SessionId,
        made: Result<Made, Refused>,
        of: &TaskSession,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Forked> {
        self.slots.forking = false;
        let is_own = self.slots.arriving.contains(&id);
        if is_own {
            self.slots.preparing = None;
        }
        let refused = |this: &mut Self, why: String, cx: &mut Context<Self>| {
            this.report(Trouble::new(KEY, say::fork::did_not_go(), why), cx);
        };
        let (slot, edits) = match made {
            Ok(Made { equipped, edits }) => {
                let slot = equipped.and_then(|made| self.settle_slot(Ok(made), cx).ok());
                (slot, edits)
            }
            Err(why) => {
                self.slots.arriving.remove(&id);
                match why {
                    Refused::PlaceIsLost => {
                        refused(self, say::fork::place_is_lost().to_owned(), cx);
                    }
                    Refused::NoWorktree(fault) => toasts::push(told(&fault), window, cx),
                    Refused::NoCopy(error) => {
                        tracing::warn!(kind = %error.in_short(), "a talk was not copied");
                        refused(self, say::fork::no_copy().to_owned(), cx);
                    }
                }
                if let Some(project) = of.project_id.filter(|_| is_own) {
                    self.review_worktrees(project, false, cx);
                }
                self.resume_the_next(window, cx);
                return None;
            }
        };
        let folder = slot.as_ref().map(|slot| slot.path.clone());
        let folder = folder.unwrap_or_else(|| of.project_root.clone());
        let title = self.name_of_a_fork(of.shown_title());
        let mut session = TaskSession::new(title.clone(), of.prompt.clone(), folder)
            .with_id(id)
            .with_agent(of.agent)
            .with_permission_mode(of.permission_mode)
            .orchestrating(of.orchestrates)
            .choosing_the_team_by_size(of.team_by_size);
        session.rename(title);
        session.project_id = of.project_id;
        session.model.clone_from(&of.model);
        session.effort = of.effort;
        session.strangers.clone_from(&of.strangers);
        if let Some(slot) = slot {
            session.slot = Some(slot.index);
            session.branch = slot.branch;
        }
        Some(Forked { session, edits })
    }

    async fn brings_the_history(
        (from, until): (SessionId, Option<DateTime<Utc>>),
        session: &TaskSession,
        this: &WeakEntity<Self>,
        cx: &mut AsyncWindowContext,
    ) {
        let pen = this.update(cx, |this, _| this.pen.clone()).ok().flatten();
        let Some(pen) = pen else {
            return;
        };
        let ask = StoreAsk::Fork {
            from,
            until,
            fork: Box::new(session.clone()),
        };
        let written = cx.background_spawn(pen.writes(ask)).await;
        if let Err(error) = written {
            this.update(cx, |this, cx| {
                let told = Trouble::new(
                    KEY,
                    say::fork::history_stayed(),
                    say::fork::claude_knows_it(),
                );
                this.store_failed(&error, told, cx);
            })
            .ok();
        }
    }

    fn opens_the_fork(
        &mut self,
        Forked { session, edits }: Forked,
        of: &TaskSession,
        vantage: &Vantage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (id, title) = (session.id, session.title.clone());
        let conversation = session.agent_session.clone();
        let own = session.project_id.filter(|_| session.slot.is_some());
        let front = self.has_not_moved(vantage, window, cx);
        self.terminals.update(cx, |terminals, cx| {
            if session.slot.is_some() {
                terminals.share_caches(id);
            }
            terminals.run_agent(&session, conversation.as_deref(), front, window, cx)
        });
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
        self.slots.arriving.remove(&id);
        if front {
            self.open_session(id, cx);
            self.focus_after_dialogs(id, window, cx);
        } else {
            self.says_the_fork_is_ready(id, title, window, cx);
        }
        if let Some(project) = own {
            let left = self.git_of(of).map_or(0, |git| git.files.len());
            if left > edits {
                let stayed = Toast::info(say::fork::edits_stayed(left - edits)).key(KEY);
                toasts::push(stayed.stays(toasts::SESSION_NOTE), window, cx);
            }
            self.review_worktrees(project, false, cx);
            self.resume_the_next(window, cx);
        }
        cx.notify();
    }

    fn says_the_fork_is_ready(
        &self,
        id: SessionId,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let opener = cx.weak_entity();
        let ready = Toast::info(say::fork::is_ready())
            .key(toasts::of_session(id))
            .title(title)
            .on_click(move |_, cx| {
                opener
                    .update(cx, |cockpit, cx| cockpit.open_session(id, cx))
                    .ok();
            });
        toasts::push(ready, window, cx);
    }
}
