use std::fs;
use std::sync::Arc;

use ade_bridge::{Forwarder, Health, Installer};
use ade_core::{AgentKind, BusEvent, Project, ProjectId};
use ade_project::settings_file;
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};
use serde_json::Value;

use crate::farewell::{asked_with, settings_shown};
use crate::support::settings::click;
use crate::support::stand::{Stand, later, stand};
use crate::support::{feed, frame, wait_until};
use crate::wiped_hooks::{agent, begins, commands, is_ready};

pub const WROTE: &str =
    "Usta made .claude/settings.local.json for itself, and git does not see it.";

pub fn beside(stand: &Stand) -> Installer {
    Installer::new(Forwarder::at(&stand.base.join("usta-data")))
}

pub fn said_at(id: &'static str, cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        Some(found.label().unwrap_or_default().to_owned())
    })
}

pub fn taken_out(stand: &Stand, cx: &mut VisualTestContext) -> usize {
    let cockpit = &stand.cockpit;
    cockpit.read_with(cx, |cockpit, _| cockpit.projects_taken_out())
}

pub fn leaves_all(stand: &Stand, count: usize, cx: &mut VisualTestContext) {
    settings_shown(stand, cx);
    click(ids::SETTINGS_LEAVE, cx);
    click(ids::QUESTION_ANSWER, cx);
    wait_until(cx, "Usta to be out of the projects", |cx| {
        taken_out(stand, cx) == count
    });
}

pub fn is_installed(stand: &Stand, project: ProjectId, cx: &mut VisualTestContext) {
    wait_until(cx, "the hooks to be installed", |cx| {
        stand.health(project, cx) == Some(Health::Installed)
    });
}

#[gpui_kit::test]
fn a_claude_begun_after_usta_was_taken_out_is_heard_and_writes_nothing(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let agent = agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    let shop = stand.add(&root, cx);
    is_installed(&stand, shop, cx);
    leaves_all(&stand, 1, cx);
    assert!(!root.join(".claude").exists());

    let id = begins(&stand, shop, AgentKind::Claude, cx);
    is_ready(&shell, id, cx);
    later(cx);

    assert_eq!(
        agent.found(),
        Value::Null,
        "no file stood there at its start"
    );
    let given = agent.given();
    assert_eq!(commands(&given, "PreToolUse").len(), 4, "{given}");
    assert!(!root.join(".claude").exists(), "and none came after it");
    assert_eq!(stand.health(shop, cx), Some(Health::Missing));
    let offers = cx.update(|window, _| window.try_find(ids::SESSION_INSTALL_HOOKS).is_some());
    assert!(
        !offers,
        "Usta hears this session, so it says nothing of hooks"
    );
}

#[gpui_kit::test]
fn a_terminal_begun_after_a_new_start_leaves_the_project_as_the_person_left_it(
    cx: &mut TestAppContext,
) {
    let (stand, shell, cx) = stand(cx);
    agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    let before_this_start = beside(&stand);
    before_this_start.install(&root).unwrap();
    before_this_start.goes_out_of(&root).unwrap();
    let known = Project::new("shop", &root);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(known.clone()))]);

    let id = begins(&stand, known.id, AgentKind::Shell, cx);
    is_ready(&shell, id, cx);
    wait_until(cx, "the window to know of the leave", |cx| {
        taken_out(&stand, cx) == 1
    });
    later(cx);

    assert!(
        !root.join(".claude").exists(),
        "the word of the person holds"
    );
    assert_eq!(stand.health(known.id, cx), Some(Health::Missing));
}

#[gpui_kit::test]
fn a_file_that_went_with_a_leave_elsewhere_is_not_taken_for_a_wiped_one(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let shop = stand.add(&root, cx);
    is_installed(&stand, shop, cx);

    beside(&stand).goes_out_of(&root).unwrap();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.look_at_the_ground(cx));
    wait_until(cx, "the window to see that the file is gone", |cx| {
        stand.health(shop, cx) == Some(Health::Missing)
    });

    assert!(!root.join(".claude").exists());
    assert_eq!(taken_out(&stand, cx), 1);
}

