use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use ade_bridge::{Forwarder, Health, Installer};
use ade_core::{Project, ProjectId};
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids, projects};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use super::{cockpit, frame, open};

pub const LATER: Duration = Duration::from_secs(4);

pub struct Stand {
    _base: TempDir,
    pub base: PathBuf,
    pub cockpit: Entity<Cockpit>,
}

impl Stand {
    pub fn folder(&self, name: &str) -> PathBuf {
        let folder = self.base.join(name);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    pub fn add(&self, root: &Path, cx: &mut VisualTestContext) -> ProjectId {
        let project = Project::new(root.file_name().unwrap().to_string_lossy(), root.to_owned());
        let id = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.register_project(project, cx));
        frame(cx);
        id
    }

    pub fn bring(&self, root: &Path, cx: &mut VisualTestContext) {
        let then: projects::Then = Rc::new(|_, _, _| {});
        cx.update(|window, cx| {
            projects::bring(&self.cockpit, root.to_owned(), then, window, cx).detach();
        });
        frame(cx);
    }

    pub fn show(&self, project: ProjectId, cx: &mut VisualTestContext) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_project(project, cx));
        frame(cx);
    }

    pub fn said(&self, project: ProjectId, cx: &mut VisualTestContext) -> Option<(String, String)> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let fault = cockpit.fault_of_project(project)?;
            Some((fault.headline().to_owned(), fault.advice().to_owned()))
        })
    }

    pub fn health(&self, project: ProjectId, cx: &mut VisualTestContext) -> Option<Health> {
        self.cockpit
            .read_with(cx, |cockpit, _| cockpit.hook_health(project))
    }
}

pub fn stand(cx: &mut TestAppContext) -> (Stand, Entity<Shell>, &mut VisualTestContext) {
    let base = TempDir::new().unwrap();
    let place = base.path().canonicalize().unwrap();
    let home = place.join("usta-data");
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    let installer = Installer::new(Forwarder::at(&home)).respecting(home.join("no-settings"));
    cockpit.update(cx, |cockpit, cx| cockpit.use_hooks(installer, cx));
    let stand = Stand {
        _base: base,
        base: place,
        cockpit,
    };
    (stand, shell, cx)
}

pub fn later(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(LATER);
    frame(cx);
}

pub fn allow(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
}

pub fn asked(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::QUESTION_ANSWER).is_some())
}
