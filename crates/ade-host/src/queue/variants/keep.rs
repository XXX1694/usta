use std::path::PathBuf;

use ade_core::{
    Folder, Kept, LIES_FOR, SessionId, Variant, VariantGroup, VariantGroupId, WhyStays,
};
use ade_git::{Checkpoints, GitError, Keepsake, Pool, Retired, StaysFor};
use chrono::{DateTime, TimeDelta, Utc};
use tokio::task::spawn_blocking;

use super::pictures::album_of;
use super::{Back, News, is_here};
use crate::copies::Yard;
use crate::queue::Word;
use crate::queue::drive::Drive;

const PUT_OFF_FOR: TimeDelta = TimeDelta::days(1);

struct Copy {
    yard: Yard,
    holder: String,
    base: String,
}

impl Copy {
    fn pool(&self) -> Result<Option<Pool>, GitError> {
        self.yard.pool()
    }

    fn is_kept(&self) -> Result<Option<Keepsake>, GitError> {
        match self.pool()? {
            Some(pool) => pool.keeps_for_long(&self.holder, &self.base),
            None => Ok(None),
        }
    }

    fn leaves(&self, kept: &Kept) -> Result<Retired, GitError> {
        let Some(pool) = self.pool()? else {
            return Ok(Retired::WasGone);
        };
        let Some((index, _)) = pool.copy_of(&self.holder)? else {
            return Ok(Retired::WasGone);
        };
        let retired = pool.retire(index, &self.holder, &keepsake(kept), |path| {
            self.yard.takes_its_hooks_from(path);
        });
        self.yard.frees_the_ports();
        self.yard.takes_the_bases_back();
        retired
    }

    fn is_taken_away(&self) -> Result<Keepsake, GitError> {
        let pool = self.pool()?.ok_or(GitError::NoSuchSlot(0))?;
        let copy = pool.copy_of(&self.holder)?;
        let (index, _) = copy.ok_or(GitError::NoSuchSlot(0))?;
        let kept = pool.takes_away(index, &self.holder, &self.base, |path| {
            self.yard.takes_its_hooks_from(path);
        });
        self.yard.frees_the_ports();
        self.yard.takes_the_bases_back();
        kept
    }

    fn comes_back(&self, kept: &Kept) -> Result<Back, GitError> {
        let Yard {
            root, home, limit, ..
        } = &self.yard;
        let pool = Pool::new(root, home, *limit)?;
        let seed = ade_git::ignored_directories(root)?;
        let kept = keepsake(kept);
        let (slot, root) = pool.brings_back(&self.holder, &kept, &self.base, &seed)?;
        Ok(Back { slot, root })
    }

    fn needs_no_keepsake(&self, kept: &Kept) -> Result<bool, GitError> {
        match self.pool()? {
            Some(pool) => pool.needs_no_keepsake(&self.holder, &keepsake(kept)),
            None => Ok(false),
        }
    }

    fn is_forgotten(&self, kept: &Kept) -> Result<(), GitError> {
        Checkpoints::forget_keepsakes(&self.yard.root, &self.holder)?;
        let own = kept.branch.as_ref().filter(|_| kept.made_its_branch);
        if let (Some(branch), Some(head)) = (own, &kept.head) {
            ade_git::forget_branch(&self.yard.root, branch, head)?;
        }
        Ok(())
    }
}

fn keepsake(kept: &Kept) -> Keepsake {
    Keepsake {
        point: kept.point.clone(),
        print: kept.print.clone(),
        left_out: kept.left_out.clone(),
        branch: kept.branch.clone(),
        made_its_branch: kept.made_its_branch,
        head: kept.head.clone(),
    }
}

fn kept_until(kept: Keepsake, leaves_at: DateTime<Utc>) -> Kept {
    Kept {
        point: kept.point,
        print: kept.print,
        left_out: kept.left_out,
        branch: kept.branch,
        made_its_branch: kept.made_its_branch,
        head: kept.head,
        leaves_at,
    }
}

fn why_it_stays(why: StaysFor) -> Option<WhyStays> {
    match why {
        StaysFor::InUse => None,
        StaysFor::Changed => Some(WhyStays::Changed),
        StaysFor::NotSaved(file) => Some(WhyStays::NotSaved(file)),
        StaysFor::OwnFiles(files) => Some(WhyStays::OwnFiles(files)),
        StaysFor::LooseCommits => Some(WhyStays::LooseCommits),
    }
}

impl Drive {
    fn copy(&self, group: &VariantGroup, session: SessionId) -> Option<Copy> {
        Some(Copy {
            yard: self.yard(group.project_id)?,
            holder: session.to_string(),
            base: group.base.clone(),
        })
    }

