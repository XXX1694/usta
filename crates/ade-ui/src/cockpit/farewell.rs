use std::iter::Sum;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{BridgeError, Does, Health, Installer, Steps};
use ade_core::{AgentKind, Project, ProjectId, TaskSession};
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Task};

use super::{Cockpit, Trouble};
use crate::format::home_path;

const EXCLUDE: &str = "info/exclude";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Farewell {
    pub back: usize,
    pub gone: usize,
    pub anew: usize,
    pub trimmed: usize,
    pub in_copies: usize,
    pub gone_in_copies: usize,
    pub folders: usize,
    pub unread: usize,
    pub line: usize,
    pub line_goes: usize,
    pub projects: usize,
    pub copies_unknown: usize,
    pub points: usize,
    pub sessions: usize,
    pub not_copies: Vec<PathBuf>,
}

impl Farewell {
    fn of(steps: Result<Steps, BridgeError>, projects: &[PathBuf]) -> Self {
        let Ok(steps) = steps else {
            return Self {
                unread: 1,
                projects: 1,
                ..Self::default()
            };
        };
        let (own, told) = (Installer::settings_path(steps.root()), steps.told());
        let is_of_a_copy = |path: &Path| path != own && path.file_name() == own.file_name();
        let of_a_copy = told.iter().filter(|step| is_of_a_copy(&step.path));
        let line_goes = told.iter().any(|step| step.path.ends_with(EXCLUDE));
        let (back, gone, anew, trimmed) = match steps.does_to(&own) {
            Some(Does::GivesBack) => (1, 0, 0, 0),
            Some(Does::Removes) => (0, 1, 0, 0),
            Some(Does::Changes | Does::Makes) => (0, 0, 1, 0),
            Some(Does::Trims) => (0, 0, 0, 1),
            None => (0, 0, 0, 0),
        };
        let said_with_the_file = back + gone + anew + trimmed > 0 && steps.keeps_the_line_in_git();
        let gone_in_copies = of_a_copy
            .clone()
            .filter(|step| step.does == Does::Removes)
            .count();
        let in_copies = of_a_copy.filter(|step| step.does != Does::Removes).count();
        let only_a_folder = gone == 0
            && own
                .parent()
                .is_some_and(|folder| steps.does_to(folder) == Some(Does::Removes));
        let unread = steps.unread_copies().len();
        Self {
            back,
            gone,
            anew,
            trimmed,
            in_copies,
            gone_in_copies,
            folders: usize::from(only_a_folder),
            unread,
            line: usize::from(steps.keeps_its_own_line_in_git() || said_with_the_file),
            line_goes: usize::from(line_goes),
            projects: steps.stands_for(projects),
            copies_unknown: usize::from(steps.may_have_copies_nobody_finds() && !told.is_empty()),
            points: usize::from(steps.keeps_earlier_states()),
            sessions: 0,
            not_copies: steps.not_its_copies().to_vec(),
        }
    }

    pub fn files(&self) -> usize {
        self.back + self.gone + self.anew + self.trimmed + self.in_copies + self.gone_in_copies
    }

    pub fn projects(&self) -> usize {
        self.projects
    }

    pub fn told(&self) -> String {
        let said = |count: usize, words: fn(usize) -> String| (count > 0).then(|| words(count));
        let whole = [say::settings::leaves(), say::settings::lines_come_again()];
        let apart = [
            said(self.gone, say::settings::go),
            said(self.anew, say::settings::written_anew),
            said(self.gone_in_copies, say::settings::go_in_copies),
            said(self.in_copies, say::settings::in_copies),
            said(self.folders, say::settings::folder_goes),
            said(self.unread, say::settings::stay_as_they_are),
            said(self.line_goes, say::settings::line_goes),
            said(self.line, say::settings::line_stays),
            said(self.copies_unknown, say::settings::copies_unknown),
            said(self.points, say::settings::points_stay),
            said(self.sessions, say::settings::sessions_go_on),
            self.told_of_the_strangers(),
        ];
        let apart: Vec<String> = apart.into_iter().flatten().collect();
        match (self.files(), apart.is_empty()) {
            (0, _) => apart.join("\n"),
            (_, true) => whole.join(" "),
            (_, false) => format!("{}\n\n{}", whole.join(" "), apart.join("\n")),
        }
    }

