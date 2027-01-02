use std::fs;
use std::path::Path;
use std::sync::Arc;

use ade_bridge::{Forwarder, Health, Installer};
use ade_core::{AgentKind, AgentStatus, BusEvent, Project};
use ade_project::settings_file;
use ade_ui::cockpit::Farewell;
use ade_ui::{ids, projects, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::support::settings::click;
use crate::support::stand::{Stand, asked, later, stand};
use crate::support::{feed, frame, session};

const THEIRS: &str = "{ \"model\": \"opus\",\n\t\"env\": {\"B\": \"2\", \"A\": \"1\"} }";
const BROKEN: &str = "{ \"hooks\": [ oops";
const FROM_AN_EARLIER_USTA: &str = "# mine\n.claude/settings.local.json\n";

pub fn asked_with(cx: &mut VisualTestContext) -> String {
    assert!(asked(cx), "a question stands");
    cx.update(|window, _| {
        let note = window.find(ids::QUESTION_NOTE);
        note.label().unwrap_or_default().to_owned()
    })
}

#[gpui_kit::test]
fn the_question_before_usta_leaves_says_what_is_not_given_back_whole_and_it_is_so(
    cx: &mut TestAppContext,
) {
    let (stand, _shell, cx) = stand(cx);
    let folders = ["shop", "blog", "wiki", "docs", "site"].map(|name| stand.folder(name));
    let files = folders.each_ref().map(|folder| settings_file(folder));
    for (file, text) in [
        (&files[0], THEIRS),
        (&files[2], THEIRS),
        (&files[3], BROKEN),
    ] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let exclude = folders[4].join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, FROM_AN_EARLIER_USTA).unwrap();
    let known = folders.each_ref().map(|folder| stand.add(folder, cx));
    let written = fs::read_to_string(&files[2]).unwrap();
    assert!(written.contains("usta-hook"));
    fs::write(&files[2], written.replace("opus", "sonnet")).unwrap();
    cx.simulate_resize(size(px(1440.), px(2600.)));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);

    click(ids::SETTINGS_LEAVE, cx);

    assert_eq!(
        asked_with(cx),
        "Usta's lines leave .claude/settings.local.json, everything of yours stays. \
         Until you install the hooks again, Usta writes nothing there by itself and keeps no \
         files to go back to.\n\n\
         2 files go: they held only Usta's lines.\n\
         1 file cannot be changed and stays as it is.\n\
         In 1 project .git/info/exclude has a line for this file that Usta has no note of: \
         an earlier Usta wrote it, or you did. It stays unless you say otherwise."
    );
    click(ids::QUESTION_ANSWER, cx);

    assert_eq!(fs::read_to_string(&files[0]).unwrap(), THEIRS);
    assert!(!files[1].parent().unwrap().exists());
    assert_eq!(
        fs::read_to_string(&files[2]).unwrap(),
        THEIRS.replace("opus", "sonnet"),
        "what is not told as written anew keeps its layout"
    );
    assert_eq!(fs::read_to_string(&files[3]).unwrap(), BROKEN);
    assert!(!files[4].exists());
    assert_eq!(fs::read_to_string(&exclude).unwrap(), FROM_AN_EARLIER_USTA);
    for id in [known[0], known[1], known[2], known[4]] {
        assert_eq!(stand.health(id, cx), Some(Health::Missing));
    }
}

#[gpui_kit::test]
fn a_leave_that_changes_no_file_still_says_so(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let shop = stand.folder("shop");
    let file = settings_file(&shop);
    let known = stand.add(&shop, cx);
    cx.simulate_resize(size(px(1440.), px(2600.)));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);

    fs::write(&file, BROKEN).unwrap();
    click(ids::SETTINGS_LEAVE, cx);
    assert_eq!(
        asked_with(cx),
        "1 file cannot be changed and stays as it is."
    );
    click(ids::QUESTION_CANCEL, cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), BROKEN);

    fs::remove_file(&file).unwrap();
    click(ids::SETTINGS_LEAVE, cx);
    assert_eq!(
        asked_with(cx),
        "1 empty .claude folder that Usta made goes."
    );
    click(ids::QUESTION_CANCEL, cx);
    assert!(
        file.parent().unwrap().exists(),
        "nothing goes without a yes"
    );

    fs::remove_dir(file.parent().unwrap()).unwrap();
    click(ids::SETTINGS_LEAVE, cx);
    assert!(!asked(cx), "there is nothing to ask about");
    let said: Vec<String> = cx.update(|_, cx| {
        let shown = toasts::shown(cx);
        shown
            .iter()
            .map(|toast| toast.message().to_string())
            .collect()
    });
    assert_eq!(said, ["Nothing of Usta’s is in your projects’ settings"]);
    later(cx);
    assert_eq!(stand.health(known, cx), Some(Health::Missing));
    let left = stand.cockpit.read_with(cx, |it, _| it.projects_to_leave());
    assert_eq!(left, 0, "the button goes dark");
}

