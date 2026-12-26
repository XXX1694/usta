use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{EventBus, WindowId};
use ade_host::{Link, Place};
use ade_ui::cockpit::Cockpit;
use ade_ui::history::{Kept, settle};
use ade_ui::storage::Keeper;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use super::{Shell, cockpit, frame, open_on, wait_until};

const NEVER: Duration = Duration::from_secs(3_600);

pub struct Stand {
    pub runtime: Runtime,
    pub folder: TempDir,
    pub bus: EventBus,
    pub kept: Kept,
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
    pub host: Option<Arc<Link>>,
}

impl Stand {
    pub fn file(&self) -> PathBuf {
        self.folder.path().join("usta.db")
    }

    pub fn opens(&self, cx: &mut VisualTestContext) {
        if let Some(host) = self.host.clone() {
            let terminals = self.cockpit.read_with(cx, |it, _| it.terminals().clone());
            terminals.update(cx, |terminals, _| terminals.live_at(host));
        }
        let keeper = Keeper::new(self.runtime.handle(), self.bus.clone(), self.file())
            .at_the_host(self.host.clone());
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
        shell,
        host: None,
    };
    (stand, cx)
}

impl Stand {
    pub fn data(&self) -> PathBuf {
        self.folder.path().join("data")
    }

    fn place(&self) -> Place {
        Place::of(&self.data()).keeping(&self.file())
    }

    fn links(&mut self) {
        self.host = Some(Arc::new(Link::begins(
            self.runtime.handle(),
            self.place(),
            "/nowhere/usta-host".into(),
            WindowId::new(),
            Some(&self.bus),
        )));
    }
}

pub fn the_next_window(last: Stand, cx: &mut VisualTestContext) -> (Stand, &mut VisualTestContext) {
    let Stand {
        runtime, folder, ..
    } = last;
    cx.update(|window, _| window.remove_window());
    cx.run_until_parked();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(&mut cx.cx, &bus);
    let mut stand = Stand {
        runtime,
        folder,
        bus,
        kept: Kept::default(),
        cockpit: cockpit(&shell, cx),
        shell,
        host: None,
    };
    stand.links();
    (stand, cx)
}

pub fn stand_at_a_host(cx: &mut TestAppContext) -> (Stand, &mut VisualTestContext) {
    stand_at_a_host_with(cx, |_| {})
}

pub fn stand_at_a_host_with(
    cx: &mut TestAppContext,
    is_there_before: impl FnOnce(&Stand),
) -> (Stand, &mut VisualTestContext) {
    let (mut stand, cx) = stand(cx);
    is_there_before(&stand);
    let place = stand.place();
    fs::create_dir_all(&place.folder).unwrap();
    let own = place.clone();
    let bus = EventBus::default();
    stand
        .runtime
        .spawn(async move { ade_host::run(&own, None, bus, NEVER, || {}).await });
    stand.links();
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
