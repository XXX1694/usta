use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentKind, EventBus, Project, SessionId, WindowId};
use ade_host::{Link, Place};
use ade_ui::cockpit::{Choices, Cockpit};
use ade_ui::terminals::SETUP_TAB;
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

fn opens<'a>(
    far: &Far,
    cx: &'a mut TestAppContext,
) -> (Entity<Cockpit>, SessionId, &'a mut VisualTestContext) {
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
    (view, id, cx)
}

fn process_in(text: &str) -> Option<String> {
    let mut answers = text.split("runs as ").skip(1);
    answers.find_map(|rest| {
        let process = rest.split(' ').next()?;
        process.parse::<u32>().is_ok().then(|| process.to_owned())
    })
}

#[test]
fn an_answer_is_found_also_behind_a_prompt_that_came_late() {
    let typed = "echo \"runs as $$ .\"";
    let early = format!("$ {typed}\nruns as 48079 .\n$ ");
    let late = format!("{typed}\n$ runs as 53192 .\n$ ");
    assert_eq!(process_in(&early).as_deref(), Some("48079"));
    assert_eq!(process_in(&late).as_deref(), Some("53192"));
    assert_eq!(process_in(typed), None, "that is only what was typed");
}

#[gpui_kit::test]
fn a_shell_of_the_window_runs_at_the_host_and_ends_with_its_tab(cx: &mut TestAppContext) {
    let far = Far::new();
    let (view, id, cx) = opens(&far, cx);
    let terminals = view.read_with(cx, |view, _| view.terminals().clone());
    let tab = terminals.read_with(cx, |terminals, _| terminals.tabs(id)[0].id);
    terminals.update(cx, |terminals, cx| {
        let view = terminals.tab(id, tab).unwrap().view.clone();
        view.update(cx, |view, cx| {
            view.type_text("echo \"runs as $$ .\"\r", cx);
        });
    });
    wait_until(cx, "the shell to answer", |cx| {
        process_in(&screen_of(&view, id, cx)).is_some()
    });
    let process = process_in(&screen_of(&view, id, cx)).unwrap();
    assert!(lives(&process));

    terminals.update(cx, |terminals, cx| terminals.close(id, tab, cx));
    wait_until(cx, "the shell to be gone", |_| !lives(&process));
}

#[gpui_kit::test]
fn a_line_that_is_run_again_ends_the_one_before(cx: &mut TestAppContext) {
    let far = Far::new();
    let (view, id, cx) = opens(&far, cx);
    let terminals = view.read_with(cx, |view, _| view.terminals().clone());
    let folder = far.folder.path().to_owned();
    let runs = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            terminals.update(cx, |terminals, cx| {
                let line = "echo \"runs as $$ .\"; sleep 600";
                terminals.run_line(id, &folder, SETUP_TAB, line, window, cx);
            });
        });
    };
    let says = |cx: &mut VisualTestContext| {
        terminals.read_with(cx, |terminals, cx| {
            let tab = terminals.named(id, SETUP_TAB)?;
            process_in(&tab.view.read(cx).screen_text()?)
        })
    };
    runs(cx);
    wait_until(cx, "the first to run", |cx| says(cx).is_some());
    let first = says(cx).unwrap();
    runs(cx);
    wait_until(cx, "the second to run", |cx| {
        says(cx).is_some_and(|process| process != first)
    });
    wait_until(cx, "the first to be gone", |_| !lives(&first));
    assert!(lives(&says(cx).unwrap()));
}
