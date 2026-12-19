use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::ProjectId;
use ade_project::{
    Approvals, Check, Config, Document, Draft, Gates, Kit, KitItem, KitKind, ProjectError, Run,
    Standing, Suggestion, drafts, standing, suggest,
};
use gpui_kit::{AppContext as _, Context, Task};

use super::{CenterView, Change, Cockpit};

const CHANGED_MEANWHILE: &str =
    "The checks in .ade/config.toml changed while you were looking. Read them again.";
const NO_HOME: &str = "Usta's data folder is not available, so checks cannot be approved.";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectSetup {
    pub config: Config,
    pub approved: Option<Gates>,
    pub approved_run: Option<Run>,
    pub suggestion: Suggestion,
    pub kit: Vec<KitItem>,
    pub library: Vec<KitItem>,
    pub problem: Option<String>,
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
}

impl Place {
    fn kit(&self) -> Kit {
        Kit::of_project(&self.root)
    }

    fn library(&self) -> Option<Kit> {
        self.home.as_deref().map(Kit::library)
    }

    pub(super) fn approvals(&self) -> Result<Approvals, ProjectError> {
        self.home
            .as_deref()
            .map(Approvals::at)
            .ok_or_else(|| ProjectError::Invalid(NO_HOME.to_owned()))
    }

    pub(super) fn config(&self) -> Result<Config, ProjectError> {
        Ok(Config::load(&self.root)?.unwrap_or_default())
    }

    fn load(&self) -> ProjectSetup {
        let mut setup = ProjectSetup::default();
        let mut problems = Vec::new();
        match Config::load(&self.root) {
            Ok(config) => setup.config = config.unwrap_or_default(),
            Err(error) => problems.push(error.to_string()),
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

type Job = Box<dyn FnOnce() -> (ProjectId, ProjectSetup) + Send>;

#[derive(Default)]
pub(super) struct Setups {
    home: Option<PathBuf>,
    known: HashMap<ProjectId, Arc<ProjectSetup>>,
    queued: VecDeque<Job>,
    running: bool,
    _runner: Option<Task<()>>,
}

impl Cockpit {
    pub fn use_home(&mut self, home: PathBuf, cx: &mut Context<Self>) {
        self.setups.home = Some(home);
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
        self.view = CenterView::Project(project);
        self.refresh_setup(project, cx);
        cx.notify();
    }

    pub fn refresh_setup(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.change_setup(project, |_| Ok(()), cx);
    }

    pub(super) fn follow_setups(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        if !changes.contains(&Change::Projects) {
            return;
        }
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

    pub fn save_checks(
        &mut self,
        project: ProjectId,
        gates: Gates,
        approve: bool,
        cx: &mut Context<Self>,
    ) {
        self.change_setup(
            project,
            move |place| {
                gates.validate().map_err(ProjectError::Invalid)?;
                let mut config = place.config()?;
                config.gates = gates;
                config.save(&place.root)?;
                if config.gates.checks.is_empty() {
                    place.approvals()?.revoke(place.project)?;
                } else if approve {
                    place.approvals()?.approve(place.project, &config.gates)?;
                }
                Ok(())
            },
            cx,
        );
    }

    pub fn approve_checks(&mut self, project: ProjectId, seen: Gates, cx: &mut Context<Self>) {
        self.change_setup(
            project,
            move |place| {
                if place.config()?.gates != seen {
                    return Err(ProjectError::Invalid(CHANGED_MEANWHILE.to_owned()));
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

    pub fn add_from_library(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.change_setup(
            project,
            move |place| match place.library() {
                Some(library) => library.copy_into(kind, &name, &place.kit()),
                None => Ok(()),
            },
            cx,
        );
    }

    pub fn remove_from_kit(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.change_setup(project, move |place| place.kit().remove(kind, &name), cx);
    }

    pub fn save_kit_items(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        documents: Vec<Document>,
        replaced: Option<String>,
        keep_in_library: bool,
        cx: &mut Context<Self>,
    ) {
        self.change_setup(
            project,
            move |place| {
                let kit = place.kit();
                match (&replaced, documents.first()) {
                    (Some(old), Some(new)) => kit.rename(kind, old, &new.name)?,
                    _ => {
                        if let Some(known) = documents.iter().find(|new| kit.has(kind, &new.name)) {
                            return Err(ProjectError::Invalid(format!(
                                "a {} named {} already exists",
                                kind.label(),
                                known.name
                            )));
                        }
                    }
                }
                for document in &documents {
                    kit.write(kind, document)?;
                    if let Some(library) = place.library().filter(|_| keep_in_library) {
                        library.write(kind, document)?;
                    }
                }
                Ok(())
            },
            cx,
        );
    }

    pub fn read_kit_item(
        &self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        from_library: bool,
        cx: &mut Context<Self>,
    ) -> Task<Result<Document, String>> {
        let place = self.place(project);
        cx.background_spawn(async move {
            let place = place.ok_or_else(|| "The project is gone.".to_owned())?;
            let kit = if from_library {
                place.library().ok_or_else(|| NO_HOME.to_owned())?
            } else {
                place.kit()
            };
            kit.read(kind, &name).map_err(|error| error.to_string())
        })
    }

    pub fn prompt_drafts(
        &self,
        project: ProjectId,
        folder: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<Vec<Draft>, String>> {
        let taken: Vec<String> = self
            .setup(project)
            .map(|setup| {
                setup
                    .kit
                    .iter()
                    .filter(|item| item.kind == KitKind::Skill)
                    .map(|item| item.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        cx.background_spawn(
            async move { drafts(&folder, &taken).map_err(|error| error.to_string()) },
        )
    }

    pub fn approved_checks(&self, project: ProjectId) -> &[Check] {
        self.setup(project)
            .and_then(|setup| setup.approved.as_ref())
            .map_or(&[], |gates| gates.checks.as_slice())
    }

    fn place(&self, project: ProjectId) -> Option<Place> {
        let root = self.state.project(project)?.root.clone();
        Some(Place {
            home: self.setups.home.clone(),
            project,
            root,
        })
    }

    pub(super) fn change_setup(
        &mut self,
        project: ProjectId,
        work: impl FnOnce(&Place) -> Result<(), ProjectError> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(place) = self.place(project) else {
            return;
        };
        let job: Job = Box::new(move || {
            let failed = work(&place).err().map(|error| error.to_string());
            let mut setup = place.load();
            if failed.is_some() {
                setup.problem = failed;
            }
            (place.project, setup)
        });
        self.setups.queued.push_back(job);
        if self.setups.running {
            return;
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
                let (project, setup) = cx.background_spawn(async move { job() }).await;
                let applied = this.update(cx, |this, cx| {
                    if this.state.project(project).is_some() {
                        this.setups.known.insert(project, Arc::new(setup));
                        cx.notify();
                    }
                });
                if applied.is_err() {
                    break;
                }
            }
        }));
    }
}
