use std::iter::Sum;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{Does, Health, Installer};
use ade_core::{Project, ProjectId};
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Task};

use super::{Cockpit, Trouble};

const EXCLUDE: &str = ".git/info/exclude";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Farewell {
    pub back: usize,
    pub gone: usize,
    pub anew: usize,
    pub in_copies: usize,
    pub unread: usize,
    pub line: usize,
    pub line_goes: usize,
    pub projects: usize,
}

impl Farewell {
    fn of(installer: &Installer, root: &Path) -> Self {
        let Ok(steps) = installer.would_remove(root) else {
            return Self {
                unread: 1,
                projects: 1,
                ..Self::default()
            };
        };
        let (own, told) = (Installer::settings_path(root), steps.told());
        let is_of_a_copy = |path: &Path| path != own && path.file_name() == own.file_name();
        let in_copies = told.iter().filter(|step| is_of_a_copy(&step.path));
        let line_goes = told.iter().any(|step| step.path.ends_with(EXCLUDE));
        let (back, gone, anew) = match steps.does_to(&own) {
            Some(Does::GivesBack) => (1, 0, 0),
            Some(Does::Removes) => (0, 1, 0),
            Some(Does::Changes | Does::Makes) => (0, 0, 1),
            None => (0, 0, 0),
        };
        let said_with_the_file = back + gone + anew > 0 && steps.keeps_the_line_in_git();
        let in_copies = in_copies.count();
        Self {
            back,
            gone,
            anew,
            in_copies,
            unread: 0,
            line: usize::from(steps.keeps_its_own_line_in_git() || said_with_the_file),
            line_goes: usize::from(line_goes),
            projects: usize::from(back + gone + anew + in_copies > 0 || line_goes),
        }
    }

    pub fn files(self) -> usize {
        self.back + self.gone + self.anew + self.in_copies
    }

    pub fn projects(self) -> usize {
        self.projects
    }

    pub fn told(self) -> String {
        let said = |count: usize, words: fn(usize) -> String| (count > 0).then(|| words(count));
        let whole = [say::settings::leaves(), say::settings::lines_come_again()];
        let apart = [
            said(self.gone, say::settings::go),
            said(self.anew, say::settings::written_anew),
            said(self.in_copies, say::settings::in_copies),
            said(self.unread, say::settings::stay_as_they_are),
            said(self.line_goes, say::settings::line_goes),
            said(self.line, say::settings::line_stays),
        ];
        let apart: Vec<String> = apart.into_iter().flatten().collect();
        match (self.files(), apart.is_empty()) {
            (0, _) => apart.join("\n"),
            (_, true) => whole.join(" "),
            (_, false) => format!("{}\n\n{}", whole.join(" "), apart.join("\n")),
        }
    }

