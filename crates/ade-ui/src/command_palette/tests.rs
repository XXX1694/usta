use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, SessionId, Stage, Store, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use gpui_kit::base::Root;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};

use super::{Palette, Target};
use crate::Shell;
use crate::cockpit::Talked;
use crate::tokens::motion;

fn talk(number: usize, words: &str) -> [BusEvent; 2] {
    let session = TaskSession::new(format!("Talk {number}"), "", "/work/harbor_app");
    let said = TraceEvent::new(session.id, Stage::Direct, "", TraceKind::Prompt, words);
    let said = said.with_payload(TracePayload::Text {
        text: words.to_owned(),
    });
    [
        BusEvent::Session(session.into()),
        BusEvent::Trace(said.into()),
    ]
}

fn open(store: Store, cx: &mut TestAppContext) -> (Entity<Palette>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    let built = Rc::new(RefCell::new(None));
    let slot = Rc::clone(&built);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(None, None, window, cx));
        *slot.borrow_mut() = Some(shell.clone());
        Root::new(shell, window, cx)
    });
    let shell: Entity<Shell> = built.borrow_mut().take().expect("the shell is built");
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::new(store), cx));
    let palette =
        cx.update(|window, cx| cx.new(|cx| Palette::new(cockpit, String::new(), window, cx)));
    cx.run_until_parked();
    (palette, cx)
}

fn types(palette: &Entity<Palette>, words: &str, cx: &mut VisualTestContext) {
    palette.update(cx, |palette, cx| palette.typed(words, cx));
    passes(motion::FAST, cx);
}

fn passes(time: Duration, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(time);
    cx.run_until_parked();
}

fn in_conversations(palette: &Entity<Palette>, cx: &mut VisualTestContext) -> Vec<String> {
    palette.read_with(cx, |palette, _| {
        let sections = palette.shown.iter();
        let mut talks = sections.filter(|section| section.title == "In conversations");
        let rows = talks.next().map(|section| section.rows.iter());
        let labels = rows.into_iter().flatten().map(|row| row.label.to_string());
        labels.collect()
    })
}

#[gpui_kit::test]
fn a_word_said_in_a_talk_leads_to_its_place(cx: &mut TestAppContext) {
    let store = Store::open_in_memory().unwrap();
    let kept = talk(1, "The lighthouse is painted white");
    store.record(&kept).unwrap();
    let BusEvent::Session(session) = &kept[0] else {
        panic!("a session comes first");
    };
    let session: SessionId = session.id;
    let (palette, cx) = open(store, cx);
    types(&palette, "li", cx);
    assert!(in_conversations(&palette, cx).is_empty(), "two letters");

    types(&palette, "lighthouses", cx);
    let found = in_conversations(&palette, cx);
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("Talk 1, "), "{found:?}");
    assert!(found[0].ends_with("The lighthouse is painted white"));
    let place = palette.read_with(cx, |palette, _| {
        let section = palette.shown.last().unwrap();
        match section.rows[0].target {
            Target::Place(place) => Some(place.session),
            _ => None,
        }
    });
    assert_eq!(place, Some(session));

    types(&palette, "дшпрерщгыу", cx);
    let found = in_conversations(&palette, cx);
    assert_eq!(found.len(), 1, "the other keyboard");
    types(&palette, "", cx);
    assert!(in_conversations(&palette, cx).is_empty());
}

#[gpui_kit::test]
fn twenty_talks_are_shown_at_once_and_the_rest_when_asked(cx: &mut TestAppContext) {
    let store = Store::open_in_memory().unwrap();
    for number in 0..25 {
        store.record(&talk(number, "The boat leaves")).unwrap();
    }
    let (palette, cx) = open(store, cx);
    types(&palette, "boat", cx);
    let found = in_conversations(&palette, cx);
    assert_eq!(found.len(), 21);
    assert_eq!(found[20], "Show more");
    palette.update(cx, |palette, cx| palette.show_more_talks(cx));
    passes(Duration::ZERO, cx);
    let found = in_conversations(&palette, cx);
    assert_eq!(found.len(), 25);
    assert!(!found.contains(&"Show more".to_owned()));
}

#[gpui_kit::test]
fn what_is_still_being_read_is_said(cx: &mut TestAppContext) {
    let (palette, cx) = open(Store::open_in_memory().unwrap(), cx);
    let note =
        |cx: &mut VisualTestContext| palette.read_with(cx, |palette, _| palette.talks.note());
    types(&palette, "lighthouse", cx);
    assert_eq!(note(cx), None, "everything is read and nothing is found");
    assert!(palette.read_with(cx, |palette, _| !palette.talks.is_asked()));
    palette.update(cx, |palette, cx| {
        let told = Talked {
            found: Vec::new(),
            is_whole: false,
        };
        palette.hear(told, cx);
    });
    assert_eq!(note(cx), Some("Older conversations are still being read"));
    palette.update(cx, |palette, cx| palette.says_it_searches(cx));
    assert_eq!(note(cx), Some("Searching…"));
}
