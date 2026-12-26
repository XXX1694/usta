use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use super::{Course, Folder, Kept, LIES_FOR, VariantProof, VariantsDraft};
use crate::forecast::Forecast;
use crate::ids::{ProjectId, QueueTaskId, SessionId, VariantGroupId};
use crate::model::{Effort, ModelChoice};
use crate::queue::{QueuedTask, TaskCheck};

const LETTERS_OF_A_COMMIT: usize = 7;
const NOT_SOONER_THAN: TimeDelta = TimeDelta::days(1);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Begins {
    #[default]
    Now,
    InLine,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupState {
    #[default]
    Running,
    Ready,
    Chosen,
    None,
    Gone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", content = "of", rename_all = "snake_case")]
pub enum GroupHeld {
    NoCopies { needed: usize, free: usize },
    NoSpace { needed: u64, free: u64 },
    Copy(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhatIsJudged {
    Checks,
    Picture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Judging {
    pub no: u8,
    pub what: WhatIsJudged,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Variant {
    pub no: u8,
    pub task: QueueTaskId,
    pub session: SessionId,
    pub model: ModelChoice,
    pub effort: Effort,
    #[serde(default)]
    pub hint: String,
    pub course: Course,
    #[serde(default)]
    pub proof: VariantProof,
    #[serde(default)]
    pub kept: Option<Kept>,
    #[serde(default)]
    pub folder: Folder,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariantGroup {
    pub id: VariantGroupId,
    pub project_id: ProjectId,
    pub text: String,
    pub base: String,
    #[serde(default)]
    pub base_name: Option<String>,
    #[serde(default)]
    pub check: TaskCheck,
    #[serde(default)]
    pub begins: Begins,
    #[serde(default)]
    pub state: GroupState,
    #[serde(default)]
    pub has_copies: bool,
    #[serde(default)]
    pub held: Option<GroupHeld>,
    #[serde(default)]
    pub judging: Option<Judging>,
    #[serde(default)]
    pub is_judged: bool,
    #[serde(default)]
    pub chosen: Option<u8>,
    #[serde(default)]
    pub chosen_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub keep_until: Option<DateTime<Utc>>,
    pub made_at: DateTime<Utc>,
    #[serde(default)]
    pub expects: Option<Forecast>,
    #[serde(default)]
    pub came_to: Option<u8>,
    pub variants: Vec<Variant>,
}

impl VariantGroup {
    pub fn of(
        id: VariantGroupId,
        draft: &VariantsDraft,
        (base, base_name): (String, Option<String>),
        first_position: u32,
        at: DateTime<Utc>,
    ) -> (Self, Vec<QueuedTask>) {
        let mut tasks = Vec::with_capacity(draft.each.len());
        let mut variants = Vec::with_capacity(draft.each.len());
        for ((no, position), each) in (1..).zip(first_position..).zip(&draft.each) {
            let task = QueuedTask::new(draft.task_of(each), position, at);
            variants.push(Variant {
                no,
                task: task.id,
                session: SessionId::new(),
                model: each.model,
                effort: each.effort,
                hint: each.hint.trim().to_owned(),
                course: Course::begins(at),
                proof: VariantProof::default(),
                kept: None,
                folder: Folder::Here,
            });
            tasks.push(task);
        }
        let group = Self {
            id,
            project_id: draft.project_id,
            text: draft.text.clone(),
            base,
            base_name,
            check: draft.check.clone(),
            begins: draft.begins,
            state: GroupState::Running,
            has_copies: false,
            held: None,
            judging: None,
            is_judged: false,
            chosen: None,
            chosen_at: None,
            keep_until: None,
            made_at: at,
            expects: draft.expects.clone(),
            came_to: None,
            variants,
        };
        (group, tasks)
    }

    pub fn variant(&self, no: u8) -> Option<&Variant> {
        self.variants.iter().find(|variant| variant.no == no)
    }

    pub fn variant_mut(&mut self, no: u8) -> Option<&mut Variant> {
        self.variants.iter_mut().find(|variant| variant.no == no)
    }

    pub fn of_task(&self, task: QueueTaskId) -> Option<&Variant> {
        self.variants.iter().find(|variant| variant.task == task)
    }

    pub fn of_session(&self, session: SessionId) -> Option<&Variant> {
        let mut variants = self.variants.iter();
        variants.find(|variant| variant.session == session)
    }

    pub fn is_over(&self) -> bool {
        let mut variants = self.variants.iter();
        variants.all(|variant| variant.course.step.is_over())
    }

    pub fn is_decided(&self) -> bool {
        matches!(
            self.state,
            GroupState::Chosen | GroupState::None | GroupState::Gone
        )
    }

    pub fn others(&self) -> impl Iterator<Item = &Variant> {
        let chosen = self.chosen;
        let variants = self.variants.iter();
        variants.filter(move |variant| Some(variant.no) != chosen)
    }

    pub fn short_base(&self) -> &str {
        let end = self.base.char_indices().nth(LETTERS_OF_A_COMMIT);
        &self.base[..end.map_or(self.base.len(), |(at, _)| at)]
    }

    pub fn holds_the_copy_of(&self, variant: &Variant) -> bool {
        match variant.folder {
            Folder::Gone(_) | Folder::WithThePerson => false,
            Folder::Here | Folder::Stays(_) | Folder::ComesBack(_) | Folder::NotBack(_) => {
                !self.is_decided() || Some(variant.no) != self.chosen
            }
        }
    }

    pub fn holds(&self) -> impl Iterator<Item = SessionId> {
        let held = self.variants.iter();
        let held = held.filter(|variant| self.holds_the_copy_of(variant));
        held.map(|variant| variant.session)
    }

    pub fn takes(&mut self, no: Option<u8>, at: DateTime<Utc>) -> bool {
        let is_known = no.is_none_or(|no| {
            let variant = self.variant(no);
            variant.is_some_and(|variant| variant.course.step.is_over())
        });
        if !is_known
            || self.state == GroupState::Gone && no.is_none_or(|no| self.chosen == Some(no))
        {
            return false;
        }
        self.state = match no {
            Some(_) => GroupState::Chosen,
            None => GroupState::None,
        };
        (self.chosen, self.chosen_at, self.judging) = (no, Some(at), None);
        let soonest = at + NOT_SOONER_THAN;
        self.keep_until = Some(
            self.keep_until
                .map_or(at + LIES_FOR, |day| day.max(soonest)),
        );
        for kept in self.variants.iter_mut().filter_map(|it| it.kept.as_mut()) {
            kept.leaves_at = kept.leaves_at.max(soonest);
        }
        true
    }

    pub fn thinks_again(&mut self) -> bool {
        let is_open = |variant: &Variant| !variant.folder.is_gone();
        let may = matches!(self.state, GroupState::Chosen | GroupState::None)
            && self.variants.iter().filter(|it| is_open(it)).count() > 1;
        if may {
            self.state = GroupState::Ready;
            (self.chosen, self.chosen_at) = (None, None);
        }
        may
    }
}
