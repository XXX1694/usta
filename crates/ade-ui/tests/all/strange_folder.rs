use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::AgentKind;
use ade_ui::cockpit::{Choices, PanelTab};
use ade_ui::{ids, new_session};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::own_process::ran_in_its_own_process;
use crate::support::repo::{commit_all, git, write};
use crate::support::server::started;
use crate::support::settings::click;
use crate::support::stand::{Stand, asked, stand};
use crate::support::wakeups::live_for;
use crate::support::{frame, use_plain_shell, wait_until};

const IT_OPENS: Duration = Duration::from_millis(450);
const CLEAN: &str = "filter.x.clean";

fn touches(mark: &Path) -> String {
    format!("touch '{}'; cat", mark.display())
}

fn a_folder_from_an_archive(stand: &Stand) -> (PathBuf, PathBuf) {
    ade_git::isolate();
    let (shop, mark) = (stand.folder("shop"), stand.base.join("the command ran"));
    git(&shop, &["init", "--quiet"]);
    write(&shop, ".gitattributes", "* filter=x\n");
    write(&shop, "a.txt", "one\n");
    commit_all(&shop, "first");
    write(&shop, "a.txt", "two\n");
    git(&shop, &["config", CLEAN, &touches(&mark)]);
    (shop, mark)
}

fn projects(stand: &Stand, cx: &mut VisualTestContext) -> usize {
    stand
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.state().projects().len())
}

fn told(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let told = window.find(ids::QUESTION_TOLD);
        told.label().unwrap_or_default().to_owned()
    })
}

#[gpui_kit::test]
fn a_folder_with_its_own_commands_is_asked_about_before_git_is_called(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    use_plain_shell(&shell, cx);
    let (shop, mark) = a_folder_from_an_archive(&stand);

    stand.bring(&shop, cx);

    assert!(asked(cx));
    assert_eq!(told(cx), format!("{CLEAN} = {}", touches(&mark)));
    assert_eq!(projects(&stand, cx), 0, "nothing happened yet");
    click(ids::QUESTION_CANCEL, cx);
    assert_eq!(projects(&stand, cx), 0);
    assert!(!mark.exists());

    stand.bring(&shop, cx);
    cx.simulate_keystrokes("enter");
    frame(cx);
    assert_eq!(projects(&stand, cx), 1, "Enter opens it without git");
    assert_eq!(ade_git::untrusted_commands(&shop).len(), 1);
    assert!(!mark.exists());

    stand.bring(&shop, cx);
    click(ids::QUESTION_ANSWER, cx);
    wait_until(cx, "the answer to be kept", |_| {
        ade_git::untrusted_commands(&shop).is_empty()
    });
    stand.bring(&shop, cx);
    assert!(!asked(cx), "one answer is enough");
}

#[gpui_kit::test]
fn the_question_waits_for_the_one_before_it(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    use_plain_shell(&shell, cx);
    let (shop, mark) = a_folder_from_an_archive(&stand);
    stand.add(&stand.base.clone(), cx);

    stand.bring(&shop, cx);
    cx.simulate_keystrokes("enter");
    frame(cx);

    assert_eq!(projects(&stand, cx), 1, "a folder inside a project");
    assert_eq!(told(cx), format!("{CLEAN} = {}", touches(&mark)));
    click(ids::QUESTION_OTHER, cx);
    assert_eq!(projects(&stand, cx), 2);
    assert!(!mark.exists());
}

#[gpui_kit::test]
fn git_stays_closed_in_the_changes_until_the_folder_is_trusted(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    use_plain_shell(&shell, cx);
    let (shop, mark) = a_folder_from_an_archive(&stand);
    let project = stand.add(&shop, cx);
    let session = cx.update(|window, cx| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let shell = Choices::default().of(AgentKind::Shell);
            let session = cockpit.start_session(project, shell, window, cx);
            cockpit.show_panel(PanelTab::Changes, cx);
            session.unwrap()
        })
    });
    let headline = |cx: &mut VisualTestContext| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .fault_of_reading(session)
                .map(|fault| fault.headline())
        })
    };
    wait_until(cx, "the closed git to be told", |cx| headline(cx).is_some());
    frame(cx);
    assert_eq!(
        headline(cx).unwrap(),
        "This folder brings its own git settings"
    );
    cx.update(|window, _| assert!(window.find(ids::fault(ids::GIT)).visible()));
    assert!(!mark.exists());

    click(ids::fault_main(ids::GIT), cx);
    assert_eq!(told(cx), format!("{CLEAN} = {}", touches(&mark)));
    cx.simulate_keystrokes("enter");
    frame(cx);
    assert!(headline(cx).is_some(), "Enter is no yes");
    assert!(!mark.exists());

    click(ids::fault_main(ids::GIT), cx);
    click(ids::QUESTION_ANSWER, cx);
    wait_until(cx, "the changes to be read", |cx| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(session).unwrap();
            cockpit
                .git_of(session)
                .is_some_and(|view| !view.files.is_empty())
        })
    });
    assert_eq!(headline(cx), None);
}

#[gpui_kit::test]
fn a_command_that_comes_while_the_folder_is_open_closes_git_again(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    desk.edit(cx);
    let mark = desk.repo.base.join("the command ran");
    desk.repo.write(".gitattributes", "* filter=x\n");
    desk.repo.git(&["config", CLEAN, &touches(&mark)]);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_git(&desk.repo.root, cx));
    wait_until(cx, "git to be closed", |cx| desk.view(cx).is_none());
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::fault(ids::GIT)).visible()));
    assert!(!mark.exists());
}

#[gpui_kit::test]
fn a_new_session_in_such_a_folder_calls_no_git(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, mark) = a_folder_from_an_archive(&stand);
    let project = stand.add(&shop, cx);
    cx.update(|window, cx| new_session::open(&stand.cockpit, Some(project), window, cx));
    frame(cx);
    assert!(!mark.exists());
}

#[gpui_kit::test]
fn settings_list_the_trusted_folders_and_forget_one(cx: &mut TestAppContext) {
    if ran_in_its_own_process() {
        return;
    }
    let (stand, _shell, cx) = stand(cx);
    cx.simulate_resize(size(px(1440.), px(2800.)));
    let (shop, mark) = a_folder_from_an_archive(&stand);
    let shows = |cx: &mut VisualTestContext| {
        stand
            .cockpit
            .update(cx, |cockpit, cx| cockpit.show_settings(cx));
        frame(cx);
        cx.update(|window, _| window.try_find(ids::SETTINGS_TRUSTED).is_some())
    };
    assert!(!shows(cx), "nobody is trusted: no row");
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_home(cx));
    frame(cx);

    ade_git::trust(&shop, &ade_git::untrusted_commands(&shop)).unwrap();
    wait_until(cx, "the row of the trusted folders", |cx| shows(cx));
    let forget = ids::trusted_forget(&shop);
    let is_listed = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(ids::trusted_forget(&shop)).is_some())
    };
    assert!(!is_listed(cx), "one quiet row at first");
    click(ids::SETTINGS_TRUSTED, cx);
    live_for(IT_OPENS, cx);
    assert!(is_listed(cx));

    click(forget, cx);
    wait_until(cx, "the folder to be forgotten", |_| {
        ade_git::untrusted_commands(&shop).len() == 1
    });
    wait_until(cx, "the row to go with the last folder", |cx| !shows(cx));
    assert!(!mark.exists());
}
