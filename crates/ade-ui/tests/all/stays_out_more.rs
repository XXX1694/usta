use std::fs;
use std::sync::Arc;

use ade_bridge::Health;
use ade_core::{BusEvent, Project};
use ade_project::settings_file;
use ade_ui::{ids, toasts};
use gpui_kit::TestAppContext;

use crate::farewell::settings_shown;
use crate::moved::{place, tries};
use crate::stays_out::{WROTE, beside, is_installed, leaves_all, said_at, taken_out};
use crate::support::repo::{commit_all, git, write};
use crate::support::settings::click;
use crate::support::stand::{allow, later, stand};
use crate::support::{feed, frame, wait_until};

#[gpui_kit::test]
fn a_project_usta_was_taken_out_of_gets_nothing_in_the_folder_it_is_moved_to(
    cx: &mut TestAppContext,
) {
    let (stand, _shell, cx) = stand(cx);
    let (here, there) = (stand.folder("shop"), stand.base.join("moved"));
    let shop = stand.add(&here, cx);
    is_installed(&stand, shop, cx);
    leaves_all(&stand, 1, cx);
    fs::rename(&here, &there).unwrap();
    stand.show(shop, cx);

    tries(&stand, shop, &there, cx);
    assert_eq!(place(&stand, shop, cx), there);
    later(cx);
    wait_until(cx, "the leave to be seen in the new folder", |cx| {
        stand.health(shop, cx) == Some(Health::Missing)
    });

    assert!(!there.join(".claude").exists(), "nothing was written there");
    assert_eq!(taken_out(&stand, cx), 1, "the project is still out");
    assert!(
        beside(&stand).was_taken_out_of(&there),
        "the word of the person went along to the new folder"
    );
}

#[gpui_kit::test]
fn hooks_that_were_owed_are_not_written_once_the_person_took_usta_out(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    allow(&root, 0o555);
    let shop = stand.add(&root, cx);
    later(cx);
    let (headline, _) = stand.said(shop, cx).unwrap();
    assert_eq!(headline, "Usta cannot write in this folder");

    beside(&stand).goes_out_of(&root).unwrap();
    allow(&root, 0o755);
    later(cx);
    wait_until(cx, "the window to know of the leave", |cx| {
        taken_out(&stand, cx) == 1 && stand.said(shop, cx).is_none()
    });
    later(cx);

    assert!(!root.join(".claude").exists(), "what was owed stays owed");
    assert_eq!(stand.health(shop, cx), Some(Health::Missing));
    assert_eq!(taken_out(&stand, cx), 1);
}

#[gpui_kit::test]
fn install_hooks_on_the_page_of_a_copy_ends_its_leave_while_its_project_stays_out(
    cx: &mut TestAppContext,
) {
    ade_git::isolate();
    cx.executor().allow_parking();
    let (stand, _shell, cx) = stand(cx);
    let (main, beside_it) = (stand.folder("shop"), stand.base.join("shop-feature"));
    git(&main, &["init", "--quiet"]);
    write(&main, "cart.rs", "one\n");
    commit_all(&main, "shop");
    let to = beside_it.to_string_lossy().into_owned();
    git(&main, &["worktree", "add", "--quiet", "-b", "feature", &to]);
    let (shop, copy) = (stand.add(&main, cx), stand.add(&beside_it, cx));
    is_installed(&stand, shop, cx);
    is_installed(&stand, copy, cx);
    leaves_all(&stand, 2, cx);
    stand.show(copy, cx);
    let said = said_at(ids::PROJECT_STAYS_OUT, cx).unwrap_or_default();
    assert!(said.starts_with("Usta was taken out of this project"));

    click(ids::PROJECT_INSTALL_HOOKS, cx);
    is_installed(&stand, copy, cx);
    frame(cx);

    assert_eq!(
        said_at(ids::PROJECT_STAYS_OUT, cx),
        None,
        "the page does not go on saying it beside the button just pressed"
    );
    assert!(settings_file(&beside_it).is_file());
    assert!(
        !settings_file(&main).exists(),
        "nobody asked for the project"
    );
    assert_eq!(taken_out(&stand, cx), 1);

    settings_shown(&stand, cx);
    click(ids::SETTINGS_INSTALL_AGAIN, cx);
    is_installed(&stand, shop, cx);
    wait_until(cx, "every leave to be over", |cx| {
        taken_out(&stand, cx) == 0
    });
    frame(cx);
    assert_eq!(said_at(ids::SETTINGS_INSTALL_AGAIN, cx), None);
}