    pub fn told_of_one(self) -> String {
        let settings = match self {
            Self { back: 1, .. } => say::projects::settings_come_back(),
            Self { gone: 1, .. } => say::projects::settings_go(),
            Self { anew: 1, .. } => say::projects::settings_written_anew(),
            Self { unread: 1, .. } => say::projects::settings_stay_as_they_are(),
            _ => say::projects::files_stay(),
        };
        let of_the_copies = (self.in_copies > 0).then(say::projects::copies_too);
        let of_the_line = (self.line > 0).then(say::projects::line_stays);
        let more = of_the_copies.into_iter().chain(of_the_line);
        std::iter::once(settings)
            .chain(more)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl Sum for Farewell {
    fn sum<I: Iterator<Item = Self>>(all: I) -> Self {
        all.fold(Self::default(), |sum, one| Self {
            back: sum.back + one.back,
            gone: sum.gone + one.gone,
            anew: sum.anew + one.anew,
            in_copies: sum.in_copies + one.in_copies,
            unread: sum.unread + one.unread,
            line: sum.line + one.line,
            line_goes: sum.line_goes + one.line_goes,
            projects: sum.projects + one.projects,
        })
    }
}

impl Cockpit {
    pub fn projects_with_hooks(&self) -> usize {
        self.health
            .values()
            .filter(|health| matches!(health, Health::Installed | Health::Outdated))
            .count()
    }

    pub fn projects_to_leave(&self) -> usize {
        let has_lines = |health| matches!(health, Health::Installed | Health::Outdated);
        let all = self.state.projects().iter().map(|project| project.id);
        all.filter(|id| {
            self.hook_health(*id).is_some_and(has_lines) || self.grounds.has_a_trace(*id)
        })
        .count()
    }

    pub fn keeps_its_own_status_line(&self, project: ProjectId) -> bool {
        self.grounds.has_its_own_line(project)
            && self.hook_health(project) == Some(Health::Installed)
    }

    pub fn what_leaving_does(&self, cx: &App) -> Task<Farewell> {
        let roots = self.state.projects().iter();
        self.what_leaving_does_to(roots.map(|project| project.root.clone()).collect(), cx)
    }

    pub fn what_removing_does(&self, project: ProjectId, cx: &App) -> Task<Farewell> {
        let root = self.state.project(project).map(|known| known.root.clone());
        self.what_leaving_does_to(root.into_iter().collect(), cx)
    }

    fn what_leaving_does_to(&self, roots: Vec<PathBuf>, cx: &App) -> Task<Farewell> {
        let Some(installer) = self.hooks.clone() else {
            return Task::ready(Farewell::default());
        };
        cx.background_spawn(async move {
            let looked = roots.iter().map(|root| Farewell::of(&installer, root));
            looked.sum()
        })
    }

    pub fn leave_the_projects(&mut self, cx: &mut Context<Self>) {
        let projects: Vec<Arc<Project>> = self.state.projects().to_vec();
        for project in projects {
            self.leave(&project, cx);
        }
    }

    pub(super) fn drop_hooks(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let job = cx.background_spawn(async move {
            installer.remove(&root).err().map(|error| {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                Trouble::new(format!("hooks-{}", root.display()), say::cockpit::ustas_lines_stay_in(), say::cockpit::they_do_nothing_without())
            })
        });
        cx.spawn(async move |this, cx| {
            if let Some(failed) = job.await {
                this.update(cx, |this, cx| this.report(failed, cx)).ok();
            }
        })
        .detach();
    }

    fn leave(&mut self, project: &Project, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let (id, name, root) = (project.id, project.name.clone(), project.root.clone());
        let before = self.health.remove(&id);
        self.grounds.leaves(id);
        let left = cx.background_spawn(async move {
            let ground = ade_project::look(&root);
            if ground.is_some_and(|ground| ground.is_out_of_reach()) {
                return Left::NotThere;
            }
            let left = installer.remove(&root);
            let (health, trace) = (installer.health(&root), installer.would_take_something(&root));
            match left {
                Ok(()) => Left::Whole(health, trace),
                Err(error) => {
                    tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                    Left::Lines(health, trace)
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let left = left.await;
            this.update(cx, |this, cx| {
                this.grounds.owes_nothing(id);
                match left {
                    Left::NotThere => {
                        if let Some(before) = before {
                            this.health.insert(id, before);
                        }
                        let title = say::cockpit::lines_stay_in(&name);
                        this.report(
                            Trouble::new(
                                format!("hooks-{id}"),
                                title,
                                say::cockpit::its_folder_was_not(),
                            ),
                            cx,
                        );
                    }
                    Left::Whole(health, trace) => {
                        this.health.insert(id, health);
                        this.grounds.note_the_trace(id, trace);
                    }
                    Left::Lines(health, trace) => {
                        this.health.insert(id, health);
                        this.grounds.note_the_trace(id, trace);
                        this.report(super::agent::lines_stay(id), cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

enum Left {
    Whole(Health, bool),
    Lines(Health, bool),
    NotThere,
}
