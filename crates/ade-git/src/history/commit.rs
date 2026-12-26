use std::fmt;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, Utc};

use crate::error::GitError;
use crate::repo;

const SHORT: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommitId(pub(super) gix::ObjectId);

impl CommitId {
    pub fn head_of(folder: &Path) -> Result<Option<Self>, GitError> {
        let repo = repo::open(folder)?;
        let head = repo.head()?.id().map(|id| Self(id.detach()));
        Ok(head)
    }

    pub fn parse(hex: &str) -> Option<Self> {
        gix::ObjectId::from_hex(hex.as_bytes()).ok().map(Self)
    }

    pub fn numbered(number: u32) -> Self {
        let mut bytes = [0u8; 20];
        let mixed = number.wrapping_mul(0x9e37_79b9).to_be_bytes();
        bytes[..4].copy_from_slice(&mixed);
        bytes[16..].copy_from_slice(&number.to_be_bytes());
        Self(gix::ObjectId::from(bytes))
    }

    pub fn short(&self) -> String {
        self.0.to_hex_with_len(SHORT).to_string()
    }
}

impl fmt::Display for CommitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.to_hex())
    }
}

impl fmt::Debug for CommitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.short())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub id: CommitId,
    pub parents: Box<[CommitId]>,
    pub subject: Box<str>,
    pub author: Arc<str>,
    pub seconds: i64,
}

impl Commit {
    pub fn at(&self) -> DateTime<Utc> {
        DateTime::from_timestamp(self.seconds, 0).unwrap_or_default()
    }

    pub fn is_merge(&self) -> bool {
        self.parents.len() > 1
    }
}
