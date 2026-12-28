use std::fs;

use ade_bridge::Health;
use ade_project::settings_file;
use ade_ui::cockpit::Farewell;
use ade_ui::{ids, projects};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::support::frame;
use crate::support::settings::click;
use crate::support::stand::{asked, stand};

const THEIRS: &str = "{ \"model\": \"opus\",\n\t\"env\": {\"B\": \"2\", \"A\": \"1\"} }";
const BROKEN: &str = "{ \"hooks\": [ oops";

fn asked_with(cx: &mut VisualTestContext) -> String {
    assert!(asked(cx), "a question stands");
    cx.update(|window, _| {
        let note = window.find(ids::QUESTION_NOTE);
        note.label().unwrap_or_default().to_owned()
    })
}

#[gpui_kit::test]
fn the_question_before_usta_leaves_says_what_becomes_of_each_file_and_it_becomes_that(
    cx: &mut TestAppContext,
) {
    let (stand, _shell, cx) = stand(cx);
    let folders = ["shop", "blog", "wiki", "docs"].map(|name| stand.folder(name));
    let files = folders.each_ref().map(|folder| settings_file(folder));
    for (file, text) in [
        (&files[0], THEIRS),
        (&files[2], THEIRS),
        (&files[3], BROKEN),
    ] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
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
         1 file gets back what it held before Usta, byte for byte. \
         1 file goes: it held nothing else. \
         1 file keeps what is yours and is written anew. \
         1 file cannot be read and stays as it is. \
         Usta writes its lines again when Claude Code is started there."
    );
    click(ids::QUESTION_ANSWER, cx);

    assert_eq!(fs::read_to_string(&files[0]).unwrap(), THEIRS);
    assert!(!files[1].parent().unwrap().exists());
    let anew = fs::read_to_string(&files[2]).unwrap();
    assert!(anew.contains("sonnet") && !anew.contains("usta-hook"));
    assert_ne!(anew, THEIRS.replace("opus", "sonnet"));
    assert_eq!(fs::read_to_string(&files[3]).unwrap(), BROKEN);
    for id in &known[..3] {
        assert_eq!(stand.health(*id, cx), Some(Health::Missing));
    }
}

#[gpui_kit::test]
fn the_question_before_a_project_goes_says_what_becomes_of_its_settings(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (shop, blog) = (stand.folder("shop"), stand.folder("blog"));
    let (kept, made) = (settings_file(&shop), settings_file(&blog));
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    fs::write(&kept, THEIRS).unwrap();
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
            ..Farewell::default()
        }
    );

    for (project, said) in [
        (
            shop,
            "The files on disk stay. Its .claude/settings.local.json gets back what it held \
             before Usta, byte for byte.",
        ),
        (
            blog,
            "The files on disk stay. Its .claude/settings.local.json goes: it held only \
             Usta's lines.",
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
    assert_eq!(looked(blog, cx), Farewell::default(), "it is known no more");
}
