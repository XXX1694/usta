use std::time::Duration;

use ade_core::forge::{Outcome, Standing};
use ade_ui::{ids, saved};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ClipboardItem, ElementId, TestAppContext, VisualTestContext};

use crate::queue_form::{opens_the_form, paused_queue, tasks};
use crate::queue_issue::{a_queue_beside_a_server, an_issue};
use crate::support::forge::{Server, pr_42};
use crate::support::keys::press;
use crate::support::settings::click;
use crate::support::stored::Stand;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{frame, wait_until};

const NOTE: &str = "- Receipts for expenses\n- [ ] Cover the exporter\n3. https://github.com/harbor/app/issues/12\n* #14\n• Shell completions\n";

fn pastes(text: &str, cx: &mut VisualTestContext) {
    let text = text.to_owned();
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(text)));
    press(cx, "cmd-v");
    frame(cx);
}

fn stands(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    frame(cx);
    cx.update(|window, _| window.try_find(id).is_some())
}

fn texts(stand: &Stand, cx: &mut VisualTestContext) -> Vec<String> {
    let tasks = tasks(stand, cx).into_iter();
    tasks.map(|task| task.name()).collect()
}

fn waits_for_so_many(stand: &Stand, many: usize, cx: &mut VisualTestContext) {
    wait_until(cx, "the tasks", |cx| {
        cx.executor().advance_clock(Duration::from_millis(500));
        tasks(stand, cx).len() == many
    });
}

#[gpui_kit::test]
fn five_pasted_lines_are_five_tasks_in_their_order(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.issues.lock().unwrap() = vec![
        an_issue(12, "Percent field accepts 120", "Type 120."),
        an_issue(14, "Rates are old", "Since May."),
    ];
    let (stand, _repo, cx) = a_queue_beside_a_server(&server, cx);
    pastes(NOTE, cx);
    for at in 0..5 {
        assert!(stands(ids::new_task_row(at), cx), "row {at}");
    }
    assert!(!stands(ids::new_task_row(5), cx));
    assert!(tasks(&stand, cx).is_empty(), "nothing goes by itself");
    press(cx, "enter");
    waits_for_so_many(&stand, 5, cx);
    assert_eq!(
        texts(&stand, cx),
        [
            "Receipts for expenses",
            "Cover the exporter",
            "Percent field accepts 120 #12",
            "Rates are old #14",
            "Shell completions",
        ]
    );
    let branches: Vec<Option<String>> = tasks(&stand, cx)
        .into_iter()
        .map(|task| task.issue.map(|issue| issue.branch))
        .collect();
    assert_eq!(branches[3].as_deref(), Some("issue-14-rates-are-old"));
    assert_eq!(branches[4], None);
}

#[gpui_kit::test]
fn only_what_is_ticked_goes_and_leaving_adds_nothing(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    pastes("- one\n- two\n- [x] three\n- four", cx);
    press(cx, "escape");
    wait_until(cx, "the form to close", |cx| {
        !cx.update(|window, cx| window.has_active_dialog(cx))
    });
    assert!(tasks(&stand, cx).is_empty(), "leaving adds none");
    opens_the_form(&stand, cx);
    pastes("- one\n- two\n- [x] three\n- four", cx);
    click(ids::new_task_row(1), cx);
    click(ids::NEW_TASK_ADD, cx);
    waits_for_so_many(&stand, 2, cx);
    assert_eq!(texts(&stand, cx), ["one", "four"], "three was done before");
}

#[gpui_kit::test]
fn a_list_can_stay_one_task(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    let text = "Two steps\nfirst the server\nthen the page";
    pastes(text, cx);
    assert!(stands(ids::NEW_TASK_LIST, cx));
    click(ids::NEW_TASK_AS_ONE, cx);
    assert!(!stands(ids::NEW_TASK_LIST, cx));
    press(cx, "enter");
    waits_for_so_many(&stand, 1, cx);
    assert_eq!(tasks(&stand, cx)[0].text, text);
}

fn puts_itself_by_and_comes_back(stand: &Stand, cx: &mut VisualTestContext) {
    wait_until(cx, "the way to the checks", |cx| {
        stands(ids::NEW_TASK_ADDS_CHECKS, cx)
    });
    click(ids::NEW_TASK_ADDS_CHECKS, cx);
    wait_until(cx, "the form to close", |cx| {
        !cx.update(|window, cx| window.has_active_dialog(cx))
    });
    pass(UNTIL_IT_STANDS, cx);
    opens_the_form(stand, cx);
}

