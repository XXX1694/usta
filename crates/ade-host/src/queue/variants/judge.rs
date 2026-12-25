use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{
    GroupState, Judging, ProjectId, Store, TaskCheck, VariantCheck, VariantChecks, VariantGroupId,
    WhatIsJudged,
};
use ade_project::gates::{self, Report, Where};
use ade_project::{Approvals, Gates};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::spawn_blocking;

use super::pictures::{Camera, Chrome, Scene, album_of, is_native, preview_of};
use super::{Judge, News};
use crate::queue::Word;
use crate::queue::agent::own_checks;
use crate::queue::drive::Drive;

pub(super) struct Work {
    pub(super) own: UnboundedSender<Word>,
    pub(super) store: Arc<Store>,
    pub(super) approvals: Approvals,
    pub(super) camera: Arc<dyn Camera>,
    pub(super) shell: String,
    pub(super) group: VariantGroupId,
    pub(super) project: ProjectId,
    pub(super) root: PathBuf,
    pub(super) base: String,
    pub(super) check: Option<TaskCheck>,
    pub(super) page: Option<String>,
    pub(super) album: PathBuf,
    pub(super) places: Vec<Place>,
}

#[derive(Clone)]
pub(super) struct Place {
    pub(super) no: u8,
    pub(super) folder: Option<PathBuf>,
    pub(super) env: Vec<(String, String)>,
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
    fn says(&self, news: News) {
        let _ = self.own.send(Word::Variants(news));
    }

    fn is_at(&self, no: u8, what: WhatIsJudged) {
        self.says(News::Judging(self.group, Some(Judging { no, what })));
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

    async fn checks(&self, check: &TaskCheck) {
        let gates = self.gates(check).await;
        for Place { no, folder, env } in &self.places {
            let folder = folder.as_ref().filter(|folder| folder.is_dir());
            let checks = match (&gates, folder) {
                (Err(none), _) => none.clone(),
                (Ok(_), None) => VariantChecks::FolderGone,
                (Ok(gates), Some(folder)) => {
                    self.is_at(*no, WhatIsJudged::Checks);
                    let shell = &self.shell;
                    let at = Where { shell, folder, env };
                    told_by(gates::run_with(at, gates, |_| {}).await)
                }
            };
            self.says(News::Checked(self.group, *no, checks));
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
        if let Some(check) = &self.check {
            self.checks(check).await;
        }
        let scene = self.scene().await;
        for place in &self.places {
            let no = &place.no;
            self.is_at(*no, WhatIsJudged::Picture);
            let picture = scene.picture_of(place).await;
            self.says(News::Pictured(self.group, *no, picture));
        }
        self.says(News::IsJudged(self.group));
    }
}

impl Drive {
    fn work(&self, id: VariantGroupId, page: Option<String>, has_checks: bool) -> Option<Work> {
        let group = self.variants.group(id)?;
        let places = group.variants.iter().map(|variant| {
            let folder = self.folder_of(variant);
            let env = folder.as_ref().and_then(|it| self.copies.env.get(it));
            Place {
                no: variant.no,
                env: env.cloned().unwrap_or_default(),
                folder,
            }
        });
        Some(Work {
            own: self.own.clone(),
            store: Arc::clone(&self.desk.store),
            approvals: self.grounds.approvals.clone(),
            camera: Arc::new(Chrome),
            shell: self.outfit.as_ref()?.kit.shell.clone(),
            group: id,
            project: group.project_id,
            root: self.roots.get(&group.project_id)?.clone(),
            base: group.base.clone(),
            check: has_checks.then(|| group.check.clone()),
            page,
            album: album_of(&self.grounds.outfit, id),
            places: places.collect(),
        })
    }

    pub(super) fn judges(&mut self, id: VariantGroupId) {
        let is_due = self
            .variants
            .group(id)
            .is_some_and(|group| group.state == GroupState::Ready && !group.is_judged);
        if is_due && self.variants.judge.is_none() {
            self.begins_to_judge(id, None, true);
        }
    }

    pub(super) fn begins_to_judge(
        &mut self,
        id: VariantGroupId,
        page: Option<String>,
        has_checks: bool,
    ) {
        if let Some(work) = self.work(id, page, has_checks) {
            self.variants.judge = Some(Judge {
                group: id,
                works: tokio::spawn(work.does_it()),
            });
        }
    }

    pub(super) fn stops_judging(&mut self, id: VariantGroupId) {
        let judge = self.variants.judge.take_if(|judge| judge.group == id);
        if judge.is_some() {
            self.variants.changes(id, |group| group.judging = None);
        }
    }
}
