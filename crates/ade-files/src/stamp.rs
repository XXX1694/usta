use std::fs::Metadata;
use std::os::unix::fs::MetadataExt as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

pub(crate) type Sum = [u8; 32];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stamp {
    sum: Sum,
    mode: u32,
    seen: Option<Seen>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Seen {
    device: u64,
    inode: u64,
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl Seen {
    pub(crate) fn of(known: &Metadata) -> Self {
        Self {
            device: known.dev(),
            inode: known.ino(),
            size: known.size(),
            modified: (known.mtime(), known.mtime_nsec()),
            changed: (known.ctime(), known.ctime_nsec()),
        }
    }

    pub(crate) fn same_writing(&self, other: &Self) -> bool {
        (self.inode, self.size, self.modified) == (other.inode, other.size, other.modified)
    }
}

impl Stamp {
    pub(crate) fn new(bytes: &[u8], mode: u32, seen: Option<Seen>) -> Self {
        Self {
            sum: sum(bytes),
            mode,
            seen,
        }
    }

    pub fn same_text(&self, other: &Self) -> bool {
        self.sum == other.sum
    }

    pub(crate) fn sum(&self) -> &Sum {
        &self.sum
    }

    pub(crate) fn seen(&self) -> Option<Seen> {
        self.seen
    }

    pub(crate) fn mode(&self) -> u32 {
        self.mode
    }

    pub(crate) fn is_untouched(&self, known: &Metadata) -> bool {
        self.seen == Some(Seen::of(known))
    }
}

pub(crate) fn sum(bytes: &[u8]) -> Sum {
    Sha256::digest(bytes).into()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
