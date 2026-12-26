use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{
    GroupState, Judging, ProjectId, Store, TaskCheck, Variant, VariantCheck, VariantChecks,
    VariantGroup, VariantGroupId, VariantPicture, WhatIsJudged,
};
use ade_project::gates::{self, Report};
use ade_project::{Approvals, Gates};
use ade_services::{Env, NotKnown, env_of_a_copy};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::spawn_blocking;

use super::pictures::{Camera, Chrome, Scene, album_of, is_native, preview_of};
use super::{Judge, News, Run, Verdict};
use crate::queue::Word;
use crate::queue::agent::own_checks;
use crate::queue::drive::Drive;

pub(super) struct Work {
    pub(super) own: UnboundedSender<Word>,
    pub(super) run: Run,
    pub(super) store: Arc<Store>,
    pub(super) approvals: Approvals,
    pub(super) camera: Arc<dyn Camera>,
    pub(super) shell: String,
    pub(super) project: ProjectId,
    pub(super) root: PathBuf,
    pub(super) base: String,
    pub(super) check: TaskCheck,
    pub(super) page: Option<String>,
    pub(super) album: PathBuf,
    pub(super) places: Vec<Place>,
}

pub(super) struct Place {
    pub(super) no: u8,
    pub(super) folder: Option<PathBuf>,
    pub(super) is_to_be_checked: bool,
    pub(super) is_to_be_snapped: bool,
}

pub(super) async fn env_of(folder: &Path) -> Option<Env> {
    let copy = folder.to_path_buf();
    let read = spawn_blocking(move || env_of_a_copy(&copy)).await.ok()?;
    let read = read.inspect_err(|error| {
        let part = match error {
            NotKnown::Record(_) => "record",
            NotKnown::Variable(_) => "variable",
        };
        tracing::warn!(
            part,
            "which base a variant has is not known, nothing is run"
        );
    });
    read.ok()
}

fn told_by(report: Report) -> VariantChecks {
    let checks = report.checked.into_iter().map(|checked| VariantCheck {
        passed: checked.outcome.passed(),
        how: checked.outcome.label(),
        name: checked.check.name,
    });
    VariantChecks::Ran(checks.collect())
}

impl Work {
    fn says(&self, verdict: Verdict) {
        let _ = self
            .own
            .send(Word::Variants(News::Judged(self.run, verdict)));
    }

    fn looks(&self, no: u8, what: WhatIsJudged) {
        self.says(Verdict::Looks(Judging { no, what }));
    }

    async fn gates(&self, check: &TaskCheck) -> Result<Gates, VariantChecks> {
        if *check == TaskCheck::None {
            return Err(VariantChecks::NoneChosen);
        }
        let (approvals, project) = (self.approvals.clone(), self.project);
        let gates = match own_checks(check) {
            Some(own) => Some(own),
            None => {
                let known = spawn_blocking(move || approvals.load(project));
                known.await.ok().and_then(Result::ok).flatten()
            }
        };
        let gates = gates.filter(|gates| !gates.checks.is_empty());
        gates.ok_or(VariantChecks::NoneApproved)
    }

    async fn checked(&self, no: u8, folder: Option<&Path>, gates: &Gates) -> VariantChecks {
        let Some(folder) = folder.filter(|folder| folder.is_dir()) else {
            return VariantChecks::FolderGone;
        };
        let Some(env) = env_of(folder).await else {
            return VariantChecks::BaseNotKnown;
        };
        self.looks(no, WhatIsJudged::Checks);
        told_by(gates::run(&self.shell, folder, &env, gates, |_| {}).await)
    }

    async fn checks(&self) {
        let due = || self.places.iter().filter(|place| place.is_to_be_checked);
        if due().next().is_none() {
            return;
        }
        let gates = self.gates(&self.check).await;
        for place in due() {
            let checks = match &gates {
                Err(none) => none.clone(),
                Ok(gates) => self.checked(place.no, place.folder.as_deref(), gates).await,
            };
            self.says(Verdict::Checked(place.no, checks));
        }
    }

