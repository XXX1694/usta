use std::sync::Arc;

use ade_core::variants::LEAST_SPACE;
use ade_core::{GroupHeld, SessionId, VariantGroupId, time};
use ade_git::{CommitId, GitError, Holders, Pool, Wanted};
use chrono::TimeDelta;
use tokio::task::spawn_blocking;

use super::News;
use crate::copies::{Yard, branch_named_by, branch_of_a_session};
use crate::queue::drive::Drive;
use crate::queue::{Room, Word};

const ASKS_AGAIN_AFTER: TimeDelta = TimeDelta::seconds(60);

struct Wants {
    yard: Yard,
    base: String,
    task: String,
    sessions: Vec<SessionId>,
    in_use: Holders,
    room: Room,
}

fn told(error: GitError) -> GroupHeld {
    match error {
        GitError::TooFewSlots { needed, free } => GroupHeld::NoCopies { needed, free },
        other => GroupHeld::Copy(other.to_string()),
    }
}

impl Wants {
    fn have_room(&self, pool: &Pool) -> Result<(), GroupHeld> {
        let mut missing = 0;
        for session in &self.sessions {
            let copy = pool.copy_of(&session.to_string()).map_err(told)?;
            missing += u64::from(copy.is_none());
        }
        let weight = pool.weight_of_a_copy().map_err(told)?;
        let needed = LEAST_SPACE.saturating_add(weight.saturating_mul(missing));
        match (self.room)(pool.home()) {
            Some(free) if missing > 0 && free < needed => Err(GroupHeld::NoSpace { needed, free }),
            _ => Ok(()),
        }
    }

    fn are_taken(&self) -> Result<(), GroupHeld> {
        let Yard {
            root, home, limit, ..
        } = &self.yard;
        let pool = Pool::new(root, home, *limit).map_err(told)?;
        pool.settle(&self.in_use).map_err(told)?;
        self.have_room(&pool)?;
        let start = CommitId::parse(&self.base);
        let start = start.ok_or_else(|| GroupHeld::Copy(self.base.clone()))?;
        let seed = ade_git::ignored_directories(root).map_err(told)?;
        let mut wanted = Vec::with_capacity(self.sessions.len());
        let named = branch_named_by(&self.task);
        for (at, session) in self.sessions.iter().enumerate() {
            let own = || branch_of_a_session(*session);
            let of_the_task = named.as_ref().map(|name| format!("{name}-{}", at + 1));
            let branch = ade_git::free_branch(root, &of_the_task.unwrap_or_else(own));
            wanted.push(Wanted {
                holder: session.to_string(),
                branch: branch.map_err(told)?,
            });
        }
        let taken = pool.acquire_together(&wanted, &start, &seed);
        taken.map(drop).map_err(told)
    }
}

impl Drive {
    pub(in crate::queue) fn takes_the_copies(&mut self, id: VariantGroupId) {
        let now = time::now();
        let waits = self.variants.again_at.get(&id).is_some_and(|at| *at > now);
        if waits || self.variants.taking.contains(&id) {
            return;
        }
        let Some(group) = self.variants.group(id) else {
            return;
        };
        let Some(yard) = self.yard(group.project_id) else {
            return;
        };
        let wants = Wants {
            yard,
            base: group.base.clone(),
            task: group.text.clone(),
            sessions: group.variants.iter().map(|it| it.session).collect(),
            in_use: Holders::now(self.in_use()),
            room: Arc::clone(&self.grounds.room),
        };
        self.variants.taking.insert(id);
        let own = self.own.clone();
        tokio::spawn(async move {
            let taken = spawn_blocking(move || wants.are_taken()).await;
            let taken = taken.unwrap_or_else(|error| Err(GroupHeld::Copy(error.to_string())));
            let _ = own.send(Word::Variants(News::Copies(id, taken)));
        });
    }

    pub(super) fn has_copies(&mut self, id: VariantGroupId, taken: Result<(), GroupHeld>) {
        self.variants.taking.remove(&id);
        self.variants.again_at.remove(&id);
        if taken.is_err() {
            let again = time::now() + ASKS_AGAIN_AFTER;
            self.variants.again_at.insert(id, again);
        }
        let is_known = self.variants.group(id).map(|group| group.held.as_ref());
        if is_known == Some(taken.as_ref().err()) && taken.is_err() {
            return;
        }
        self.variants.changes(id, |group| {
            group.has_copies = taken.is_ok();
            group.held = taken.err();
        });
    }
}
