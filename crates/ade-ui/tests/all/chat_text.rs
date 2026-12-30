use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Packing, SessionId, Store, TaskSession, TraceEvent, TraceKind, time,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::shortcuts::CopyConversation;
use ade_ui::{Shell, toasts, transcript};
use chrono::TimeDelta;
use gpui_kit::{ClipboardItem, Entity, TestAppContext, VisualTestContext};

use crate::pages::spoken;
use crate::support::keys::bind;
use crate::support::{
    cockpit, command_said, feed, frame, open, open_session, project, session, wait_until,
};

const TURNS: usize = 250;
const LONG_AGO: i64 = 45;

fn key() -> String {
    format!("sk-ant-api03-{}", "aB3dE5fG7h".repeat(4))
}

fn turn(of: &TaskSession, number: usize) -> Vec<TraceEvent> {
    let home = std::env::home_dir().unwrap_or_default();
    let secret = home.join("private/notes/of_mine.txt");
    let command = format!("cat {} {}", secret.display(), "x".repeat(number % 7));
    vec![
        spoken(
            of,
            TraceKind::Prompt,
            format!("task {number} with {}", key()),
        ),
        command_said(of, &command, &"a long output\n".repeat(200)),
        spoken(of, TraceKind::Message, format!("**done** {number}")),
    ]
}

struct Kept<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    id: SessionId,
    cx: &'a mut VisualTestContext,
}

fn an_old_chat(cx: &mut TestAppContext) -> Kept<'_> {
    let harbor = project("harbor_app");
    let began = time::now() - TimeDelta::days(LONG_AGO);
    let mut of = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    of.updated_at = began;
    let store = Arc::new(Store::open_in_memory().unwrap());
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(of.clone())),
    ];
    store.record(&known).unwrap();
    let told = (0..TURNS).flat_map(|number| turn(&of, number)).enumerate();
    let told = told.map(|(second, event)| {
        let at = began + TimeDelta::seconds(second as i64);
        BusEvent::Trace(Arc::new(event.with_timestamps(at, Some(at))))
    });
    store.record(&told.collect::<Vec<_>>()).unwrap();
    let mut packing = Packing::default();
    while store.pack_old_details(time::now(), &mut packing).unwrap() {}
    assert!(packing.events > 0, "it is old enough to be packed");
    let (shell, cx) = open(cx, None);
    let cockpit = bind(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    feed(&shell, cx, known);
    open_session(&shell, cx, of.id);
    Kept {
        shell,
        cockpit,
        id: of.id,
        cx,
    }
}

fn holds_the_whole(text: &str) {
    let mut from = 0;
    for number in 0..TURNS {
        for words in [format!("task {number} with"), format!("**done** {number}")] {
            let at = text[from..].find(&words);
            from += at.unwrap_or_else(|| panic!("{words} is missing or out of order"));
        }
    }
    let commands = text.lines().filter(|line| line.starts_with("- "));
    assert_eq!(commands.count(), TURNS, "one line for one act");
    let home = std::env::home_dir().unwrap_or_default();
    let home = home.display().to_string();
    for hidden in [key().as_str(), "a long output"] {
        assert!(!text.contains(hidden), "{hidden}");
    }
    if home.len() > 1 {
        assert!(!text.contains(&format!("{home}/")), "the home folder");
    }
}

#[gpui_kit::test]
fn a_long_old_chat_is_copied_whole_and_without_keys(cx: &mut TestAppContext) {
    let chat = an_old_chat(cx);
    let nothing = ClipboardItem::new_string(String::new());
    chat.cx.update(|_, cx| cx.write_to_clipboard(nothing));
    chat.cx.dispatch_action(CopyConversation);
    let copied = |cx: &mut VisualTestContext| {
        let copied = cx.update(|_, cx| cx.read_from_clipboard()?.text());
        copied.filter(|text| !text.is_empty())
    };
    wait_until(chat.cx, "the conversation to be copied", |cx| {
        frame(cx);
        copied(cx).is_some()
    });
    holds_the_whole(&copied(chat.cx).unwrap());
    assert_eq!(cockpit(&chat.shell, chat.cx), chat.cockpit);
}

#[gpui_kit::test]
fn a_chat_is_saved_as_a_file_that_can_be_read(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let chat = an_old_chat(cx);
    let (cockpit, id) = (chat.cockpit.clone(), chat.id);
    chat.cx
        .update(|window, cx| transcript::save(&cockpit, id, window, cx));
    wait_until(chat.cx, "the place to be asked for", |cx| {
        frame(cx);
        cx.did_prompt_for_new_path()
    });
    let file = folder.path().join("talk.md");
    let chosen = file.clone();
    chat.cx.simulate_new_path_selection(|_| Some(chosen));
    wait_until(chat.cx, "the file to be written", |cx| {
        frame(cx);
        cx.update(|_, cx| !toasts::shown(cx).is_empty())
    });
    let text = std::fs::read_to_string(file).unwrap();
    assert!(text.starts_with("# Biometric unlock\n\nharbor_app\n"));
    holds_the_whole(&text);
}
