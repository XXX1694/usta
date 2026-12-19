use std::path::PathBuf;

use ade_core::ProjectId;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::notification::Notification;
use gpui_kit::{App, AppContext as _, Entity, PathPromptOptions, Task, Window};

use crate::cockpit::Cockpit;

const REMOVE_NOTE: &str =
    "Its sessions and their history leave Usta. The files on disk stay as they are.";

pub fn pick(
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
    then: impl FnOnce(ProjectId, &mut Window, &mut App) + 'static,
) {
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
            Err(error) => window.push_notification(Notification::error(error.to_string()), cx),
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
    let Some(name) = cockpit
        .read(cx)
        .state()
        .project(project)
        .map(|project| project.name.clone())
    else {
        return;
    };
    let cockpit = cockpit.clone();
    window.open_alert_dialog(cx, move |alert, _, _| {
        let cockpit = cockpit.clone();
        alert
            .confirm()
            .title(format!("Remove {name} from Usta?"))
            .description(REMOVE_NOTE)
            .ok_text("Remove")
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.remove_project(project, cx));
                true
            })
    });
}
