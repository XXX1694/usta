use std::path::PathBuf;

use ade_core::ProjectId;
use gpui_kit::{App, AppContext as _, Entity, PathPromptOptions, Task, Window};

use crate::cockpit::Cockpit;
use crate::demo;
use crate::dialogs::{Question, Weight, ask};
use crate::toasts::{self, Toast};

const REMOVE: &str = "Remove project";
const REMOVE_NOTE: &str =
    "Its sessions and their history are deleted from Usta. The files on disk stay.";

fn removal_note(running: usize) -> String {
    match running {
        0 => REMOVE_NOTE.to_owned(),
        1 => format!("One terminal is still running and will be stopped. {REMOVE_NOTE}"),
        many => format!("{many} terminals are still running and will be stopped. {REMOVE_NOTE}"),
    }
}

pub fn pick(
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
    then: impl FnOnce(ProjectId, &mut Window, &mut App) + 'static,
) {
    if demo::refuses(window, cx) {
        return;
    }
    let chosen = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some("Add project".into()),
    });
    let cockpit = cockpit.clone();
    window
        .spawn(cx, async move |cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(root) = paths.into_iter().next() else {
                return;
            };
            cx.update(|window, cx| add(&cockpit, root, window, cx, then).detach())
                .ok();
        })
        .detach();
}

fn begins(cockpit: &Entity<Cockpit>, project: ProjectId, window: &mut Window, cx: &mut App) {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.choose_first_project(project, cx);
        cockpit.begin_when_ready(window, cx);
    });
}

pub fn pick_to_begin(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let arriving = cockpit.read(cx).is_arriving();
    let chooser = cockpit.clone();
    pick(cockpit, window, cx, move |project, window, cx| {
        if arriving {
            begins(&chooser, project, window, cx);
        }
    });
}

pub fn begin(cockpit: &Entity<Cockpit>, root: PathBuf, window: &mut Window, cx: &mut App) {
    if demo::refuses(window, cx) {
        return;
    }
    let chooser = cockpit.clone();
    add(cockpit, root, window, cx, move |project, window, cx| {
        begins(&chooser, project, window, cx);
    })
    .detach();
}

pub fn add(
    cockpit: &Entity<Cockpit>,
    root: PathBuf,
    window: &mut Window,
    cx: &mut App,
    then: impl FnOnce(ProjectId, &mut Window, &mut App) + 'static,
) -> Task<()> {
    let detect = cx.background_spawn(async move { ade_project::profile(&root) });
    let cockpit = cockpit.clone();
    window.spawn(cx, async move |cx| {
        let detected = detect.await;
        cx.update(|window, cx| match detected {
            Ok(project) => {
                let id = cockpit.update(cx, |cockpit, cx| cockpit.register_project(project, cx));
                then(id, window, cx);
            }
            Err(error) => toasts::push(Toast::error(error.to_string()), window, cx),
        })
        .ok();
    })
}

pub fn confirm_removal(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cockpit.read(cx);
    let Some(name) = view
        .state()
        .project(project)
        .map(|project| project.name.clone())
    else {
        return;
    };
    let terminals = view.terminals().read(cx);
    let running = view
        .state()
        .sessions()
        .iter()
        .filter(|session| session.project_id == Some(project))
        .map(|session| terminals.running_in(session.id, cx))
        .sum::<usize>();
    let question = Question {
        title: format!("Remove {name} from Usta?").into(),
        note: removal_note(running).into(),
        answer: REMOVE,
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.remove_project(project, cx));
    });
}
