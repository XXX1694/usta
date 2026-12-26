use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{Base, ProjectId};
use ade_project::{
    Approvals, Check, Config, Gates, Kit, KitItem, KitKind, OwnConfigs, ProjectError, Run,
    Standing, Suggestion, standing, suggest,
};
use ade_words as say;
use gpui_kit::{AppContext as _, Context, Task};
use tokio::sync::oneshot;

use super::{CenterView, Change, Cockpit};
use crate::demo_ground::DemoGround;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectSetup {
    pub config: Config,
    pub approved: Option<Gates>,
    pub approved_run: Option<Run>,
    pub approved_bases: Vec<Base>,
    pub suggestion: Suggestion,
    pub kit: Vec<KitItem>,
    pub library: Vec<KitItem>,
    pub empty: bool,
    pub problem: Option<String>,
    pub broken: Option<PathBuf>,
}

impl ProjectSetup {
    pub fn standing(&self) -> Standing {
        standing(Some(&self.config.gates), self.approved.as_ref())
    }

    pub fn in_project(&self, kind: KitKind, name: &str) -> bool {
        self.kit
            .iter()
            .any(|item| item.kind == kind && item.name == name)
    }
}

#[derive(Clone, Debug)]
pub(super) struct Place {
    home: Option<PathBuf>,
    pub(super) project: ProjectId,
    pub(super) root: PathBuf,
    demo: Option<DemoGround>,
}

impl Place {
    pub(super) fn kit(&self) -> Kit {
        Kit::of_project(&self.root)
    }

    pub(super) fn library(&self) -> Option<Kit> {
        self.home.as_deref().map(Kit::library)
    }

    pub(super) fn approvals(&self) -> Result<Approvals, ProjectError> {
        self.home
            .as_deref()
            .map(Approvals::at)
            .ok_or_else(|| ProjectError::Invalid(say::cockpit::ustas_data_folder_is().to_owned()))
    }

    pub(super) fn config(&self) -> Result<Config, ProjectError> {
        Ok(Config::load(&self.root)?.unwrap_or_default())
    }

    pub(super) fn saves(&self, config: &Config) -> Result<(), ProjectError> {
        let home = self.home.as_deref();
        let kept = home.map(|home| OwnConfigs::at(home).remember(&self.root, config));
        if let Some(Err(error)) = kept {
            tracing::warn!(%error, "the config is not known as written by Usta");
        }
        config.save(&self.root)
    }

    fn has_reviewed(&self, gates: &Gates) -> Result<bool, ProjectError> {
        let approved = match self.approvals() {
            Ok(approvals) => approvals.load(self.project)?,
            Err(_) => None,
        };
        Ok(matches!(
            standing(Some(gates), approved.as_ref()),
            Standing::NoChecks | Standing::Approved
        ))
    }

    fn load(&self) -> ProjectSetup {
        if let Some(ground) = &self.demo {
            ground.stand();
        }
        let mut setup = ProjectSetup {
            empty: ade_project::is_empty(&self.root),
            ..ProjectSetup::default()
        };
        let mut problems = Vec::new();
        match Config::load(&self.root) {
            Ok(config) => setup.config = config.unwrap_or_default(),
            Err(error) => {
                if let ProjectError::Config { path, .. } = &error {
                    setup.broken = Some(path.clone());
                }
                problems.push(error.to_string());
            }
        }
        match suggest(&self.root) {
            Ok(suggestion) => setup.suggestion = suggestion,
            Err(error) => problems.push(error.to_string()),
        }
        match self.kit().list() {
            Ok(kit) => setup.kit = kit,
            Err(error) => problems.push(error.to_string()),
        }
        if let Ok(approvals) = self.approvals() {
            match approvals.load(self.project) {
                Ok(approved) => setup.approved = approved,
                Err(error) => problems.push(error.to_string()),
            }
            match approvals.load_run(self.project) {
                Ok(approved) => setup.approved_run = approved,
                Err(error) => problems.push(error.to_string()),
            }
            match approvals.load_bases(self.project) {
                Ok(approved) => setup.approved_bases = approved,
                Err(error) => problems.push(error.to_string()),
            }
        }
        if let Some(library) = self.library() {
            match library.seed().and_then(|()| library.list()) {
                Ok(items) => setup.library = items,
                Err(error) => problems.push(error.to_string()),
            }
        }
        setup.problem = problems.into_iter().next();
        setup
    }
}

pub type Saved = oneshot::Receiver<bool>;

struct Finished {
    project: ProjectId,
    setup: ProjectSetup,
    saved: bool,
    told: oneshot::Sender<bool>,
}

type Job = Box<dyn FnOnce() -> Finished + Send>;

#[derive(Default)]
pub(super) struct Setups {
    home: Option<PathBuf>,
    known: HashMap<ProjectId, Arc<ProjectSetup>>,
    queued: VecDeque<Job>,
    running: bool,
    _runner: Option<Task<()>>,
}

impl Cockpit {
    pub(super) fn home(&self) -> Option<PathBuf> {
        self.setups.home.clone()
    }

