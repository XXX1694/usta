use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent};
use ade_ui::ids;
use ade_voice::{Fail, HearFail, Lang, Pack, SayFail};
use gpui_kit::component::input::Escape;
use gpui_kit::{TestAppContext, VisualTestContext};

use super::voice::label;
use crate::support::agent::{write, written};
use crate::support::ears::{Ears, begins, ends, keeps_pressing_now, looks, presses_now};
use crate::support::keys::{bind, press};
use crate::support::settings::click;
use crate::support::{feed, open, open_session, project, session};

const A_WHILE: Duration = Duration::from_secs(9);

struct Chat<'a> {
    shell: gpui_kit::Entity<ade_ui::Shell>,
    ears: Arc<Ears>,
    cx: &'a mut VisualTestContext,
}

fn chat(cx: &mut TestAppContext) -> Chat<'_> {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let ears = Ears::on(cx);
    let harbor = project("harbor_app");
    let chat = session(&harbor, "One", AgentStatus::Idle);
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
    Chat { shell, ears, cx }
}

impl Chat<'_> {
    fn written(&mut self) -> String {
        written(&self.shell, self.cx)
    }

    fn says(&mut self, words: &str) {
        self.ears.say(words, self.cx);
    }

    fn told(&mut self) -> Option<String> {
        label(self.cx, ids::COMPOSER_VOICE)
    }
}

fn presses_the_chord(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.dispatch_action(ade_ui::shortcuts::Dictate);
    looks(cx);
}

#[gpui_kit::test]
fn the_words_change_in_the_field_while_the_person_speaks(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    write(chat.cx, "Please", "");
    begins(chat.cx);
    chat.says("roll back");
    assert_eq!(chat.written(), "Please roll back");
    chat.says("roll back the last comment");
    chat.says("roll back the last commit.");
    assert_eq!(chat.written(), "Please roll back the last commit.");
    chat.cx.simulate_input(" Now");
    chat.says("roll back the last commit. Thanks.");
    assert_eq!(
        chat.written(),
        "Please roll back the last commit. Thanks. Now"
    );
    ends(chat.cx);
    assert!(chat.told().is_none());
    assert_eq!(
        chat.written(),
        "Please roll back the last commit. Thanks. Now"
    );
}

#[gpui_kit::test]
fn who_changes_the_words_by_hand_ends_the_dictation(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    chat.says("one two");
    press(chat.cx, "backspace");
    looks(chat.cx);
    assert!(chat.told().is_none());
    chat.says("one two three");
    assert_eq!(chat.written(), "one tw");
}

#[gpui_kit::test]
fn a_key_that_is_kept_down_does_not_stop_what_it_began(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    for _ in 0..8 {
        chat.cx
            .update(|window, cx| keeps_pressing_now(true, window, cx));
        looks(chat.cx);
    }
    assert!(chat.told().is_some());
    ends(chat.cx);
    chat.cx.executor().advance_clock(A_WHILE);
    for _ in 0..8 {
        press(chat.cx, "cmd-d");
        looks(chat.cx);
    }
    assert!(chat.told().is_some(), "the repeated chord began it once");
}

#[gpui_kit::test]
fn escape_ends_the_dictation_and_keeps_the_words(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    chat.says("keep this");
    press(chat.cx, "escape");
    looks(chat.cx);
    assert!(chat.told().is_none());
    assert_eq!(chat.written(), "keep this");
}

#[gpui_kit::test]
fn the_chord_begins_in_the_message_and_ends_from_anywhere(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.cx.update(|window, cx| window.blur(cx));
    presses_the_chord(chat.cx);
    chat.says("from anywhere");
    assert_eq!(chat.written(), "from anywhere");
    chat.cx.update(|window, cx| window.blur(cx));
    presses_the_chord(chat.cx);
    assert!(chat.told().is_none());
}

#[gpui_kit::test]
fn a_microphone_left_alone_goes_off(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    chat.says("and then");
    chat.cx.executor().advance_clock(Duration::from_secs(20));
    looks(chat.cx);
    assert!(chat.told().is_some());
    chat.says("and then more");
    chat.cx.executor().advance_clock(Duration::from_secs(20));
    looks(chat.cx);
    assert!(chat.told().is_some(), "every word begins the wait anew");
    chat.cx.executor().advance_clock(Duration::from_secs(11));
    looks(chat.cx);
    looks(chat.cx);
    assert!(chat.told().is_none());
    assert_eq!(chat.written(), "and then more");
}