    async fn scene(&self) -> Scene {
        let (store, approvals) = (Arc::clone(&self.store), self.approvals.clone());
        let (id, root) = (self.project, self.root.clone());
        let known = spawn_blocking(move || {
            let run = approvals.load_run(id).ok().flatten();
            let project = store.project(id).ok().flatten();
            let is_native = project.as_ref().is_some_and(is_native);
            (run.and_then(|run| run.dev), preview_of(&root), is_native)
        });
        let (dev, preview, is_native) = known.await.unwrap_or_default();
        Scene {
            shell: self.shell.clone(),
            dev,
            preview,
            is_native,
            base: self.base.clone(),
            page: self.page.clone(),
            album: self.album.clone(),
            ports: Arc::clone(&self.store),
            camera: Arc::clone(&self.camera),
        }
    }

    pub(super) async fn does_it(self) {
        self.checks().await;
        let scene = self.scene().await;
        for place in self.places.iter().filter(|place| place.is_to_be_snapped) {
            self.looks(place.no, WhatIsJudged::Picture);
            let picture = scene.picture_of(place.no, place.folder.as_deref()).await;
            self.says(Verdict::Pictured(place.no, picture));
        }
        self.says(Verdict::IsOver);
    }
}

impl Drive {
    fn work(&self, run: Run, id: VariantGroupId, again: Option<Option<String>>) -> Option<Work> {
        let group = self.variants.group(id)?;
        let places = group.variants.iter().map(|variant| Place {
            no: variant.no,
            folder: self.folder_of(variant),
            is_to_be_checked: variant.proof.checks == VariantChecks::NotYet,
            is_to_be_snapped: again.is_some() || variant.proof.picture == VariantPicture::NotYet,
        });
        Some(Work {
            own: self.own.clone(),
            run,
            store: Arc::clone(&self.desk.store),
            approvals: self.grounds.approvals.clone(),
            camera: Arc::new(Chrome),
            shell: self.outfit.as_ref()?.kit.shell.clone(),
            project: group.project_id,
            root: self.roots.get(&group.project_id)?.clone(),
            base: group.base.clone(),
            check: group.check.clone(),
            album: album_of(&self.grounds.outfit, id),
            places: places.collect(),
            page: again.flatten(),
        })
    }

    fn is_settled(&self, group: &VariantGroup) -> bool {
        let is_looked_at = |variant: &Variant| variant.proof.looked_at.is_some();
        let is_ready = group.state == GroupState::Ready;
        is_ready && group.variants.iter().all(is_looked_at) && !self.somebody_works_again(group)
    }

    pub(super) fn judges(&mut self, id: VariantGroupId) {
        let group = self.variants.group(id);
        let Some(group) = group.filter(|group| self.is_settled(group)) else {
            return;
        };
        let wants = self.variants.to_be_snapped.get(&id).cloned();
        if self.variants.judge.is_none() && (!group.is_judged || wants.is_some()) {
            self.variants.to_be_snapped.remove(&id);
            self.begins_to_judge(id, wants);
        }
    }

    pub(super) fn snaps_again(&mut self, id: VariantGroupId, page: Option<String>) {
        self.stops_judging(id);
        self.variants.to_be_snapped.insert(id, page);
        self.judges(id);
    }

    fn begins_to_judge(&mut self, id: VariantGroupId, again: Option<Option<String>>) {
        let run = self.variants.judged + 1;
        if let Some(work) = self.work(run, id, again) {
            self.variants.judged = run;
            self.variants.judge = Some(Judge {
                run,
                group: id,
                works: tokio::spawn(work.does_it()),
            });
        }
    }

    pub(super) fn hears_the_judge(&mut self, run: Run, verdict: Verdict) {
        let judge = self
            .variants
            .judge
            .as_ref()
            .filter(|judge| judge.run == run);
        let Some(id) = judge.map(|judge| judge.group) else {
            return;
        };
        let is_over = matches!(verdict, Verdict::IsOver);
        if is_over {
            self.variants.judge = None;
        }
        self.variants.changes(id, |group| match verdict {
            Verdict::Looks(judging) => group.judging = Some(judging),
            Verdict::Checked(no, checks) => {
                if let Some(variant) = group.variant_mut(no) {
                    variant.proof.checks = checks;
                }
            }
            Verdict::Pictured(no, picture) => {
                if let Some(variant) = group.variant_mut(no) {
                    variant.proof.picture = picture;
                }
            }
            Verdict::IsOver => (group.judging, group.is_judged) = (None, true),
        });
    }

    pub(super) fn stops_judging(&mut self, id: VariantGroupId) {
        let judge = self.variants.judge.take_if(|judge| judge.group == id);
        if judge.is_some() {
            self.variants.changes(id, |group| group.judging = None);
        }
    }
}
