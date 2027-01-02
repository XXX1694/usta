use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::readiness::{Account, Method};
use ade_core::forecast::{Forecast, Ground, PlanStep, Prices};
use ade_core::variants::LEAST_SPACE;
use ade_core::week::Opened;
use ade_core::{
    DraftRefused, ModelChoice, PlanSeen, ProjectId, QueueAsk, QueueDo, SessionId, Store, Variant,
    VariantGroup, VariantGroupId, VariantsDo, VariantsDraft, time,
};
use ade_git::{CommitId, FileDiff, GitError, Pool};
use gpui_kit::{AppContext as _, Context, Task};

use super::ways::goes_on_again;
use super::{CenterView, Cockpit};
use crate::week;

const COPIES: u8 = 12;

#[derive(Clone, Debug, Default)]
pub struct Before {
    pub has_a_commit: bool,
    pub not_committed: usize,
    pub free_copies: usize,
    pub free_space: Option<u64>,
    pub weight: u64,
    prices: HashMap<ModelChoice, Prices>,
    steps: Vec<PlanStep>,
    seen: Vec<PlanSeen>,
    reserve: u8,
    pub pays_by_key: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lacks {
    Copies { needed: usize, free: usize },
    Space { needed: u64, free: u64 },
}

impl Before {
    fn of(root: &std::path::Path, home: Option<PathBuf>) -> Result<Self, GitError> {
        let Some(stand) = ade_git::head_now(root)? else {
            return Ok(Self::default());
        };
        let mut before = Self {
            has_a_commit: true,
            not_committed: stand.not_committed,
            free_copies: usize::from(COPIES),
            ..Self::default()
        };
        let Some(home) = home else {
            return Ok(before);
        };
        before.free_space = ade_core::disk::free_space(&home);
        if let Some(pool) = Pool::find(root, &home, COPIES)? {
            if let Some(start) = CommitId::parse(&stand.commit) {
                before.free_copies = pool.free_for(&start)?;
            }
            before.weight = pool.weight_of_a_copy()?;
        }
        Ok(before)
    }

    fn knows(&mut self, store: &Store, project: ProjectId) {
        let now = time::now();
        self.prices = store.prices(project, now).unwrap_or_default();
        self.steps = store.plan_steps().unwrap_or_default();
        self.seen = store.plan_seen().unwrap_or_default();
        self.reserve = store.queue_rules().unwrap_or_default().reserve;
    }

    pub fn forecast(&self, models: &[ModelChoice]) -> Forecast {
        let ground = Ground {
            prices: &self.prices,
            steps: &self.steps,
            seen: &self.seen,
            pays_by_key: self.pays_by_key,
            reserve: self.reserve,
            now: time::now(),
        };
        Forecast::of(models, &ground)
    }

    pub fn lacks(&self, copies: usize) -> Option<Lacks> {
        if self.free_copies < copies {
            return Some(Lacks::Copies {
                needed: copies,
                free: self.free_copies,
            });
        }
        let many = u64::try_from(copies).unwrap_or(u64::MAX);
        let needed = LEAST_SPACE.saturating_add(self.weight.saturating_mul(many));
        let free = self.free_space.filter(|free| *free < needed)?;
        Some(Lacks::Space { needed, free })
    }