fn a_form_that_leads_away(stand: &Stand, cx: &mut VisualTestContext) {
    opens_the_form(stand, cx);
    if !stands(ids::NEW_TASK_ADDS_CHECKS, cx) {
        cx.update(|window, cx| window.click(ids::NEW_TASK_CHECK, cx));
        frame(cx);
        press(cx, "down");
        press(cx, "enter");
    }
}

#[gpui_kit::test]
fn lines_typed_one_by_one_stay_one_task_when_the_form_comes_back(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    a_form_that_leads_away(&stand, cx);
    click(ids::NEW_TASK_TEXT, cx);
    cx.simulate_input("first the server");
    press(cx, "shift-enter");
    cx.simulate_input("then the page");
    puts_itself_by_and_comes_back(&stand, cx);
    assert!(!stands(ids::NEW_TASK_LIST, cx));
    press(cx, "enter");
    waits_for_so_many(&stand, 1, cx);
    assert_eq!(tasks(&stand, cx)[0].text, "first the server\nthen the page");
}

#[gpui_kit::test]
fn a_list_comes_back_as_a_list_with_its_ticks(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    a_form_that_leads_away(&stand, cx);
    click(ids::NEW_TASK_TEXT, cx);
    pastes("- one\n- two\n- three", cx);
    click(ids::new_task_row(1), cx);
    puts_itself_by_and_comes_back(&stand, cx);
    assert!(stands(ids::NEW_TASK_LIST, cx));
    press(cx, "enter");
    waits_for_so_many(&stand, 2, cx);
    assert_eq!(texts(&stand, cx), ["one", "three"]);
}

#[gpui_kit::test]
fn a_saved_request_of_several_lines_stays_one_task(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let text = "Run the checks\nFix what fails\nSay what is left";
    cx.update(|window, cx| saved::keep(text, None, window, cx));
    opens_the_form(&stand, cx);
    click(ids::SAVED_PROMPTS_CHOICE, cx);
    for key in ["down", "enter"] {
        press(cx, key);
    }
    frame(cx);
    cx.simulate_input("!");
    assert!(!stands(ids::NEW_TASK_LIST, cx));
    press(cx, "enter");
    waits_for_so_many(&stand, 1, cx);
    assert_eq!(tasks(&stand, cx)[0].text.replace('!', ""), text);
}

fn label(id: ElementId, cx: &mut VisualTestContext) -> Option<String> {
    frame(cx);
    cx.update(|window, _| window.try_find(id)?.label().map(str::to_owned))
}

#[gpui_kit::test]
fn a_row_says_whose_words_it_takes(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (mut closed, mut hiding) = an_issue(12, "Percent field accepts 120", "Type 120.");
    (closed.is_open, hiding.hid_something) = (false, true);
    let (mut own, body) = an_issue(14, "Rates are old", "Since May.");
    own.author.standing = Standing::Me;
    *server.issues.lock().unwrap() = vec![(closed, hiding), (own, body)];
    let (_stand, _repo, cx) = a_queue_beside_a_server(&server, cx);
    pastes("- #12\n- #14\n- words", cx);
    wait_until(cx, "the last issue", |cx| {
        cx.executor().advance_clock(Duration::from_millis(500));
        let told = label(ids::new_task_row_told(1), cx);
        told.is_some_and(|told| told.contains("issue-14"))
    });
    assert_eq!(
        label(ids::new_task_row_beware(0), cx).as_deref(),
        Some(
            "devon · outside contributor · Issue 12 is already closed · Hidden text was removed · \
             Claude will ask before each command here."
        )
    );
    assert_eq!(label(ids::new_task_row_beware(1), cx), None);
    assert_eq!(label(ids::new_task_row_beware(2), cx), None);
}

#[gpui_kit::test]
fn a_log_pasted_under_words_is_no_list(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    cx.simulate_input("Fix this:");
    press(cx, "shift-enter");
    pastes("error in a\nerror in b\nerror in c", cx);
    assert!(!stands(ids::NEW_TASK_LIST, cx));
    press(cx, "enter");
    waits_for_so_many(&stand, 1, cx);
}