#[gpui_kit::test]
fn the_question_before_a_project_goes_says_what_becomes_of_its_settings(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, blog) = (stand.folder("shop"), stand.folder("blog"));
    let (kept, made) = (settings_file(&shop), settings_file(&blog));
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    fs::write(&kept, THEIRS).unwrap();
    let exclude = blog.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, FROM_AN_EARLIER_USTA).unwrap();
    let (shop, blog) = (stand.add(&shop, cx), stand.add(&blog, cx));
    let looked = |project, cx: &mut VisualTestContext| {
        let looked = stand
            .cockpit
            .read_with(cx, |cockpit, cx| cockpit.what_removing_does(project, cx));
        cx.foreground_executor().block_test(looked)
    };
    assert_eq!(
        looked(shop, cx),
        Farewell {
            back: 1,
            projects: 1,
            ..Farewell::default()
        }
    );

    for (project, said) in [
        (
            shop,
            "older copies go now. The files on disk stay, and .claude/settings.local.json \
             is again as it was before Usta.",
        ),
        (
            blog,
            "older copies go now. The files on disk stay, only .claude/settings.local.json \
             goes: it held nothing but Usta's lines. In .git/info/exclude there is a line \
             for it that Usta has no note of: an earlier Usta wrote it, or you did. It stays \
             unless you say otherwise.",
        ),
    ] {
        cx.update(|window, cx| projects::confirm_removal(&stand.cockpit, project, window, cx));
        frame(cx);
        let note = asked_with(cx);
        assert!(note.ends_with(said), "{note}");
        click(ids::QUESTION_ANSWER, cx);
    }

    assert_eq!(fs::read_to_string(&kept).unwrap(), THEIRS);
    assert!(!made.parent().unwrap().exists());
    assert_eq!(fs::read_to_string(&exclude).unwrap(), FROM_AN_EARLIER_USTA);
    assert_eq!(looked(blog, cx), Farewell::default(), "it is known no more");
}

#[gpui_kit::test]
fn a_line_of_usta_that_stays_is_said_also_when_its_file_is_clean(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, copy) = (stand.folder("shop"), stand.folder("copy-of-shop"));
    let (file, exclude) = (settings_file(&shop), shop.join(".git/info/exclude"));
    for path in [&file, &exclude, &settings_file(&copy)] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, THEIRS).unwrap();
    }
    fs::write(&exclude, "# mine\n").unwrap();
    as_a_copy_of(&shop, &copy);
    let shop = stand.add(&shop, cx);
    assert!(
        fs::read_to_string(&exclude)
            .unwrap()
            .contains("settings.local")
    );
    fs::write(&file, THEIRS).unwrap();

    let looked = stand
        .cockpit
        .read_with(cx, |cockpit, cx| cockpit.what_removing_does(shop, cx));
    let farewell = cx.foreground_executor().block_test(looked);

    let line = 1;
    assert_eq!(
        farewell,
        Farewell {
            line,
            ..Farewell::default()
        }
    );
    assert_eq!(
        farewell.told_of_one(),
        "The files on disk stay. The line for it stays in .git/info/exclude."
    );
}

