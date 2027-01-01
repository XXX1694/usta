use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::Store;
use crate::error::StoreError;
use crate::forge::{Followed, IssueLink};
use crate::ids::{ProjectId, SessionId};
use crate::rested::rested;
use crate::session::TaskSession;
use crate::time;
use crate::unsent::Unsent;
use crate::week::WeekAsk;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StoreAsk {
    Commit {
        session: SessionId,
        hash: String,
    },
    Marks {
        session: Box<TaskSession>,
    },
    Delete {
        session: SessionId,
    },
    Unsent {
        session: SessionId,
        words: Unsent,
    },
    Rehouse {
        project: ProjectId,
        old: PathBuf,
        new: PathBuf,
        stay: Vec<SessionId>,
    },
    ChangeOver {
        file: PathBuf,
    },
    Fork {
        from: SessionId,
        until: Option<DateTime<Utc>>,
        fork: Box<TaskSession>,
    },
    LendPort {
        copy: PathBuf,
        first: u16,
    },
    FreePort {
        copy: PathBuf,
    },
    Pr {
        session: SessionId,
        followed: Option<Box<Followed>>,
    },
    Issue {
        session: SessionId,
        link: Box<IssueLink>,
    },
    Week {
        ask: WeekAsk,
    },
    Flush,
}

impl StoreAsk {
    pub fn is_lost_on_an_earlier_host(&self) -> bool {
        matches!(self, StoreAsk::Week { .. })
    }
}

impl Store {
    pub fn does(&self, ask: &StoreAsk) -> Result<(), StoreError> {
        match ask {
            StoreAsk::Commit { session, hash } => self.keep_commit(*session, hash),
            StoreAsk::Marks { session } => self.keep_marks(session),
            StoreAsk::Delete { session } => self.delete_session(*session),
            StoreAsk::Unsent { session, words } => self.keep_unsent(*session, words),
            StoreAsk::Rehouse {
                project,
                old,
                new,
                stay,
            } => self.rehouse_sessions(*project, old, new, stay).map(drop),
            StoreAsk::Fork { from, until, fork } => self.fork_session(*from, *until, fork),
            StoreAsk::LendPort { copy, first } => self.lend_port(copy, *first).map(drop),
            StoreAsk::FreePort { copy } => self.free_port_of(copy),
            StoreAsk::Pr { session, followed } => match followed {
                Some(followed) => self.keep_pr(*session, followed),
                None => self.forget_pr(*session),
            },
            StoreAsk::Issue { session, link } => self.keep_issue(*session, link),
            StoreAsk::Week { ask } => self.keeps_of_the_week(ask),
            StoreAsk::Flush => Ok(()),
            StoreAsk::ChangeOver { file } => self.change_over(file, time::now()).map(drop),
        }
    }

    pub fn living_sessions(&self) -> Result<Vec<TaskSession>, StoreError> {
        let living = "WHERE agent_status NOT IN ('done', 'failed') OR gate_status = 'running'";
        self.query_sessions(living, rusqlite::params![])
    }

    pub fn put_the_living_to_rest(&self) -> Result<usize, StoreError> {
        let living = self.living_sessions()?;
        for session in &living {
            self.upsert_session(&rested(session.clone()))?;
        }
        Ok(living.len())
    }
}