#[gpui_kit::test]
fn who_is_not_heard_is_told_so(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    ends(chat.cx);
    let nothing = ade_words::voice::heard_nothing();
    assert_eq!(chat.told().as_deref(), Some(nothing));
}

#[gpui_kit::test]
fn the_language_is_said_and_the_next_dictation_begins_with_it(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    *chat.ears.speaks.lock().unwrap() = Some(Lang::Russian);
    chat.says("привет");
    let russian = ade_words::voice::listening_in(ade_words::voice::russian());
    assert_eq!(chat.told(), Some(russian));
    ends(chat.cx);
    begins(chat.cx);
    let asked = chat.ears.asked.lock().unwrap().clone();
    assert_eq!(asked, [Lang::English, Lang::Russian]);
}

#[gpui_kit::test]
fn a_language_on_its_way_can_be_called_off(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    *chat.ears.fetches.lock().unwrap() = Some((Lang::Kazakh, 40));
    looks(chat.cx);
    let kazakh = ade_words::voice::kazakh();
    let told = ade_words::voice::downloading_a_language(kazakh, 40);
    assert_eq!(chat.told(), Some(told));
    ends(chat.cx);
    assert!(chat.told().is_some(), "the words wait for their language");
    chat.ears.says.lock().unwrap().push_str("what is here");
    click(ids::COMPOSER_VOICE_CANCEL, chat.cx);
    looks(chat.cx);
    assert!(chat.told().is_none());
    assert_eq!(chat.written(), "what is here");
}

#[gpui_kit::test]
fn what_was_heard_stays_when_the_microphone_goes_away(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    chat.says("half a thought");
    *chat.ears.fails.lock().unwrap() = Some(Fail::Hear(HearFail::NoDevice));
    looks(chat.cx);
    let gone = ade_words::voice::no_microphone();
    assert_eq!(chat.told().as_deref(), Some(gone));
    assert_eq!(chat.written(), "half a thought");
    let broken = Fail::Say(SayFail::BadPack(Pack::EnRuUk));
    *chat.ears.fails.lock().unwrap() = Some(broken);
    begins(chat.cx);
    looks(chat.cx);
    let damaged = ade_words::voice::damaged();
    assert_eq!(chat.told().as_deref(), Some(damaged));
}

#[gpui_kit::test]
fn escape_does_not_wait_for_a_language_on_its_way(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    begins(chat.cx);
    chat.says("what is here");
    *chat.ears.fetches.lock().unwrap() = Some((Lang::Kazakh, 40));
    looks(chat.cx);
    press(chat.cx, "escape");
    looks(chat.cx);
    assert!(chat.told().is_none());
    assert_eq!(chat.written(), "what is here");
}

#[gpui_kit::test]
fn escape_calls_the_first_pack_off_and_no_microphone_opens(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.ears.is_new_here.store(true, Ordering::Relaxed);
    chat.cx.executor().advance_clock(A_WHILE);
    chat.cx.update(presses_now);
    chat.cx
        .update(|window, cx| window.dispatch_action(Box::new(Escape), cx));
    looks(chat.cx);
    let stopped = ade_words::voice::download_stopped();
    assert_eq!(chat.told().as_deref(), Some(stopped));
    assert!(chat.ears.asked.lock().unwrap().is_empty());
    begins(chat.cx);
    assert_eq!(chat.ears.asked.lock().unwrap().len(), 1);
}

#[gpui_kit::test]
fn who_leaves_while_the_microphone_opens_is_not_listened_to(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.cx.executor().advance_clock(A_WHILE);
    chat.cx.update(presses_now);
    chat.cx.deactivate_window();
    looks(chat.cx);
    assert!(chat.told().is_some(), "the question of macOS may still go");
    chat.cx.executor().advance_clock(Duration::from_secs(3));
    looks(chat.cx);
    looks(chat.cx);
    let nothing = ade_words::voice::heard_nothing();
    assert_eq!(chat.told().as_deref(), Some(nothing));
}