    fn told_of_the_strangers(&self) -> Option<String> {
        self.not_copies.first()?;
        let named: Vec<String> = self.not_copies.iter().map(|it| home_path(it)).collect();
        let said = say::settings::not_its_copies(self.not_copies.len());
        Some(format!("{said}\n{}", named.join("\n")))
    }

    pub fn told_of_one(&self) -> String {
        let only_unread = self.back + self.gone + self.anew + self.trimmed == 0
            && self.in_copies + self.gone_in_copies == 0
            && self.unread == 1;
        let settings = match self {
            Self { back: 1, .. } => say::projects::settings_come_back(),
            Self { gone: 1, .. } => say::projects::settings_go(),
            Self { anew: 1, .. } => say::projects::settings_written_anew(),
            Self { trimmed: 1, .. } => say::settings::leaves(),
            _ if only_unread => say::projects::settings_stay_as_they_are(),
            _ => say::projects::files_stay(),
        };
        let of_the_copies = match (self.gone_in_copies > 0, self.in_copies > 0) {
            (true, true) => Some(format!(
                "{} {}",
                say::projects::copies_go_too(),
                say::projects::copies_too()
            )),
            (true, false) => Some(say::projects::copies_go_too().to_owned()),
            (false, true) => Some(say::projects::copies_too().to_owned()),
            (false, false) => None,
        };
        let of_unread =
            (self.unread > 0 && !only_unread).then(|| say::settings::stay_as_they_are(self.unread));
        let of_the_line = (self.line > 0).then(|| say::projects::line_stays().to_owned());
        let of_unknown =
            (self.copies_unknown > 0).then(|| say::projects::copies_unknown().to_owned());
        let of_the_points = (self.points > 0).then(|| say::projects::points_stay().to_owned());
        let more = of_the_copies
            .into_iter()
            .chain(of_unread)
            .chain(of_the_line)
            .chain(of_unknown)
            .chain(of_the_points)
            .chain(self.told_of_the_strangers());
        std::iter::once(settings.to_owned())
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
            trimmed: sum.trimmed + one.trimmed,
            in_copies: sum.in_copies + one.in_copies,
            gone_in_copies: sum.gone_in_copies + one.gone_in_copies,
            folders: sum.folders + one.folders,
            unread: sum.unread + one.unread,
            line: sum.line + one.line,
            line_goes: sum.line_goes + one.line_goes,
            projects: sum.projects + one.projects,
            copies_unknown: sum.copies_unknown + one.copies_unknown,
            points: sum.points + one.points,
            sessions: sum.sessions + one.sessions,
            not_copies: [sum.not_copies, one.not_copies].concat(),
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
        let Some(installer) = self.hooks.clone() else {
            return Task::ready(Farewell::default());
        };
        let roots = self.roots_but(None);
        let sessions = self.claudes_at_work();
        cx.background_spawn(async move {
            let plans = installer.would_remove_all(&roots);
            let told = plans.into_iter().map(|plan| Farewell::of(plan, &roots));
            Farewell {
                sessions,
                ..told.sum()
            }
        })
    }

    pub fn what_removing_does(&self, project: ProjectId, cx: &App) -> Task<Farewell> {
        let root = self.state.project(project).map(|known| known.root.clone());
        let (Some(installer), Some(root)) = (self.hooks.clone(), root) else {
            return Task::ready(Farewell::default());
        };
        let others = self.roots_but(Some(&root));
        cx.background_spawn(
            async move { Farewell::of(installer.would_remove_but(&root, &others), &[]) },
        )
    }

