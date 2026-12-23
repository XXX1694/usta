use std::fs;
use std::path::{Path, PathBuf};

use ade_core::EventBus;
use ade_ui::cockpit::Cockpit;
use ade_ui::history::{Kept, settle};
use ade_ui::storage::Keeper;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use super::{cockpit, frame, open_on, wait_until};

pub struct Stand {
    pub runtime: Runtime,
    pub folder: TempDir,
    pub bus: EventBus,
    pub kept: Kept,
    pub cockpit: Entity<Cockpit>,
}

impl Stand {
    pub fn file(&self) -> PathBuf {
        self.folder.path().join("usta.db")
    }

    pub fn opens(&self, cx: &mut VisualTestContext) {
        let keeper = Keeper::new(self.runtime.handle(), self.bus.clone(), self.file());
        let opened = self.runtime.block_on(keeper.open());
        cx.update(|window, cx| settle(&self.cockpit, opened, keeper, &self.kept, window, cx));
        frame(cx);
    }

    pub fn headline(&self, cx: &mut VisualTestContext) -> Option<String> {
        self.cockpit.read_with(cx, |cockpit, _| {
            let fault = cockpit.fault_of_history()?;
            Some(fault.headline().to_owned())
        })
    }

    pub fn waits_for_the_history(&self, cx: &mut VisualTestContext) {
        wait_until(cx, "the history to open", |cx| self.headline(cx).is_none());
        frame(cx);
    }
}

pub fn stand(cx: &mut TestAppContext) -> (Stand, &mut VisualTestContext) {
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let stand = Stand {
        runtime: Runtime::new().unwrap(),
        folder: TempDir::new().unwrap(),
        bus,
        kept: Kept::default(),
        cockpit: cockpit(&shell, cx),
    };
    (stand, cx)
}

pub fn files(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".db"))
        .collect();
    names.sort_unstable();
    names
}
