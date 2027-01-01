use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventBus, Project, ProjectId, SessionId, Store, TaskSession, time,
};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};

use ade_ui::cockpit::GroupKey;
use ade_ui::{Shell, ids};

use super::wakeups::pass;
use super::{cockpit, feed, frame, open_on, project, session};

pub const MENU: &str = "popup-menu";
pub const RENAME: usize = 0;
pub const BESIDE: usize = 2;
pub const COPY_LINK: usize = 5;
pub const ACT: usize = 7;
pub const ARCHIVE: usize = 8;
pub const DELETE: usize = 10;
pub const UNARCHIVE: usize = 7;
const ROOM_IS_THERE: usize = 30;

pub struct Kept {
    folder: tempfile::TempDir,
    pub store: Arc<Store>,
    pub project: Project,
    pub ended: Vec<TaskSession>,
}

pub fn kept(count: usize) -> Kept {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let harbor = project("harbor_app");
    store.upsert_project(&harbor).unwrap();
    let ended: Vec<TaskSession> = (0..count)
        .map(|age| {
            let mut ended = session(&harbor, &format!("Old task {age}"), AgentStatus::Done);
            ended.updated_at = time::now() - chrono::Duration::hours(age as i64 + 1);
            store.upsert_session(&ended).unwrap();
            ended
        })
        .collect();
    Kept {
        folder,
        store: Arc::new(store),
        project: harbor,
        ended,
    }
}

impl Kept {
    pub fn a_way_back(&self) -> PathBuf {
        let taken = time::now() - chrono::Duration::days(1);
        let schema = self.store.schema_version().unwrap() - 1;
        let when = taken.format("%Y%m%d-%H%M%S-%3f");
        let copies = self.folder.path().join("copies");
        std::fs::create_dir_all(&copies).unwrap();
        let copy = copies.join(format!("usta-v{schema}-{when}.db"));
        std::fs::copy(self.folder.path().join("usta.db"), &copy).unwrap();
        copy
    }

    pub fn loses(&self, table: &str) {
        let done = std::process::Command::new("/usr/bin/sqlite3")
            .arg(self.folder.path().join("usta.db"))
            .arg(format!("DROP TABLE {table};"))
            .status();
        assert!(done.unwrap().success());
    }
}

pub fn open<'a>(
    cx: &'a mut TestAppContext,
    kept: &Kept,
    live: &[&TaskSession],
) -> (Entity<Shell>, &'a mut VisualTestContext) {
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    let view = cockpit(&shell, cx);
    view.update(cx, |view, cx| view.use_store(kept.store.clone(), cx));
    let mut events = vec![BusEvent::Project(Arc::new(kept.project.clone()))];
    for session in live {
        kept.store.upsert_session(session).unwrap();
        events.push(BusEvent::Session(Arc::new((*session).clone())));
    }
    feed(&shell, cx, events);
    view.update(cx, |view, cx| view.use_store(kept.store.clone(), cx));
    frame(cx);
    (shell, cx)
}

pub fn click(cx: &mut VisualTestContext, id: ElementId) {
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

pub fn projects(cx: &mut VisualTestContext) {
    let are_called = cx.update(|window, _| window.try_find(ids::PROJECTS_POPOVER).is_some());
    if !are_called {
        click(cx, ids::STRIP_PROJECTS.into());
        frame(cx);
    }
}

pub fn unfold(cx: &mut VisualTestContext, project: ProjectId) {
    projects(cx);
    cx.update(|window, cx| window.hover(ids::sidebar_project(project), cx));
    frame(cx);
    let way = ids::earlier(project, false);
    let leads = cx.update(|window, _| {
        let way = window.try_find(way.clone());
        way.is_some_and(|way| way.visible())
    });
    match leads {
        true => turn(cx, way),
        false => turn(cx, ids::sidebar_group(GroupKey::Project(project))),
    }
}

pub fn turn(cx: &mut VisualTestContext, id: ElementId) {
    click(cx, id);
    pass(ROOM_IS_THERE, cx);
}

pub fn choose(cx: &mut VisualTestContext, row: SessionId, item: usize) {
    projects(cx);
    cx.update(|window, cx| window.right_click(ids::sidebar_session(row), cx));
    frame(cx);
    cx.update(|window, cx| window.within(MENU).click(item, cx));
    frame(cx);
}

pub fn listed(cx: &mut VisualTestContext, id: SessionId) -> bool {
    projects(cx);
    cx.update(|window, _| window.try_find(ids::sidebar_session(id)).is_some())
}

pub fn call_the_projects(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |cockpit, cx| {
        if !cockpit.projects_open() {
            cockpit.toggle_projects(cx);
        }
    });
    frame(cx);
    frame(cx);
}

pub fn send_the_projects_away(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |cockpit, cx| cockpit.close_projects(cx));
    frame(cx);
}