#[gpui_kit::test]
fn the_button_of_settings_ends_the_leave_of_a_project_and_of_its_copy_alike(
    cx: &mut TestAppContext,
) {
    ade_git::isolate();
    cx.executor().allow_parking();
    let (stand, _shell, cx) = stand(cx);
    let (main, beside_it) = (stand.folder("shop"), stand.base.join("shop-feature"));
    git(&main, &["init", "--quiet"]);
    write(&main, "cart.rs", "one\n");
    commit_all(&main, "shop");
    let to = beside_it.to_string_lossy().into_owned();
    git(&main, &["worktree", "add", "--quiet", "-b", "feature", &to]);
    let known = [stand.add(&main, cx), stand.add(&beside_it, cx)];
    for project in known {
        is_installed(&stand, project, cx);
    }
    leaves_all(&stand, 2, cx);

    click(ids::SETTINGS_INSTALL_AGAIN, cx);
    for project in known {
        is_installed(&stand, project, cx);
    }
    wait_until(cx, "every leave to be over", |cx| {
        taken_out(&stand, cx) == 0
    });
    frame(cx);

    assert_eq!(said_at(ids::SETTINGS_INSTALL_AGAIN, cx), None);
    for folder in [&main, &beside_it] {
        assert!(!beside(&stand).was_taken_out_of(folder));
    }
}

#[gpui_kit::test]
fn what_usta_wrote_is_told_after_a_new_start_when_the_page_was_never_opened(
    cx: &mut TestAppContext,
) {
    let (stand, shell, cx) = stand(cx);
    let root = stand.folder("shop");
    fs::create_dir_all(root.join(".git/info")).unwrap();
    let before_this_start = beside(&stand);
    before_this_start.install_told(&root).unwrap();
    let known = Project::new("shop", &root);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(known.clone()))]);
    is_installed(&stand, known.id, cx);

    stand.show(known.id, cx);
    assert_eq!(said_at(ids::PROJECT_USTA_WROTE, cx).as_deref(), Some(WROTE));

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    stand.show(known.id, cx);
    assert_eq!(said_at(ids::PROJECT_USTA_WROTE, cx), None, "it was seen");
    wait_until(cx, "the record to know that it was told", |_| {
        beside(&stand).still_to_tell(&root).is_empty()
    });
}

#[gpui_kit::test]
fn a_leave_says_which_entry_in_git_usta_usta_did_not_put_there(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let root = stand.folder("shop");
    let own = root.join(".git/usta");
    fs::create_dir_all(root.join(".git/objects")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::create_dir_all(own.join("checkpoints/objects")).unwrap();
    fs::write(own.join("notes.txt"), "what I must not lose").unwrap();
    let shop = stand.add(&root, cx);
    is_installed(&stand, shop, cx);

    leaves_all(&stand, 1, cx);
    frame(cx);

    assert_eq!(
        fs::read_to_string(own.join("notes.txt")).unwrap(),
        "what I must not lose"
    );
    assert!(own.join("checkpoints/objects").is_dir(), "it stays whole");
    assert!(
        !settings_file(&root).exists(),
        "the rest of the leave is done"
    );
    let told = cx.update(|_, cx| toasts::shown(cx));
    let said: Vec<(String, String)> = told
        .iter()
        .map(|toast| {
            let heading = toast.heading().map(ToString::to_string);
            (heading.unwrap_or_default(), toast.message().to_string())
        })
        .collect();
    let names_it = |(heading, message): &(String, String)| {
        heading == ".git/usta stays in the project"
            && message.contains("notes.txt in it was not put there by Usta")
    };
    assert!(said.iter().any(names_it), "{said:#?}");
}
