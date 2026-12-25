use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentKind, EventBus, Project, SessionId, WindowId};
use ade_host::{Link, Place};
use ade_ui::cockpit::{Choices, Cockpit};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tokio::runtime::{Builder, Runtime};

use crate::support::{cockpit, open, use_plain_shell, wait_until};

const NEVER: Duration = Duration::from_secs(3_600);

struct Far {
    folder: tempfile::TempDir,
    runtime: Runtime,
    place: Place,
}

impl Far {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let place = Place::of(folder.path());
        std::fs::create_dir_all(&place.folder).unwrap();
        let own = place.clone();
        runtime.spawn(
            async move { ade_host::run(&own, None, EventBus::default(), NEVER, || {}).await },
        );
        while !place.socket.exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
        Self {
            folder,
            runtime,
            place,
        }
    }

    fn link(&self) -> Arc<Link> {
        let nobody = "/nowhere/usta-host".into();
        let place = self.place.clone();
        Arc::new(Link::begins(
            self.runtime.handle(),
            place,
            nobody,
            WindowId::new(),
            None,
        ))
    }
}

fn screen_of(view: &Entity<Cockpit>, id: SessionId, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        let terminals = view.terminals().read(cx);
        let tab = terminals.tabs(id).first();
        tab.and_then(|tab| tab.view.read(cx).screen_text())
            .unwrap_or_default()
    })
}

fn lives(process: &str) -> bool {
    let told = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", process])
        .output()
        .unwrap();
    !told.stdout.is_empty()
}

#[gpui_kit::test]
fn a_shell_of_the_window_runs_at_the_host_and_ends_with_its_tab(cx: &mut TestAppContext) {
    let far = Far::new();
    cx.executor().allow_parking();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let view = cockpit(&shell, cx);
    let terminals = view.read_with(cx, |view, _| view.terminals().clone());
    terminals.update(cx, |terminals, _| terminals.live_at(far.link()));
    let folder = far.folder.path().to_owned();
    let id = cx
        .update(|window, cx| {
            view.update(cx, |view, cx| {
                let project = view.register_project(Project::new("harbor_app", folder), cx);
                view.start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
            })
        })
        .unwrap();
    wait_until(cx, "the shell to run", |cx| {
        terminals.read_with(cx, |terminals, cx| terminals.running_in(id, cx) == 1)
    });
    let tab = terminals.read_with(cx, |terminals, _| terminals.tabs(id)[0].id);
    terminals.update(cx, |terminals, cx| {
        let view = terminals.tab(id, tab).unwrap().view.clone();
        view.update(cx, |view, cx| {
            view.type_text("echo \"runs as $$ .\"\r", cx);
        });
    });
    wait_until(cx, "the shell to answer", |cx| {
        let text = screen_of(&view, id, cx);
        text.lines()
            .any(|line| line.starts_with("runs as ") && !line.contains('$'))
    });
    let text = screen_of(&view, id, cx);
    let line = text.lines().find(|line| line.starts_with("runs as "));
    let process = line.unwrap().split(' ').nth(2).unwrap().to_owned();
    assert!(lives(&process));

    terminals.update(cx, |terminals, cx| terminals.close(id, tab, cx));
    wait_until(cx, "the shell to be gone", |_| !lives(&process));
}