#[gpui_kit::test]
fn a_leave_says_that_a_session_goes_on_and_what_stays_in_the_git_folder(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let (shop, apart) = (stand.folder("shop"), stand.folder("apart"));
    fs::create_dir_all(apart.join("usta/checkpoints")).unwrap();
    fs::write(shop.join(".git"), format!("gitdir: {}\n", apart.display())).unwrap();
    let id = stand.add(&shop, cx);
    let known = stand.cockpit.read_with(cx, |cockpit, _| {
        let project = cockpit.state().project(id).unwrap();
        Project::clone(project)
    });
    let one = |title: &str, agent: AgentKind, status: AgentStatus| {
        let mut session = session(&known, title, status);
        session.agent = agent;
        BusEvent::Session(Arc::new(session))
    };
    feed(
        &shell,
        cx,
        vec![
            one("Rounding", AgentKind::Claude, AgentStatus::Working),
            one("Ended", AgentKind::Claude, AgentStatus::Done),
            one("Terminal", AgentKind::Shell, AgentStatus::Working),
        ],
    );
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
    let note = asked_with(cx);
    for said in [
        "The git folder of 1 project lies elsewhere, so Usta does not know its working copies. \
         If there are any, Usta's lines stay in them.",
        "In 1 project the earlier states of files stay in .git/usta until you delete them.",
        "1 session is open: it goes on, and Usta still hears it.",
    ] {
        assert!(note.contains(said), "{note}");
    }
    click(ids::QUESTION_ANSWER, cx);
    later(cx);
    assert!(apart.join("usta/checkpoints").is_dir());

    let looked = stand
        .cockpit
        .read_with(cx, |cockpit, cx| cockpit.what_removing_does(id, cx));
    let of_one = cx.foreground_executor().block_test(looked).told_of_one();
    assert_eq!(
        of_one,
        "The files on disk stay. The earlier states of its files stay in .git/usta \
         until you delete them."
    );
}

#[gpui_kit::test]
fn settings_see_what_came_into_a_project_since_the_start(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let shop = stand.folder("shop");
    stand.add(&shop, cx);
    settings_shown(&stand, cx);
    click(ids::SETTINGS_LEAVE, cx);
    click(ids::QUESTION_ANSWER, cx);
    later(cx);
    let to_leave = |cx: &mut VisualTestContext| {
        let cockpit = &stand.cockpit;
        cockpit.read_with(cx, |cockpit, _| cockpit.projects_to_leave())
    };
    assert_eq!(to_leave(cx), 0);
    let beside = Installer::new(Forwarder::at(&stand.base.join("usta-data")));
    beside.install(&shop).unwrap();
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.leave_settings(cx));
    frame(cx);
    settings_shown(&stand, cx);
    assert_eq!(to_leave(cx), 1);
}

pub fn as_a_copy_of(project: &Path, copy: &Path) {
    let linked = project.join(".git/worktrees/slot-1");
    fs::create_dir_all(&linked).unwrap();
    fs::write(copy.join(".git"), format!("gitdir: {}\n", linked.display())).unwrap();
    let its_git = format!("{}\n", copy.join(".git").display());
    fs::write(linked.join("gitdir"), its_git).unwrap();
}

pub fn settings_shown(stand: &Stand, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1440.), px(2600.)));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
}

#[gpui_kit::test]
fn usta_leaves_the_copies_of_a_project_too_and_then_its_line(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, copy) = (stand.folder("shop"), stand.folder("copy-of-shop"));
    let exclude = shop.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "# mine\n").unwrap();
    as_a_copy_of(&shop, &copy);
    let known = stand.add(&shop, cx);
    let of_the_host = Installer::new(Forwarder::at(&stand.base.join("usta-data")));
    of_the_host.install(&copy).unwrap();
    let looked = stand
        .cockpit
        .read_with(cx, |cockpit, cx| cockpit.what_removing_does(known, cx));
    assert_eq!(
        cx.foreground_executor().block_test(looked).told_of_one(),
        "The files on disk stay, only .claude/settings.local.json goes: \
         it held nothing but Usta's lines. In its working copies the files that held only Usta's lines go too."
    );
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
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
    assert_eq!(left, 0, "nothing of Usta is left in the project");
}

#[gpui_kit::test]
fn a_line_of_usta_that_is_left_alone_can_still_be_taken_out(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let shop = stand.folder("shop");
    let exclude = shop.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "# mine\n").unwrap();
    let earlier = Installer::new(Forwarder::at(&stand.base.join("usta-data")));
    earlier.install(&shop).unwrap();
    fs::remove_file(settings_file(&shop)).unwrap();
    let known = Project::new("shop", shop.clone());
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(known))]);
    later(cx);
    let left = stand.cockpit.read_with(cx, |it, _| it.projects_to_leave());
    assert_eq!(left, 1, "the line in git is known to be Usta's");
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
    assert_eq!(
        asked_with(cx),
        "1 empty .claude folder that Usta made goes.\n\
         In 1 project Usta's line leaves .git/info/exclude."
    );
    click(ids::QUESTION_ANSWER, cx);
    later(cx);

    assert_eq!(fs::read_to_string(&exclude).unwrap(), "# mine\n");
    let left = stand.cockpit.read_with(cx, |it, _| it.projects_to_leave());
    assert_eq!(left, 0);
}
