use std::path::Path;
use std::sync::Arc;

use ade_core::{Project, ProjectId};
use ade_project::{Approvals, Config, Gates};
use ade_ui::cockpit::{Cockpit, ProjectSetup};
use ade_ui::project::ProjectTab;
use ade_ui::{ProjectView, Shell};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, VisualTestContext};
use tempfile::TempDir;

use super::{cockpit, frame};

pub struct Desk {
    pub home: TempDir,
    pub folder: TempDir,
    pub cockpit: Entity<Cockpit>,
    pub view: Entity<ProjectView>,
    pub project: ProjectId,
}

impl Desk {
    pub fn setup(&self, cx: &mut VisualTestContext) -> Arc<ProjectSetup> {
        self.cockpit
            .read_with(cx, |cockpit, _| cockpit.setup(self.project).cloned())
            .expect("the project has a setup")
    }

    pub fn config(&self) -> Config {
        Config::load(self.folder.path())
            .unwrap()
            .unwrap_or_default()
    }

    pub fn approved(&self) -> Option<Gates> {
        Approvals::at(self.home.path()).load(self.project).unwrap()
    }

    pub fn show(&self, tab: ProjectTab, cx: &mut VisualTestContext) {
        self.view.update(cx, |view, cx| view.show(tab, cx));
        frame(cx);
    }

    pub fn file(&self, path: &str) -> String {
        std::fs::read_to_string(self.folder.path().join(path)).unwrap_or_default()
    }
}

fn rust_project(folder: &Path) {
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(folder.join("Cargo.toml"), "[package]\nname = \"harbor\"\n").unwrap();
    std::fs::write(folder.join("src/main.rs"), "fn main() {}\n").unwrap();
}

pub fn desk(
    shell: &Entity<Shell>,
    prepare: impl FnOnce(&Path),
    cx: &mut VisualTestContext,
) -> Desk {
    let (home, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    rust_project(folder.path());
    prepare(folder.path());
    let cockpit = cockpit(shell, cx);
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home.path().to_path_buf(), cx);
        let project = cockpit.register_project(Project::new("harbor", folder.path()), cx);
        cockpit.open_project(project, cx);
        project
    });
    frame(cx);
    Desk {
        home,
        folder,
        cockpit,
        view,
        project,
    }
}

pub fn typed(id: impl Into<gpui_kit::ElementId>, text: &str, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| {
        window.click(id, cx);
        window.input(text, cx);
    });
    frame(cx);
}

pub fn click(id: impl Into<gpui_kit::ElementId>, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

pub fn choose(menu: impl Into<gpui_kit::ElementId>, item: usize, cx: &mut VisualTestContext) {
    click(menu, cx);
    for key in std::iter::repeat_n("down", item).chain(["enter"]) {
        cx.update(|window, cx| window.press(key, cx));
        frame(cx);
    }
}
