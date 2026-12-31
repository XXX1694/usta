use std::sync::Arc;

use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::{ids, prefs};
use ade_voice::{HearFail, Lang};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use crate::editor_page::bench;
use crate::files_tree::yard;
use crate::queue_form::{opens_the_form, paused_queue, tasks};
use crate::support::agent::{write, written};
use crate::support::ears::{Ears, begins, ends, looks, part};
use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::settings::click;
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, open_session, project, session, wait_until};

const UNTIL_THE_REASON_GOES: Duration = Duration::from_secs(9);

pub fn label(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Option<String> {
    let id = id.into();
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(str::to_owned)
    })
}

#[gpui_kit::test]
fn without_a_microphone_the_composer_stays_alive(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let chat: TaskSession = session(&harbor, "Voice", AgentStatus::Idle);
    let id = chat.id;
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(chat)),
        ],
    );
    open_session(&shell, cx, id);
    write(cx, "still here", "");
    assert_eq!(written(&shell, cx), "still here");
    #[cfg(not(target_os = "macos"))]
    {
        use ade_voice::{HearFail, Hearing};
        let fail = Hearing::open().unwrap_err();
        assert_eq!(fail, HearFail::Unavailable);
        assert!(!fail.to_string().is_empty());
    }
}

#[gpui_kit::test]
fn the_task_of_the_queue_is_dictated_and_not_sent(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let ears = Ears::on(cx);
    opens_the_form(&stand, cx);
    cx.simulate_input("First");
    let strip = part(ids::NEW_TASK_TEXT, ids::COMPOSER_VOICE);
    begins(cx);
    let told = label(cx, strip.clone());
    assert_eq!(told.as_deref(), Some(ade_words::voice::listening()));
    ears.say("cover the exporter with tests.", cx);
    ends(cx);
    assert!(bounds(cx, strip).is_none());
    assert!(
        cx.update(|window, cx| window.has_active_dialog(cx)),
        "nothing is sent"
    );
    assert!(tasks(&stand, cx).is_empty());

    ears.say("", cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    let mic = part(ids::NEW_TASK_TEXT, ids::COMPOSER_MIC_MARK);
    click(mic.clone(), cx);
    ears.say("And with a film.", cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    click(mic, cx);
    looks(cx);
    click(ids::NEW_TASK_ADD, cx);
    wait_until(cx, "the task", |cx| tasks(&stand, cx).len() == 1);
    assert_eq!(
        tasks(&stand, cx)[0].draft().text,
        "First cover the exporter with tests. And with a film."
    );
}

#[gpui_kit::test]
fn a_reason_is_told_beside_the_field_and_goes_by_itself(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let ears = Ears::on(cx);
    opens_the_form(&stand, cx);
    for (fail, words) in [
        (HearFail::NoDevice, ade_words::voice::no_microphone()),
        (HearFail::NoPermission, ade_words::voice::no_permission()),
        (HearFail::Unavailable, ade_words::voice::unavailable()),
    ] {
        *ears.lacks.lock().unwrap() = Some(fail);
        begins(cx);
        let strip = part(ids::NEW_TASK_TEXT, ids::COMPOSER_VOICE);
        assert_eq!(label(cx, strip).as_deref(), Some(words));
    }
    cx.simulate_input("typed");
    cx.executor().advance_clock(UNTIL_THE_REASON_GOES);
    cx.run_until_parked();
    pass(3, cx);
    assert!(bounds(cx, part(ids::NEW_TASK_TEXT, ids::COMPOSER_VOICE)).is_none());
}

#[gpui_kit::test]
fn words_come_to_the_chat_they_were_said_in(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let ears = Ears::on(cx);
    let harbor = project("harbor_app");
    let chats = ["One", "Two"].map(|title| session(&harbor, title, AgentStatus::Idle));
    let [one, two] = [chats[0].id, chats[1].id];
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend(chats.map(Arc::new).map(BusEvent::Session));
    feed(&shell, cx, events);
    open_session(&shell, cx, one);
    write(cx, "add", "");
    ears.says.lock().unwrap().push_str("coup");
    begins(cx);
    assert_eq!(written(&shell, cx), "add coup");
    assert!(bounds(cx, ids::COMPOSER_VOICE).is_some());
    open_session(&shell, cx, two);
    assert!(
        bounds(cx, ids::COMPOSER_VOICE).is_none(),
        "it is not said here"
    );
    ears.say("coupons", cx);
    assert_eq!(written(&shell, cx), "");
    open_session(&shell, cx, one);
    assert_eq!(written(&shell, cx), "add coupons");
    ears.say("coupons and more", cx);
    ends(cx);
    assert_eq!(written(&shell, cx), "add coupons and more");
}

#[gpui_kit::test]
fn a_search_hears_words_without_the_end_of_a_sentence(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let ears = Ears::on(cx);
    press(cx, "cmd-,");
    press(cx, "cmd-f");
    pass(2, cx);
    ears.hear("Notifications.", cx);
    assert!(bounds(cx, ids::SETTINGS_SYSTEM_CHAPTER).is_some());
    assert!(bounds(cx, ids::SETTINGS_LOOK_CHAPTER).is_none());
    assert_eq!(*ears.asked.lock().unwrap(), [Lang::English]);
    assert!(!cx.update(|_, cx| prefs::read(cx).vim_keys));

    press(cx, "cmd-k");
    pass(3, cx);
    ears.hear("Settings.", cx);
    press(cx, "enter");
    pass(3, cx);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn a_word_is_found_in_a_file_by_voice(cx: &mut TestAppContext) {
    let (_shell, mut bench) = bench(cx);
    let ears = Ears::on(bench.cx);
    let path = bench.file("total.txt", "total = 1\nother = 2\ntotal = 3\n");
    bench.opens(&path);
    bench.presses("cmd-f");
    ears.hear("Total.", bench.cx);
    bench
        .cx
        .executor()
        .advance_clock(Duration::from_millis(400));
    frame(bench.cx);
    let count = bench
        .page
        .read_with(bench.cx, |page, _| page.finding().unwrap().count());
    assert_eq!(count, (1, 2));
}

#[gpui_kit::test]
fn a_word_is_found_in_the_project_by_voice(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["lib/basket.dart"]);
    std::fs::write(yard.path("lib/basket.dart"), "int weight = 0;\n").unwrap();
    let ears = Ears::on(yard.cx);
    yard.presses("cmd-shift-f");
    ears.hear("weight", yard.cx);
    let page = yard.page.clone();
    wait_until(yard.cx, "the word", |cx| {
        cx.executor().advance_clock(Duration::from_millis(100));
        page.read_with(cx, |page, _| {
            let hunt = page.hunt();
            hunt.is_some_and(|hunt| hunt.model().files().len() == 1)
        })
    });
}
