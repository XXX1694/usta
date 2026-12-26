use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::Installer;
use ade_core::{SessionId, time};
use ade_git::{CommitId, GitError, Holders, Lent, Pool, Ports, Slot};
use ade_services::{Given, Work};
use chrono::Local;

use crate::bases::OwnBases;

const BRANCH_OF_A_DAY: &str = "task/%b-%d";
const LETTERS_OF_A_SESSION: usize = 4;
pub const HOOK_SETTINGS: &str = ".claude/settings.local.json";

#[derive(Clone)]
pub struct Yard {
    pub root: PathBuf,
    pub home: PathBuf,
    pub limit: u8,
    pub hooks: Option<Installer>,
    pub ports: Option<Arc<dyn Ports>>,
    pub bases: Option<OwnBases>,
}

pub struct Equipped {
    pub slot: Slot,
    pub port: Option<Lent>,
    pub base: Given,
    pub without_hooks: Option<String>,
}

pub(crate) fn knows_the_trusted_folders(data: &Path) {
    ade_git::keep_trust_in(data);
}

pub fn base_of(root: &Path) -> Result<String, GitError> {
    if let Some(base) = ade_git::default_branch(root)? {
        return Ok(base);
    }
    ade_git::snapshot(root)?.branch.ok_or(GitError::Detached)
}

pub fn branch_of_a_session(session: SessionId) -> String {
    let today = time::now().with_timezone(&Local).format(BRANCH_OF_A_DAY);
    let own = session.as_uuid().simple().to_string();
    let letters = &own[own.len() - LETTERS_OF_A_SESSION..];
    format!("{today}-{letters}").to_lowercase()
}

impl Yard {
    pub fn pool(&self) -> Result<Option<Pool>, GitError> {
        Pool::find(&self.root, &self.home, self.limit)
    }

    pub fn takes_its_hooks_from(&self, worktree: &Path) {
        let taken = self.hooks.as_ref().map(|hooks| hooks.remove(worktree));
        if let Some(Err(error)) = taken {
            tracing::warn!(%error, "Claude Code hooks were not removed from an unused worktree");
        }
    }

    fn port_of(&self, worktree: &Path) -> Option<Lent> {
        let lent = ade_git::port_of(self.ports.as_deref()?, worktree);
        lent.unwrap_or_else(|error| {
            tracing::warn!(%error, "the worktree got no port");
            None
        })
    }

    pub fn frees_the_ports(&self) {
        let freed = self.ports.as_deref().map(ade_git::free_ports_of_the_gone);
        if let Some(Err(error)) = freed {
            tracing::warn!(%error, "the ports of removed worktrees were not freed");
        }
    }

    fn gives_a_base(&self, slot: &Slot, holder: &str, after: Option<&str>) -> Given {
        let work = Work {
            holder,
            after,
            branch: slot.branch.as_deref(),
        };
        let bases = self.bases.as_ref();
        let given = bases.map(|bases| bases.gives(&self.root, &slot.path, work));
        given.unwrap_or_default()
    }

    pub fn names_the_given_bases(&self) -> Vec<String> {
        match self.pool() {
            Ok(Some(pool)) => OwnBases::given_in(&self.root, pool.folder()),
            _ => Vec::new(),
        }
    }

    pub fn takes_the_bases_back(&self) {
        if let (Some(bases), Ok(Some(pool))) = (&self.bases, self.pool()) {
            bases.takes_back_from_the_gone(&self.root, pool.folder());
        }
    }

    fn equips(&self, slot: Slot, holder: &str, after: Option<&str>) -> Result<Equipped, GitError> {
        let without_hooks = self.hooks.as_ref().and_then(|hooks| {
            let failed = hooks.install(&slot.path).err().map(|error| {
                tracing::warn!(%error, slot = %slot.path.display(), "Claude Code hooks were not installed in the worktree");
                error.to_string()
            });
            if let Err(error) = ade_git::exclude(&slot.path, HOOK_SETTINGS) {
                tracing::warn!(kind = %error.in_short(), "the hook settings are not excluded from git in the worktree");
            }
            failed
        });
        let base = self.gives_a_base(&slot, holder, after);
        if let Some(error) = base.not_written() {
            return Err(error.into());
        }
        Ok(Equipped {
            port: self.port_of(&slot.path),
            base,
            slot,
            without_hooks,
        })
    }

    pub fn prepares(
        &self,
        session: SessionId,
        (written, from): (&str, Option<CommitId>),
        in_use: &Holders,
    ) -> Result<Equipped, GitError> {
        let pool = Pool::new(&self.root, &self.home, self.limit)?;
        pool.settle(in_use)?;
        let base = base_of(&self.root)?;
        let seed = ade_git::ignored_directories(&self.root)?;
        let holder = session.to_string();
        let taken = match written.is_empty() {
            true => {
                let wanted = branch_of_a_session(session);
                pool.acquire_new(&holder, &wanted, (&base, from), &seed)
            }
            false => pool.acquire_from(&holder, written, (&base, from), &seed),
        };
        match taken {
            Ok(slot) => self.equips(slot, &holder, None),
            Err(GitError::PoolFull) if pool.hides_edits_of_nobody_here(in_use)? => {
                Err(GitError::PoolKeeps)
            }
            Err(refused) => Err(refused),
        }
    }

    pub fn reclaims(
        &self,
        index: u8,
        (holder, before): (&str, &[String]),
        branch: &str,
    ) -> Result<Equipped, GitError> {
        let pool = self.pool()?.ok_or(GitError::NoSuchSlot(index))?;
        let slot = match pool.hands_over(index, before, holder)? {
            Some(slot) => slot,
            None => pool.reacquire(index, holder, branch, &base_of(&self.root)?)?,
        };
        self.equips(slot, holder, before.first().map(String::as_str))
    }
}