    pub fn use_home(&mut self, home: PathBuf, cx: &mut Context<Self>) {
        self.sources()
            .clone()
            .update(cx, |sources, _| sources.use_home(home.clone()));
        ade_git::keep_trust_in(&home);
        self.setups.home = Some(home);
        self.forget_what_was_given_long_ago(cx);
        let projects: Vec<ProjectId> = self.state.projects().iter().map(|known| known.id).collect();
        for project in projects {
            self.refresh_setup(project, cx);
        }
    }

    pub fn setup(&self, project: ProjectId) -> Option<&Arc<ProjectSetup>> {
        self.setups.known.get(&project)
    }

    pub fn open_project(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        if self.state.project(project).is_none() {
            return;
        }
        self.turn_from_commit();
        self.view = CenterView::Project(project);
        self.look_at_the_ground(cx);
        self.refresh_setup(project, cx);
        cx.notify();
    }

    pub(super) fn look_at_the_broken_setups(&mut self, cx: &mut Context<Self>) {
        let broken: Vec<ProjectId> = self
            .setups
            .known
            .iter()
            .filter(|(_, setup)| setup.broken.is_some())
            .map(|(project, _)| *project)
            .collect();
        for project in broken {
            self.refresh_setup(project, cx);
        }
    }

    pub fn refresh_setup(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.sources()
            .clone()
            .update(cx, |sources, cx| sources.look(project, cx));
        self.change_setup(project, |_| Ok(()), cx);
    }

    pub(super) fn follow_setups(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        if !changes.contains(&Change::Projects) {
            return;
        }
        self.look_at_decisions(cx);
        if let CenterView::Project(shown) = self.view
            && self.state.project(shown).is_none()
        {
            self.view = CenterView::Home;
        }
        let known: Vec<ProjectId> = self.state.projects().iter().map(|known| known.id).collect();
        self.setups
            .known
            .retain(|project, _| known.contains(project));
        for project in known {
            if let Entry::Vacant(unknown) = self.setups.known.entry(project) {
                unknown.insert(Arc::new(ProjectSetup::default()));
                self.refresh_setup(project, cx);
            }
        }
    }

    pub fn change_checks(
        &mut self,
        project: ProjectId,
        approve: bool,
        change: impl FnOnce(&mut Gates) + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Saved {
        self.change_setup(
            project,
            move |place| {
                let mut config = place.config()?;
                let approve = approve || place.has_reviewed(&config.gates)?;
                change(&mut config.gates);
                config.gates.validate().map_err(ProjectError::Invalid)?;
                place.saves(&config)?;
                if config.gates.checks.is_empty() {
                    place.approvals()?.revoke(place.project)?;
                } else if approve {
                    place.approvals()?.approve(place.project, &config.gates)?;
                }
                Ok(())
            },
            cx,
        )
    }

    pub fn approve_checks(&mut self, project: ProjectId, seen: Gates, cx: &mut Context<Self>) {
        self.change_setup(
            project,
            move |place| {
                if place.config()?.gates != seen {
                    return Err(ProjectError::Invalid(
                        say::cockpit::checks_in_ade_config().to_owned(),
                    ));
                }
                if seen.checks.is_empty() {
                    return place.approvals()?.revoke(place.project);
                }
                place.approvals()?.approve(place.project, &seen)
            },
            cx,
        );
    }

    pub fn revoke_checks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.change_setup(
            project,
            |place| place.approvals()?.revoke(place.project),
            cx,
        );
    }

    pub fn approved_checks(&self, project: ProjectId) -> &[Check] {
        self.setup(project)
            .and_then(|setup| setup.approved.as_ref())
            .map_or(&[], |gates| gates.checks.as_slice())
    }

    pub(super) fn place(&self, project: ProjectId) -> Option<Place> {
        let known = self.state.project(project)?.root.clone();
        let demo = self.demo_ground.clone();
        Some(Place {
            home: self.setups.home.clone(),
            project,
            root: demo.as_ref().map_or(known, |ground| ground.root.clone()),
            demo,
        })
    }

    pub(super) fn change_setup(
        &mut self,
        project: ProjectId,
        work: impl FnOnce(&Place) -> Result<(), ProjectError> + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Saved {
        let (told, answer) = oneshot::channel();
        let Some(place) = self.place(project) else {
            return answer;
        };
        let job: Job = Box::new(move || {
            let failed = work(&place).err().map(|error| error.to_string());
            let saved = failed.is_none();
            let mut setup = place.load();
            setup.problem = failed.or(setup.problem);
            Finished {
                project: place.project,
                setup,
                saved,
                told,
            }
        });
        self.setups.queued.push_back(job);
        if self.setups.running {
            return answer;
        }
        self.setups.running = true;
        self.setups._runner = Some(cx.spawn(async move |this, cx| {
            loop {
                let next = this.update(cx, |this, _| {
                    let job = this.setups.queued.pop_front();
                    this.setups.running = job.is_some();
                    job
                });
                let Ok(Some(job)) = next else {
                    break;
                };
                let done = cx.background_spawn(async move { job() }).await;
                let applied = this.update(cx, |this, cx| {
                    if this.state.project(done.project).is_some() {
                        this.setups.known.insert(done.project, Arc::new(done.setup));
                        cx.notify();
                    }
                });
                let _ = done.told.send(done.saved);
                if applied.is_err() {
                    break;
                }
            }
        }));
        answer
    }
}
