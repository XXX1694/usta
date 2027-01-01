use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ade_bridge::{Forwarder, Health, Installer};
use ade_core::time;
use ade_project::settings_file;
use ade_ui::{ids, toasts};
use chrono::TimeDelta;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::farewell::{as_a_copy_of, asked_with, settings_shown};
use crate::own_process::ran_in_its_own_process;
use crate::support::settings::click;
use crate::support::stand::{later, stand};

fn told(cx: &mut VisualTestContext) -> Vec<String> {
    let shown = cx.update(|_, cx| toasts::shown(cx));
    shown.iter().map(|it| it.message().to_string()).collect()
}

#[gpui_kit::test]
fn a_folder_that_is_no_copy_of_the_project_is_named_and_left_alone(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, other) = (stand.folder("shop"), stand.folder("was-a-copy"));
    for folder in [&shop, &other] {
        fs::create_dir_all(folder.join(".git/info")).unwrap();
    }
    let noted = shop.join(".git/worktrees/old");
    fs::create_dir_all(&noted).unwrap();
    let its_git = format!("{}\n", other.join(".git").display());
    fs::write(noted.join("gitdir"), its_git).unwrap();
    stand.add(&shop, cx);
    let of_another = Installer::new(Forwarder::at(&stand.base.join("usta-data")));
    of_another.install(&other).unwrap();
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
    let note = asked_with(cx);
    let named = format!(
        "1 folder that git still lists as a working copy of a project is not one. \
         Usta leaves it alone:\n{}",
        other.display()
    );
    assert!(note.ends_with(&named), "{note}");
    assert!(!note.contains("working copies"), "{note}");
    click(ids::QUESTION_ANSWER, cx);
    later(cx);

    assert!(!settings_file(&shop).exists());
    assert_eq!(of_another.health(&other), Health::Installed);
}

#[gpui_kit::test]
fn a_copy_that_is_a_project_of_its_own_keeps_usta_when_its_project_goes(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, copy) = (stand.folder("shop"), stand.folder("copy-of-shop"));
    let exclude = shop.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "# mine\n").unwrap();
    as_a_copy_of(&shop, &copy);
    let (known, other) = (stand.add(&shop, cx), stand.add(&copy, cx));
    later(cx);
    let looked = stand
        .cockpit
        .read_with(cx, |cockpit, cx| cockpit.what_removing_does(known, cx));
    assert_eq!(
        cx.foreground_executor().block_test(looked).told_of_one(),
        "The files on disk stay, only .claude/settings.local.json goes: \
         it held nothing but Usta's lines. The line for it stays in .git/info/exclude."
    );

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.remove_project(known, cx));
    later(cx);

    assert!(!settings_file(&shop).exists());
    let in_the_copy = fs::read_to_string(settings_file(&copy)).unwrap();
    assert!(
        in_the_copy.contains("usta-hook"),
        "nobody took Usta out of it"
    );
    assert_eq!(stand.health(other, cx), Some(Health::Installed));
    let hidden = fs::read_to_string(&exclude).unwrap();
    assert_eq!(hidden, "# mine\n.claude/settings.local.json\n");
}

#[gpui_kit::test]
fn a_project_and_its_copy_that_is_a_project_too_are_asked_about_once(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, copy) = (stand.folder("shop"), stand.folder("copy-of-shop"));
    let exclude = shop.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "# mine\n").unwrap();
    as_a_copy_of(&shop, &copy);
    stand.add(&shop, cx);
    stand.add(&copy, cx);
    later(cx);
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
    let looked = stand
        .cockpit
        .read_with(cx, |it, cx| it.what_leaving_does(cx));
    let asked_about = cx.foreground_executor().block_test(looked).projects();
    assert_eq!(asked_about, 2, "the title counts both");
    assert_eq!(
        asked_with(cx),
        "Usta's lines leave .claude/settings.local.json, everything of yours stays. \
         Until you install the hooks again, Usta writes nothing there by itself and keeps no \
         files to go back to.\n\n\
         1 file goes: it held only Usta's lines.\n\
         In the working copies 1 more file goes: it held only Usta's lines.\n\
         In 1 project Usta's line leaves .git/info/exclude."
    );
    click(ids::QUESTION_ANSWER, cx);
    later(cx);

    assert!(!settings_file(&shop).exists() && !settings_file(&copy).exists());
    assert_eq!(fs::read_to_string(&exclude).unwrap(), "# mine\n");
    let left = stand.cockpit.read_with(cx, |it, _| it.projects_to_leave());
    assert_eq!(left, 0, "nothing of Usta is left in either");
}