    #[cfg(test)]
    pub fn with(free_copies: usize, free_space: u64) -> Self {
        Self {
            has_a_commit: true,
            free_copies,
            free_space: Some(free_space),
            ..Self::default()
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Tried {
    awaits: Option<VariantGroupId>,
    leads_to_copies: Option<ProjectId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoDiff {
    FolderGone(u8),
    NoWorktree(u8),
    Unread,
}

impl Cockpit {
    pub fn asks_to_try(
        &mut self,
        draft: VariantsDraft,
        opens: bool,
        cx: &Context<Self>,
    ) -> Task<Option<Result<(), DraftRefused>>> {
        let ask = QueueAsk::new(QueueDo::Variants(VariantsDo::Add(Box::new(draft))));
        self.tried.awaits = opens.then(|| VariantGroupId::from_uuid(ask.request));
        self.asks_the_queue_as(ask, cx)
    }

    pub(super) fn may_open_what_was_tried(&mut self, cx: &mut Context<Self>) {
        let ways = self.state.ways();
        let come = self.tried.awaits.filter(|id| ways.group(*id).is_some());
        if let Some(group) = come {
            self.tried.awaits = None;
            self.open_variants(group, cx);
        }
    }

    pub fn open_copies_of(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.tried.leads_to_copies = Some(project);
        self.open_project(project, cx);
    }

    pub(crate) fn leads_to_copies(&mut self, project: ProjectId) -> bool {
        let leads = self.tried.leads_to_copies.take_if(|to| *to == project);
        leads.is_some()
    }

    pub fn looks_before_variants(
        &self,
        project: ProjectId,
        cx: &Context<Self>,
    ) -> Task<Option<Before>> {
        let root = self.state.project(project).map(|it| it.root.clone());
        let Some(root) = root else {
            return Task::ready(None);
        };
        let (home, store) = (self.worktrees_home(), self.store.clone());
        let pays_by_key = matches!(
            self.readiness().account,
            Account::SignedIn(Method::ApiKey | Method::Cloud(_) | Method::Gateway)
        );
        cx.background_spawn(async move {
            let mut before = Before::of(&root, home).ok()?;
            before.pays_by_key = pays_by_key;
            if let Some(store) = store {
                before.knows(&store, project);
            }
            Some(before)
        })
    }

    pub fn open_variants(&mut self, group: VariantGroupId, cx: &mut Context<Self>) {
        if self.state.ways().group(group).is_none() {
            return;
        }
        self.turn_from_commit();
        if self.view != CenterView::Variants(group) {
            week::opened(Opened::Variants, self.pen(), cx);
        }
        self.view = CenterView::Variants(group);
        cx.notify();
    }

    pub fn latest_variants(&self) -> Option<VariantGroupId> {
        let of_the_session = || self.state.ways().of_session(self.shown_session()?);
        let last = self.state.ways().groups().last();
        of_the_session().or(last).map(|group| group.id)
    }

    pub fn has_variants(&self) -> bool {
        self.latest_variants().is_some()
    }

    pub fn tells_the_variants(&mut self, wants: VariantsDo, cx: &mut Context<Self>) {
        self.tells_the_queue(QueueDo::Variants(wants), cx);
    }

    fn folder_of_variant(&self, group: &VariantGroup, no: u8) -> Option<PathBuf> {
        let session = self.state.session(group.variant(no)?.session)?;
        session.slot.map(|_| session.project_root.clone())
    }

    pub fn diff_of_variants(
        &self,
        group: &Arc<VariantGroup>,
        (one, other): (u8, u8),
        cx: &Context<Self>,
    ) -> Task<Result<Vec<FileDiff>, NoDiff>> {
        let has_gone = |no| group.variant(no).is_some_and(|own| own.folder.is_gone());
        let none_of = |no| match has_gone(no) {
            true => NoDiff::FolderGone(no),
            false => NoDiff::NoWorktree(no),
        };
        let folders = [one, other].map(|no| self.folder_of_variant(group, no).ok_or(none_of(no)));
        let folders = match folders {
            [Ok(first), Ok(second)] => [(one, first), (other, second)],
            [Err(none), _] | [_, Err(none)] => return Task::ready(Err(none)),
        };
        let base = group.base.clone();
        cx.background_spawn(async move {
            if let Some((no, _)) = folders.iter().find(|(_, folder)| !folder.is_dir()) {
                return Err(NoDiff::FolderGone(*no));
            }
            let [(_, first), (_, second)] = folders;
            ade_git::between(&first, &second, &base).map_err(|error| {
                tracing::warn!(kind = %error.in_short(), "the difference of two variants was not read");
                NoDiff::Unread
            })
        })
    }

    pub fn goes_on_again(&self, variant: &Variant) -> bool {
        let session = self.state.session(variant.session);
        session.is_some_and(|session| goes_on_again(variant, session))
    }

    pub fn is_of_open_variants(&self, session: SessionId) -> bool {
        self.state.ways().open_one(session).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_lacking_is_told_with_its_numbers() {
        let much = LEAST_SPACE * 2;
        assert_eq!(Before::with(3, much).lacks(3), None);
        let few = Lacks::Copies { needed: 3, free: 2 };
        assert_eq!(Before::with(2, much).lacks(3), Some(few));
        let mut tight = Before::with(12, LEAST_SPACE + 2);
        tight.weight = 1;
        assert_eq!(tight.lacks(2), None);
        let space = Lacks::Space {
            needed: LEAST_SPACE + 3,
            free: LEAST_SPACE + 2,
        };
        assert_eq!(tight.lacks(3), Some(space));
    }
}
