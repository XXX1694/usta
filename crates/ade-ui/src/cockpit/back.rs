use std::collections::HashMap;
use std::sync::Arc;

use ade_core::wish::{self, Act};
use ade_core::{
    AgentStatus, BusEvent, BusRecv, Checkpoint, CheckpointNews, EventId, Foreseen, GoBack, Moment,
    SessionId, TimelineItem, TraceEvent, TracePayload, WentBack,
};
use ade_git::{Checkpoints, GitError};
use ade_words as say;
use chrono::{DateTime, Local, TimeDelta, Utc};
use gpui_kit::{AppContext as _, Context, Task};

use super::{Cockpit, Trouble};

const BELONGS_WITHIN: TimeDelta = TimeDelta::seconds(15);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackStands {
    Goes,
    Went {
        to: DateTime<Utc>,
        went: Arc<WentBack>,
        was_not_compared: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPoint {
    NoGit,
    NotKept,
}

#[derive(Default)]
struct Known {
    points: Vec<Checkpoint>,
    has_no_git: bool,
}

#[derive(Default)]
pub(super) struct Backs {
    known: HashMap<SessionId, Known>,
    stands: HashMap<SessionId, BackStands>,
    staged: HashMap<String, Foreseen>,
}

impl Backs {
    fn ids_of(&self, session: SessionId) -> Vec<String> {
        let known = self.known.get(&session).into_iter();
        let points = known.flat_map(|known| &known.points);
        points.map(|point| point.id.clone()).collect()
    }

    fn learns(&mut self, session: SessionId, mut read: Known, before: &[String]) {
        let known = self.known.remove(&session).unwrap_or_default();
        let is_read = |point: &Checkpoint| read.points.iter().any(|it| it.id == point.id);
        let came_meanwhile = |point: &Checkpoint| !before.contains(&point.id) && !is_read(point);
        let points = known.points.into_iter();
        let late: Vec<Checkpoint> = points.filter(came_meanwhile).collect();
        read.has_no_git &= late.is_empty();
        read.points.extend(late);
        read.points.sort_by_key(|point| point.taken_at);
        self.known.insert(session, read);
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.known.remove(&session);
        self.stands.remove(&session);
    }
}

pub fn hour(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local).format("%H:%M").to_string()
}

impl Cockpit {
    pub fn point_before(&self, event: &TraceEvent) -> Result<&Checkpoint, NoPoint> {
        let known = self.backs.known.get(&event.session_id);
        let known = known.ok_or(NoPoint::NotKept)?;
        let apart = |point: &Checkpoint| (point.taken_at - event.started_at).abs();
        let before = known.points.iter();
        let before = before.filter(|point| point.moment == Moment::Before);
        let nearest = before.min_by_key(|point| apart(point));
        match nearest.filter(|point| apart(point) <= BELONGS_WITHIN) {
            Some(point) => Ok(point),
            None if known.has_no_git => Err(NoPoint::NoGit),
            None => Err(NoPoint::NotKept),
        }
    }

    pub(super) fn points_around(
        &self,
        session: SessionId,
        asked_at: DateTime<Utc>,
    ) -> Option<(String, String)> {
        let points = &self.backs.known.get(&session)?.points;
        let apart = |point: &&Checkpoint| (point.taken_at - asked_at).abs();
        let of_messages = || points.iter().filter(|point| point.moment == Moment::Before);
        let before = of_messages().min_by_key(apart)?;
        if apart(&before) > BELONGS_WITHIN {
            return None;
        }
        let next = of_messages().find(|point| point.taken_at > before.taken_at);
        let is_of_the_turn = |point: &&Checkpoint| {
            let is_later = point.taken_at > before.taken_at;
            is_later && next.is_none_or(|next| point.taken_at < next.taken_at)
        };
        let mut after = points.iter().filter(|point| point.moment == Moment::After);
        let after = after.rfind(is_of_the_turn).or(next)?;
        Some((before.id.clone(), after.id.clone()))
    }

    pub fn message_of_a_point(&self, session: SessionId, point: &Checkpoint) -> Option<EventId> {
        let items = self.state.timeline(session)?.items().iter();
        let prompts = items.filter_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event),
            _ => None,
        });
        let apart = |event: &TraceEvent| (point.taken_at - event.started_at).abs();
        let nearest = prompts.min_by_key(|event| apart(event))?;
        (apart(nearest) <= BELONGS_WITHIN).then_some(nearest.id)
    }

    pub fn point_kept(&self, session: SessionId, id: &str) -> Option<&Checkpoint> {
        let points = &self.backs.known.get(&session)?.points;
        points.iter().find(|point| point.id == id)
    }

    pub fn how_the_return_stands(&self, session: SessionId) -> Option<&BackStands> {
        self.backs.stands.get(&session)
    }

    pub fn somebody_works_beside(&self, session: SessionId) -> bool {
        let Some(own) = self.state.session(session) else {
            return false;
        };
        let mut sessions = self.state.sessions().iter();
        sessions.any(|other| {
            other.project_root == own.project_root && other.agent_status == AgentStatus::Working
        })
    }

    pub(super) fn points_before_messages(&self, session: SessionId) -> usize {
        let known = self.backs.known.get(&session);
        let points = known.into_iter().flat_map(|known| &known.points);
        points
            .filter(|point| point.moment == Moment::Before)
            .count()
    }

    pub(super) fn shares_its_folder(&self, session: SessionId) -> bool {
        let Some(own) = self.state.session(session) else {
            return false;
        };
        let mut sessions = self.state.sessions().iter();
        sessions.any(|other| {
            other.id != session
                && other.project_root == own.project_root
                && other.updated_at > own.created_at
        })
    }

    pub fn messages_to_go_back_to(&self, session: SessionId) -> Vec<(Checkpoint, String)> {
        let items = self
            .state
            .timeline(session)
            .map(|timeline| timeline.items());
        let prompts = items.into_iter().flatten().filter_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event),
            _ => None,
        });
        let found = prompts.rev().filter_map(|event| {
            let point = self.point_before(event).ok()?;
            Some((point.clone(), event.summary.clone()))
        });
        found.collect()
    }

    pub(super) fn learn_the_points(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let is_staged = !self.backs.staged.is_empty();
        let Some(known) = self.state.session(session).filter(|_| !is_staged) else {
            return;
        };
        let folder = known.project_root.clone();
        let before = self.backs.ids_of(session);
        let read =
            cx.background_spawn(
                async move { Checkpoints::of(&folder, &session.to_string())?.list() },
            );
        cx.spawn(async move |this, cx| {
            let known = match read.await {
                Ok(points) => Known {
                    points,
                    has_no_git: false,
                },
                Err(GitError::NotARepository(_)) => Known {
                    points: Vec::new(),
                    has_no_git: true,
                },
                Err(error) => {
                    tracing::warn!(kind = %error.in_short(), "the points to go back to were not read");
                    return;
                }
            };
            this.update(cx, |this, cx| {
                this.backs.learns(session, known, &before);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn stages_the_points(&mut self, session: SessionId, all: &[(Checkpoint, Foreseen)]) {
        let staged = all
            .iter()
            .map(|(point, seen)| (point.id.clone(), seen.clone()));
        self.backs.staged = staged.collect();
        let known = Known {
            points: all.iter().map(|(point, _)| point.clone()).collect(),
            has_no_git: false,
        };
        self.backs.known.insert(session, known);
    }

    pub(super) fn hear_the_points(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        for message in batch {
            if let BusRecv::Event(BusEvent::Checkpoint(session, news)) = message {
                self.hear_a_point(*session, news, cx);
            }
        }
    }

    fn hear_a_point(&mut self, session: SessionId, news: &CheckpointNews, cx: &mut Context<Self>) {
        match news {
            CheckpointNews::Taken(point) => {
                self.backs.stands.remove(&session);
                let known = self.backs.known.entry(session).or_default();
                known.points.push(point.clone());
            }
            CheckpointNews::NotTaken { .. } => {}
            CheckpointNews::WentBack(went) => {
                let known = self.backs.known.get(&session);
                let mut points = known.into_iter().flat_map(|known| &known.points);
                let to = points.find(|point| point.id == went.to);
                let to = to.map_or(went.saved.taken_at, |point| point.taken_at);
                let went = Arc::new(went.clone());
                let stands = BackStands::Went {
                    to,
                    went,
                    was_not_compared: false,
                };
                self.backs.stands.insert(session, stands);
                self.learn_the_points(session, cx);
                self.follow_git(&[], cx);
            }
            CheckpointNews::Refused { reason } => {
                self.backs.stands.remove(&session);
                let key = format!("back-{session}");
                self.report(
                    Trouble::new(key, say::back::did_not_go(), reason.clone()),
                    cx,
                );
            }
        }
        cx.notify();
    }

    pub fn foresees(
        &self,
        session: SessionId,
        point: &str,
        cx: &Context<Self>,
    ) -> Task<Result<Foreseen, GitError>> {
        if let Some(staged) = self.backs.staged.get(point) {
            return Task::ready(Ok(staged.clone()));
        }
        let known = self.state.session(session);
        let folder = known.map(|known| known.project_root.clone());
        let point = point.to_owned();
        cx.background_spawn(async move {
            let folder = folder.ok_or_else(|| GitError::InvalidName(point.clone()))?;
            Checkpoints::of(&folder, &session.to_string())?.foresee(&point)
        })
    }

    pub fn goes_back(&mut self, wanted: GoBack, cx: &mut Context<Self>) {
        let Some(bus) = &self.bus else {
            return;
        };
        self.backs
            .stands
            .insert(wanted.session_id, BackStands::Goes);
        bus.go_back(wanted);
        cx.notify();
    }

    pub fn undoes_the_return(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(BackStands::Went { went, .. }) = self.how_the_return_stands(session) else {
            return;
        };
        let saved = went.saved.id.clone();
        let foreseen = self.foresees(session, &saved, cx);
        cx.spawn(async move |this, cx| {
            let foreseen = foreseen.await;
            this.update(cx, |this, cx| match foreseen {
                Ok(foreseen) => {
                    let mine = foreseen.mine.into_iter().map(|mine| mine.path);
                    let wanted = GoBack {
                        session_id: session,
                        checkpoint: saved,
                        seen: Some(foreseen.seen),
                        leave: mine.collect(),
                    };
                    this.goes_back(wanted, cx);
                }
                Err(error) => {
                    tracing::warn!(kind = %error.in_short(), "a return is not undone, its files were not compared");
                    this.undo_was_not_compared(session, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn undo_was_not_compared(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let stands = self.backs.stands.get_mut(&session);
        if let Some(BackStands::Went {
            was_not_compared, ..
        }) = stands
        {
            *was_not_compared = true;
            cx.notify();
        }
    }

    pub fn deeds_since(&self, session: SessionId, since: DateTime<Utc>) -> Vec<&'static str> {
        let items = self
            .state
            .timeline(session)
            .map(|timeline| timeline.items());
        let rows = items.into_iter().flatten().filter_map(|item| match item {
            TimelineItem::Row(row) => Some(row.events()),
            _ => None,
        });
        let commands = rows
            .flatten()
            .filter(|event| event.started_at >= since)
            .filter_map(|event| match &event.payload {
                TracePayload::Command { command, .. } => Some(command),
                _ => None,
            });
        let mut deeds = Vec::new();
        for command in commands {
            for deed in wish::of(command).acts().iter().filter_map(deed_of) {
                if !deeds.contains(&deed) {
                    deeds.push(deed);
                }
            }
        }
        deeds
    }
}

fn deed_of(act: &Act) -> Option<&'static str> {
    Some(match act {
        Act::Commit | Act::RewriteCommits => say::back::made_a_commit(),
        Act::BringChanges
        | Act::SwitchBranch
        | Act::CreateBranch
        | Act::DeleteBranch
        | Act::ReplaceBranch
        | Act::Tag
        | Act::DeleteTag => say::back::changed_branches(),
        Act::Push | Act::OverwriteBranch | Act::DeleteOnServer => say::back::sent_commits(),
        Act::AddPackage
        | Act::AddPackages(_)
        | Act::InstallDependencies
        | Act::RemovePackage
        | Act::UpdatePackages => say::back::changed_packages(),
        Act::StartContainers | Act::DeleteContainers => say::back::changed_containers(),
        Act::ChangeData | Act::DeleteData | Act::ChangeDatabase => say::back::changed_a_database(),
        Act::Publish => say::back::published(),
        Act::Deploy
        | Act::DeleteOnAServer
        | Act::AnotherComputer
        | Act::OpenPullRequest
        | Act::MergePullRequest
        | Act::ChangeGithub => say::back::changed_a_server(),
        Act::SendData => say::back::sent_data(),
        Act::InstallProgram | Act::RemoveProgram | Act::ChangeMac => say::back::changed_the_mac(),
        _ => return None,
    })
}