#[gpui_kit::test]
fn what_usta_kept_of_a_folder_that_is_gone_is_looked_at_when_the_window_starts(
    cx: &mut TestAppContext,
) {
    let (stand, _shell, cx) = stand(cx);
    let gone = stand.folder("sold");
    let data = stand.base.join("usta-data");
    let installer = Installer::new(Forwarder::at(&data));
    installer.install(&gone).unwrap();
    fs::remove_dir_all(&gone).unwrap();
    let kept = || {
        let records = fs::read_dir(data.join("bridge/before")).unwrap();
        let texts = records.map(|record| fs::read_to_string(record.unwrap().path()).unwrap());
        texts.collect::<Vec<String>>().concat()
    };
    assert!(!kept().contains("\"missed\":"));

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.use_hooks(installer, cx));
    later(cx);

    assert!(kept().contains("\"missed\":"), "the thirty days began");
}

#[gpui_kit::test]
fn a_copy_that_cannot_be_changed_is_named_and_the_project_is_left(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, copy) = (stand.folder("shop"), stand.folder("copy-of-shop"));
    fs::create_dir_all(shop.join(".git/info")).unwrap();
    as_a_copy_of(&shop, &copy);
    let known = stand.add(&shop, cx);
    let of_the_host = Installer::new(Forwarder::at(&stand.base.join("usta-data")));
    of_the_host.install(&copy).unwrap();
    let folder = copy.join(".claude");
    fs::write(folder.join("mine.md"), "mine\n").unwrap();

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.leave_the_projects(cx));
    later(cx);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();

    let said = told(cx);
    let wanted = format!(
        "Usta could not change {}. Its lines there do nothing without Usta.",
        settings_file(&copy).display()
    );
    assert_eq!(said, [wanted]);
    assert!(!settings_file(&shop).exists(), "the project itself is left");
    assert_eq!(stand.health(known, cx), Some(Health::Missing));
    let left = stand.cockpit.read_with(cx, |it, _| it.projects_to_leave());
    assert_eq!(left, 1, "Remove can be pressed again for the copy");
}

#[gpui_kit::test]
fn a_project_that_goes_reaches_into_no_copy_that_is_a_project_of_its_own(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, copy) = (stand.folder("shop"), stand.folder("copy-of-shop"));
    fs::create_dir_all(shop.join(".git/info")).unwrap();
    as_a_copy_of(&shop, &copy);
    let (known, other) = (stand.add(&shop, cx), stand.add(&copy, cx));
    later(cx);
    let folder = copy.join(".claude");

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.remove_project(known, cx));
    later(cx);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();

    assert_eq!(told(cx), [""; 0], "nobody tried to change the copy");
    assert!(!settings_file(&shop).exists(), "the project itself is left");
    assert_eq!(stand.health(other, cx), Some(Health::Installed));
}

#[gpui_kit::test]
fn an_unread_copy_is_named_in_the_question(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, copy) = (stand.folder("shop"), stand.folder("copy-of-shop"));
    fs::create_dir_all(shop.join(".git/info")).unwrap();
    as_a_copy_of(&shop, &copy);
    stand.add(&shop, cx);
    let of_the_host = Installer::new(Forwarder::at(&stand.base.join("usta-data")));
    of_the_host.install(&copy).unwrap();
    let in_the_copy = settings_file(&copy);
    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o000)).unwrap();
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
    let note = asked_with(cx);
    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o644)).unwrap();

    assert!(
        note.contains("1 file cannot be changed and stays as it is."),
        "{note}"
    );
    assert!(
        note.contains("the line for this file stays in .git/info/exclude")
            || note.contains("The line for it stays in .git/info/exclude")
            || note.contains("line for this file stays"),
        "{note}"
    );
}

#[gpui_kit::test]
fn a_leave_that_waited_in_vain_for_another_usta_says_so(cx: &mut TestAppContext) {
    if ran_in_its_own_process() {
        return;
    }
    let (stand, _shell, cx) = stand(cx);
    let shop = stand.folder("shop");
    fs::create_dir_all(shop.join(".git/info")).unwrap();
    let known = stand.add(&shop, cx);
    let held_by_another_usta = File::open(shop.join(".git")).unwrap();
    held_by_another_usta.lock().unwrap();
    let is_over = Arc::new(AtomicBool::new(false));
    let over = Arc::clone(&is_over);
    let clock = std::thread::spawn(move || {
        while !over.load(Ordering::SeqCst) {
            time::goes_ahead_for_all(TimeDelta::minutes(1));
            std::thread::yield_now();
        }
    });

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.leave_the_projects(cx));
    later(cx);
    is_over.store(true, Ordering::SeqCst);
    clock.join().unwrap();

    assert_eq!(
        told(cx),
        ["Usta is already changing this repository elsewhere. Try again in a moment."]
    );
    assert!(settings_file(&shop).exists(), "its lines are still there");
    assert_eq!(stand.health(known, cx), Some(Health::Installed));
}