#[gpui_kit::test]
fn settings_say_where_usta_stays_out_and_install_the_hooks_again(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, blog) = (stand.folder("shop"), stand.folder("blog"));
    let known = [stand.add(&shop, cx), stand.add(&blog, cx)];
    settings_shown(&stand, cx);
    assert_eq!(said_at(ids::SETTINGS_INSTALL_AGAIN, cx), None);

    leaves_all(&stand, 2, cx);
    assert!(!settings_file(&shop).exists() && !settings_file(&blog).exists());
    let row = ids::setting_name("Projects Usta was taken out of");
    let told = cx.update(|window, _| window.find(row).description().map(str::to_owned));
    assert_eq!(
        told.as_deref(),
        Some(
            "2 projects. Usta writes nothing into them by itself, keeps no files to go back to \
             and does not hear a claude typed in their terminals."
        )
    );

    click(ids::SETTINGS_INSTALL_AGAIN, cx);
    for project in known {
        is_installed(&stand, project, cx);
    }

    assert!(settings_file(&shop).exists() && settings_file(&blog).exists());
    assert_eq!(taken_out(&stand, cx), 0);
    frame(cx);
    assert_eq!(said_at(ids::SETTINGS_INSTALL_AGAIN, cx), None);
}

#[gpui_kit::test]
fn the_page_of_a_new_project_says_once_what_usta_wrote_into_it(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let root = stand.folder("shop");
    fs::create_dir_all(root.join(".git/info")).unwrap();
    let shop = stand.add(&root, cx);
    is_installed(&stand, shop, cx);

    stand.show(shop, cx);
    assert_eq!(said_at(ids::PROJECT_USTA_WROTE, cx).as_deref(), Some(WROTE));
    assert!(settings_file(&root).is_file());
    let hidden = fs::read_to_string(root.join(".git/info/exclude")).unwrap();
    assert_eq!(
        hidden, ".claude/settings.local.json\n",
        "what it says is so"
    );
    frame(cx);
    assert!(
        said_at(ids::PROJECT_USTA_WROTE, cx).is_some(),
        "it stays while looked at"
    );
    let page = shell.read_with(cx, |shell, _| shell.project().clone());
    page.update(cx, |page, cx| page.show(ProjectTab::Checks, cx));
    frame(cx);
    assert_eq!(
        said_at(ids::PROJECT_USTA_WROTE, cx),
        None,
        "it is said once"
    );

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    stand.show(shop, cx);
    assert_eq!(said_at(ids::PROJECT_USTA_WROTE, cx), None, "it was seen");
}

#[gpui_kit::test]
fn the_page_of_a_project_usta_was_taken_out_of_says_so_and_brings_it_back(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let shop = stand.add(&root, cx);
    is_installed(&stand, shop, cx);
    stand.show(shop, cx);
    assert_eq!(said_at(ids::PROJECT_STAYS_OUT, cx), None);

    leaves_all(&stand, 1, cx);
    stand.show(shop, cx);
    let said = said_at(ids::PROJECT_STAYS_OUT, cx).unwrap_or_default();
    assert!(
        said.starts_with("Usta was taken out of this project"),
        "{said}"
    );

    click(ids::PROJECT_INSTALL_HOOKS, cx);
    is_installed(&stand, shop, cx);
    frame(cx);

    assert!(settings_file(&root).is_file());
    assert_eq!(said_at(ids::PROJECT_STAYS_OUT, cx), None);
    let wrote = said_at(ids::PROJECT_USTA_WROTE, cx).unwrap_or_default();
    assert!(
        wrote.starts_with("Usta made .claude/settings.local.json"),
        "{wrote}"
    );
}

#[gpui_kit::test]
fn a_leave_names_git_usta_takes_it_and_says_it_for_one_project_too(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let own = root.join(".git/usta");
    fs::create_dir_all(root.join(".git/objects")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let kept = || {
        fs::create_dir_all(own.join("checkpoints/objects")).unwrap();
        fs::create_dir_all(own.join("reverted")).unwrap();
        fs::write(own.join("reverted/one.patch"), "thrown away\n").unwrap();
    };
    kept();
    let shop = stand.add(&root, cx);
    is_installed(&stand, shop, cx);
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
    let note = asked_with(cx);
    let names_it = "In 1 project .git/usta is deleted too. “Go back to here” will no longer \
                    work for the messages written until now, and the patches kept of discarded \
                    changes go. This cannot be undone.";
    assert!(note.contains(names_it), "{note}");
    assert!(
        own.join("reverted/one.patch").is_file(),
        "a question deletes nothing"
    );
    click(ids::QUESTION_ANSWER, cx);
    wait_until(cx, "the leave", |cx| taken_out(&stand, cx) == 1);

    assert!(!own.exists());
    assert!(root.join(".git").is_dir(), "only the folder of Usta went");
    kept();
    let looked = stand
        .cockpit
        .read_with(cx, |cockpit, cx| cockpit.what_removing_does(shop, cx));
    let of_one = cx.foreground_executor().block_test(looked).told_of_one();
    assert_eq!(
        of_one,
        "The files on disk stay. Its .git/usta is deleted too. “Go back to here” will no longer \
         work for the messages written until now, and the patches kept of discarded changes go. \
         This cannot be undone."
    );
}