    fn does(
        &mut self,
        (id, no): (VariantGroupId, u8),
        work: impl FnOnce(Copy) -> News + Send + 'static,
    ) {
        let group = self.variants.group(id);
        let variant = group.and_then(|group| Some((group, group.variant(no)?.session)));
        let copy = variant.and_then(|(group, session)| self.copy(group, session));
        let Some(copy) = copy else {
            return;
        };
        self.variants.busy.insert((id, no));
        let own = self.own.clone();
        tokio::spawn(async move {
            if let Ok(news) = spawn_blocking(move || work(copy)).await {
                let _ = own.send(Word::Variants(news));
            }
        });
    }

    fn is_alive(&self, variant: &Variant) -> bool {
        let has_an_agent = || !self.desk.seats.agents_of(variant.session).is_empty();
        self.live.contains_key(&variant.task) || has_an_agent()
    }

    fn others_that(
        &self,
        id: VariantGroupId,
        is_so: impl Fn(&Variant) -> bool,
    ) -> Vec<(u8, Option<Kept>)> {
        let group = self.variants.group(id).filter(|group| group.is_decided());
        let others = group.into_iter().flat_map(VariantGroup::others);
        let others = others.filter(|it| !self.variants.busy.contains(&(id, it.no)));
        let others = others.filter(|it| is_so(it));
        others.map(|it| (it.no, it.kept.clone())).collect()
    }

    pub(super) fn keeps_the_others(&mut self, id: VariantGroupId) {
        let is_due = |variant: &Variant| {
            let is_new = is_here(&variant.folder) && variant.kept.is_none();
            is_new && variant.course.step.is_over() && !self.is_alive(variant)
        };
        for (no, _) in self.others_that(id, is_due) {
            self.does((id, no), move |copy| {
                let kept = copy.is_kept().map_err(|error| error.to_string());
                News::Kept(id, no, kept)
            });
        }
    }

    pub(super) fn was_kept(
        &mut self,
        id: VariantGroupId,
        no: u8,
        kept: Result<Option<Keepsake>, String>,
    ) {
        self.variants.busy.remove(&(id, no));
        self.variants.changes(id, |group| {
            let chosen_at = group.chosen_at.unwrap_or(group.made_at);
            let is_chosen = group.chosen == Some(no) || !group.is_decided();
            let Some(variant) = group.variant_mut(no).filter(|_| !is_chosen) else {
                return;
            };
            match kept {
                Ok(Some(kept)) => variant.kept = Some(kept_until(kept, chosen_at + LIES_FOR)),
                Ok(None) => variant.folder = Folder::WithThePerson,
                Err(why) => variant.folder = Folder::Stays(WhyStays::Failed(why)),
            }
        });
    }

    fn somebody_works_there(&self, session: SessionId) -> bool {
        let is_active = |id| self.sessions.get(id).is_some_and(|it| it.is_active());
        let mut seated = self.desk.seats.live().into_iter();
        is_active(&session) || seated.any(|seat| seat.session() == Some(session))
    }

    pub(super) fn lets_the_old_leave(&mut self, id: VariantGroupId, now: DateTime<Utc>) {
        let is_due = |variant: &Variant| {
            let kept = variant.kept.as_ref();
            is_here(&variant.folder) && kept.is_some_and(|kept| kept.leaves_at <= now)
        };
        for (no, kept) in self.others_that(id, is_due) {
            let session = self.variants.group(id).and_then(|it| it.variant(no));
            let session = session.map(|variant| variant.session);
            if session.is_some_and(|session| self.somebody_works_there(session)) {
                self.puts_off(id, no, now);
                continue;
            }
            self.does((id, no), move |copy| {
                let retired = match &kept {
                    Some(kept) => copy.leaves(kept).map_err(|error| error.to_string()),
                    None => Ok(Retired::WasGone),
                };
                News::Retired(id, no, retired)
            });
        }
        self.forgets_the_oldest(id, now);
    }

    fn puts_off(&mut self, id: VariantGroupId, no: u8, now: DateTime<Utc>) {
        self.variants.changes(id, |group| {
            let kept = group.variant_mut(no).and_then(|it| it.kept.as_mut());
            if let Some(kept) = kept {
                kept.leaves_at = now + PUT_OFF_FOR;
            }
        });
    }