    fn claudes_at_work(&self) -> usize {
        let sessions = self.state.sessions().iter();
        let is_one = |session: &&Arc<TaskSession>| {
            let is_known = session
                .project_id
                .is_some_and(|id| self.state.project(id).is_some());
            is_known && session.agent == AgentKind::Claude && session.is_active()
        };
        sessions.filter(is_one).count()
    }

    fn roots_but(&self, left: Option<&Path>) -> Vec<PathBuf> {
        let roots = self.state.projects().iter().map(|known| &known.root);
        let others = roots.filter(|root| left != Some(root.as_path()));
        others.cloned().collect()
    }

    pub fn look_at_the_traces(&mut self, cx: &mut Context<Self>) {
        self.looks_at_the_traces(true, cx);
    }

    pub(super) fn sees_what_is_left_of_usta(&mut self, cx: &mut Context<Self>) {
        self.looks_at_the_traces(false, cx);
    }

    fn looks_at_the_traces(&mut self, and_the_health: bool, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let projects = self.state.projects().iter();
        let in_reach = projects.filter(|project| !self.is_out_of_reach(project.id));
        let asked: Vec<(ProjectId, PathBuf)> = in_reach
            .map(|project| (project.id, project.root.clone()))
            .collect();
        let looked = cx.background_spawn(async move {
            let seen = |(id, root): (ProjectId, PathBuf)| {
                (
                    id,
                    installer.health(&root),
                    installer.would_take_something(&root),
                )
            };
            asked.into_iter().map(seen).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let seen = looked.await;
            this.update(cx, |this, cx| {
                for (id, health, trace) in seen {
                    if and_the_health {
                        this.health.insert(id, health);
                    }
                    this.grounds.note_the_trace(id, trace);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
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
        let others = self.roots_but(Some(&root));
        let job = cx.background_spawn(async move {
            installer.remove_but(&root, &others).err().map(|error| {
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
                    Left::Lines(health, trace, Stays::after(&error))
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
                    Left::Lines(health, trace, stays) => {
                        this.health.insert(id, health);
                        this.grounds.note_the_trace(id, trace);
                        this.report(lines_stay(id, stays), cx);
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
    Lines(Health, bool, Stays),
    NotThere,
}

enum Stays {
    At(PathBuf),
    BehindAnotherUsta,
    Somewhere,
}

impl Stays {
    fn after(error: &BridgeError) -> Self {
        match (error, error.place()) {
            (BridgeError::Held { .. }, _) => Self::BehindAnotherUsta,
            (_, Some(place)) => Self::At(place.to_path_buf()),
            (_, None) => Self::Somewhere,
        }
    }
}

fn lines_stay(project: ProjectId, stays: Stays) -> Trouble {
    let why = match stays {
        Stays::At(place) => say::cockpit::could_not_change(home_path(&place)),
        Stays::BehindAnotherUsta => say::cockpit::changes_it_elsewhere().to_owned(),
        Stays::Somewhere => return super::agent::lines_stay(project),
    };
    Trouble::new(
        format!("hooks-{project}"),
        say::cockpit::ustas_lines_stay_in(),
        why,
    )
}

#[cfg(test)]
mod tests {
    use super::Farewell;

    #[test]
    fn one_project_names_unread_copies_beside_its_own_change() {
        let said = Farewell {
            gone: 1,
            unread: 2,
            ..Farewell::default()
        }
        .told_of_one();
        assert!(
            said.contains("only .claude/settings.local.json goes"),
            "{said}"
        );
        assert!(
            said.contains("2 files cannot be changed and stay as they are"),
            "{said}"
        );
    }

    #[test]
    fn one_project_names_both_kinds_of_copy_changes() {
        let said = Farewell {
            gone: 1,
            gone_in_copies: 1,
            in_copies: 1,
            ..Farewell::default()
        }
        .told_of_one();
        assert!(
            said.contains("files that held only Usta's lines go too"),
            "{said}"
        );
        assert!(said.contains("lose Usta's lines too"), "{said}");
    }
}
