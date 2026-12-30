use ade_core::{SAVED_PROMPTS_FILE, SavedPrompt};
use ade_ui::saved;
use ade_ui::{Shell, ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, Modifiers, TestAppContext, VisualTestContext};

use crate::queue_form::{opens_the_form, paused_queue, tasks};
use crate::support::agent::{ready, settle, written};
use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::yard::desk;
use crate::support::{agent_screen, frame, open, use_fake_agent, wait_until};

const RUN: &str = "Run the checks and fix what fails";

fn is_shown(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn kept(cx: &mut VisualTestContext) -> Vec<SavedPrompt> {
    cx.update(|_, cx| saved::all(cx).offered(None).cloned().collect())
}

fn keeps(text: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| saved::keep(text, None, window, cx));
    frame(cx);
}

fn says(cx: &mut VisualTestContext) -> String {
    let shown = cx.update(|_, cx| toasts::shown(cx));
    let last = shown.last().map(|toast| toast.message().to_string());
    last.unwrap_or_default()
}

fn types(text: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input(text, cx);
    });
    frame(cx);
}

fn chat<'a>(
    folder: &std::path::Path,
    cx: &'a mut TestAppContext,
) -> (
    Entity<Shell>,
    ade_core::SessionId,
    &'a mut VisualTestContext,
) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    use_fake_agent(&shell, folder, cx);
    let (_, id) = ready(&shell, folder, cx);
    settle(cx);
    (shell, id, cx)
}

#[gpui_kit::test]
fn a_saved_request_is_put_in_beside_the_draft_and_nothing_is_sent(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, id, cx) = chat(folder.path(), cx);
    assert!(
        !is_shown(ids::SAVED_PROMPTS, cx),
        "nothing saved, nothing new"
    );
    let had_examples = is_shown(ids::FIRST_TASKS, cx);

    keeps(RUN, cx);
    let prompt = kept(cx).remove(0);
    assert!(is_shown(ids::saved_prompt(prompt.id), cx));
    types("In Kazakh.", cx);
    click(ids::saved_prompt(prompt.id), cx);
    settle(cx);
    assert_eq!(written(&shell, cx), format!("In Kazakh.\n{RUN}"));
    assert!(!agent_screen(&shell, id, cx).contains("Run the checks"));

    types(" twice", cx);
    assert_eq!(kept(cx).remove(0).text, RUN, "the copy is changed, not it");

    let row = bounds(cx, ids::saved_prompt(prompt.id)).unwrap();
    cx.simulate_mouse_move(row.center(), None, Modifiers::default());
    settle(cx);
    click(ids::saved_prompt_remove(prompt.id), cx);
    assert!(kept(cx).is_empty());
    assert_eq!(is_shown(ids::FIRST_TASKS, cx), had_examples);
    let undo = cx.update(|_, cx| toasts::shown(cx)).pop().unwrap();
    assert!(undo.message().contains("bring it back"));
    cx.update(|window, _| assert!(window.try_find(ids::TOASTS).is_some()));
    press_the_toast(cx);
    assert_eq!(kept(cx), [prompt]);
}

fn press_the_toast(cx: &mut VisualTestContext) {
    for id in 0..32 {
        if is_shown(ids::toast(id), cx) {
            click(ids::toast(id), cx);
        }
    }
}

#[gpui_kit::test]
fn a_key_is_not_saved_and_the_person_is_told(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (_, _, cx) = chat(folder.path(), cx);
    keeps(
        &format!("deploy with sk-ant-api03-{}", "aB3dE5fG7h".repeat(4)),
        cx,
    );
    assert!(kept(cx).is_empty());
    assert!(says(cx).contains("holds a key"));
}

#[gpui_kit::test]
fn a_saved_request_lives_on_after_a_restart(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join(SAVED_PROMPTS_FILE);
    let of_usta = file.clone();
    cx.update(|cx| saved::install(Some(of_usta), cx));
    let (_, cx) = open(cx, None);
    keeps(RUN, cx);
    wait_until(cx, "the file to be written", |cx| {
        frame(cx);
        file.exists()
    });
    let before = kept(cx);
    cx.update(|_, cx| saved::install(None, cx));
    assert!(kept(cx).is_empty());
    cx.update(|_, cx| saved::install(Some(file.clone()), cx));
    assert_eq!(kept(cx), before);
}

#[gpui_kit::test]
fn the_palette_finds_a_saved_request_and_puts_it_in(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, id, cx) = chat(folder.path(), cx);
    keeps(RUN, cx);
    types("First:", cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("fix what fails", cx));
    settle(cx);
    settle(cx);
    press(cx, "enter");
    settle(cx);
    assert_eq!(written(&shell, cx), format!("First:\n{RUN}"));
    assert!(!agent_screen(&shell, id, cx).contains("Run the checks"));
}

#[gpui_kit::test]
fn a_saved_request_with_no_project_in_view_stands_in_the_form(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let in_view = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.selected_session().is_some());
    assert!(!in_view);
    keeps(RUN, cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("fix what fails", cx));
    settle(cx);
    settle(cx);
    press(cx, "enter");
    settle(cx);
    press(cx, "enter");
    settle(cx);
    let queued = shell.read_with(cx, |shell, cx| {
        let session = shell.session().read(cx);
        let shown = desk.cockpit.read(cx).shown_session();
        shown.map(|shown| session.queued(shown))
    });
    assert_eq!(queued, Some(vec![RUN.to_owned()]));
}

#[gpui_kit::test]
fn a_saved_request_is_added_to_what_is_written_in_the_form(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    assert!(bounds(cx, ids::SAVED_PROMPTS_CHOICE).is_none());
    cx.update(|window, cx| saved::keep("Run the checks", None, window, cx));
    frame(cx);
    cx.simulate_input("Fix the total.");
    cx.update(|window, cx| window.click(ids::SAVED_PROMPTS_CHOICE, cx));
    frame(cx);
    for key in ["down", "enter"] {
        press(cx, key);
    }
    assert!(tasks(&stand, cx).is_empty(), "nothing is sent");
    press(cx, "enter");
    wait_until(cx, "the task to be in the queue", |cx| {
        tasks(&stand, cx).len() == 1
    });
    let all = tasks(&stand, cx);
    assert_eq!(all[0].text, "Fix the total.\nRun the checks");
}