    pub(super) fn was_retired(
        &mut self,
        id: VariantGroupId,
        no: u8,
        how: Result<Retired, String>,
        now: DateTime<Utc>,
    ) {
        self.variants.busy.remove(&(id, no));
        let folder = match how {
            Ok(Retired::Left | Retired::WasGone) => Folder::Gone(now),
            Ok(Retired::Stays(why)) => match why_it_stays(why) {
                Some(why) => Folder::Stays(why),
                None => return self.puts_off(id, no, now),
            },
            Err(why) => Folder::Stays(WhyStays::Failed(why)),
        };
        self.variants.changes(id, |group| {
            if let Some(variant) = group.variant_mut(no) {
                variant.folder = folder;
            }
        });
    }

    pub(super) fn takes_away(&mut self, id: VariantGroupId, no: u8) {
        self.does((id, no), move |copy| {
            let kept = copy.is_taken_away().map_err(|error| error.to_string());
            News::TakenAway(id, no, kept)
        });
    }

    pub(super) fn was_taken_away(
        &mut self,
        id: VariantGroupId,
        no: u8,
        how: Result<Keepsake, String>,
        now: DateTime<Utc>,
    ) {
        self.variants.busy.remove(&(id, no));
        self.variants.changes(id, |group| {
            let Some(variant) = group.variant_mut(no) else {
                return;
            };
            match how {
                Ok(kept) => {
                    variant.kept = Some(kept_until(kept, now));
                    variant.folder = Folder::Gone(now);
                }
                Err(why) => variant.folder = Folder::Stays(WhyStays::Failed(why)),
            }
        });
    }

    fn forgets_the_oldest(&mut self, id: VariantGroupId, now: DateTime<Utc>) {
        let is_due = |variant: &Variant| {
            let kept = variant.kept.as_ref();
            variant.folder.is_gone() && kept.is_some_and(|kept| kept.comes_back_until() <= now)
        };
        for (no, kept) in self.others_that(id, is_due) {
            self.does((id, no), move |copy| {
                let forgotten = kept.map_or(Ok(()), |kept| copy.is_forgotten(&kept));
                if let Err(error) = forgotten {
                    tracing::warn!(kind = %error.in_short(), "an old variant is not forgotten");
                }
                News::Forgotten(id, no)
            });
        }
    }

    pub(super) async fn was_forgotten(&mut self, id: VariantGroupId, no: u8) {
        self.variants.busy.remove(&(id, no));
        self.variants.changes(id, |group| {
            if let Some(variant) = group.variant_mut(no) {
                variant.kept = None;
            }
        });
        let has_nothing_left = |variant: &Variant| match variant.folder {
            Folder::Gone(_) | Folder::ComesBack(_) | Folder::NotBack(_) => variant.kept.is_none(),
            Folder::WithThePerson => true,
            Folder::Here | Folder::Stays(_) => false,
        };
        let group = self.variants.group(id);
        if group.is_some_and(|group| group.others().all(has_nothing_left)) {
            self.forgets_the_group(id).await;
        }
    }

    pub(super) async fn forgets_the_group(&mut self, id: VariantGroupId) {
        self.stops_judging(id);
        let group = self.variants.group(id).filter(|group| group.has_copies);
        let numbers = group.into_iter().flat_map(|group| &group.variants);
        let numbers: Vec<u8> = numbers.map(|variant| variant.no).collect();
        for no in numbers {
            self.does((id, no), move |copy| {
                let forgotten = Checkpoints::forget_keepsakes(&copy.yard.root, &copy.holder);
                if let Err(error) = forgotten {
                    tracing::warn!(kind = %error.in_short(), "a point nobody needs stays");
                }
                News::IsFree(id, no)
            });
        }
        self.variants.groups.retain(|group| group.id != id);
        self.variants.changed.remove(&id);
        self.variants.to_be_snapped.remove(&id);
        let album: PathBuf = album_of(&self.grounds.outfit, id);
        let gone = self.desk.asks(move |store| {
            let _ = std::fs::remove_dir_all(&album);
            store.forget_variants(id)
        });
        crate::queue::drive::said(gone.await);
        self.desk.bus.publish(ade_core::BusEvent::VariantsGone(id));
    }

    pub(super) fn no_longer_keeps(&mut self, id: VariantGroupId, no: u8, kept: Kept) {
        self.does((id, no), move |copy| {
            if let Err(error) = copy.needs_no_keepsake(&kept) {
                tracing::warn!(kind = %error.in_short(), "a point nobody needs stays");
            }
            News::IsFree(id, no)
        });
    }

    pub(super) fn brings_back(&mut self, id: VariantGroupId, no: u8, kept: Kept) {
        self.does((id, no), move |copy| {
            let back = copy.comes_back(&kept).inspect_err(|error| {
                tracing::warn!(kind = %error.in_short(), "the folder of a variant did not come back");
            });
            News::CameBack(id, no, back.ok())
        });
    }
}
