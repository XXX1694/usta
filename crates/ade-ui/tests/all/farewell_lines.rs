use std::fs;
use std::path::PathBuf;

use ade_ui::{ids, projects};
use gpui_kit::TestAppContext;
use gpui_kit::VisualTestContext;
use gpui_kit::test::TestWindowExt;

use crate::farewell::{asked_with, settings_shown};
use crate::support::frame;
use crate::support::settings::click;
use crate::support::stand::{Stand, later, stand};

const FROM_AN_EARLIER_USTA: &str = "# mine\n.claude/settings.local.json\n";

fn with_a_line(stand: &Stand, name: &str) -> (PathBuf, PathBuf) {
    let root = stand.folder(name);
    let exclude = root.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, FROM_AN_EARLIER_USTA).unwrap();
    (root, exclude)
}

fn other_way(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, _| {
        let other = window.try_find(ids::QUESTION_OTHER)?;
        Some(other.label()?.to_owned())
    })
}

#[gpui_kit::test]
fn a_line_nobody_noted_goes_with_usta_by_a_button_of_its_own(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, exclude) = with_a_line(&stand, "shop");
    stand.add(&shop, cx);
    settings_shown(&stand, cx);

    click(ids::SETTINGS_LEAVE, cx);
    assert_eq!(other_way(cx).as_deref(), Some("With that line"));
    click(ids::QUESTION_OTHER, cx);
    later(cx);

    assert_eq!(fs::read_to_string(&exclude).unwrap(), "# mine\n");
    assert!(!shop.join(".claude").exists());
}

#[gpui_kit::test]
fn a_project_that_goes_asks_about_its_line_and_a_noted_one_is_no_question(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, exclude) = with_a_line(&stand, "shop");
    let blog = stand.folder("blog");
    let noted = blog.join(".git/info/exclude");
    fs::create_dir_all(noted.parent().unwrap()).unwrap();
    let (shop, blog) = (stand.add(&shop, cx), stand.add(&blog, cx));
    let asks = |project, cx: &mut VisualTestContext| {
        cx.update(|window, cx| projects::confirm_removal(&stand.cockpit, project, window, cx));
        later(cx);
        frame(cx);
        asked_with(cx)
    };

    assert!(!asks(blog, cx).contains(".git/info/exclude"));
    assert_eq!(other_way(cx), None);
    click(ids::QUESTION_ANSWER, cx);
    later(cx);
    assert!(!noted.exists(), "Usta made it and takes it away");

    assert!(asks(shop, cx).contains("In .git/info/exclude there is a line for it"));
    click(ids::QUESTION_OTHER, cx);
    later(cx);
    assert_eq!(fs::read_to_string(&exclude).unwrap(), "# mine\n");
    let known = stand
        .cockpit
        .read_with(cx, |it, _| it.state().projects().len());
    assert_eq!(known, 0);
}
