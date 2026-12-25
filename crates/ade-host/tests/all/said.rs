use std::time::{Duration, Instant};

use ade_core::{Store, TraceKind, Unsent, WindowId, time};

use crate::window::PATIENCE;
use crate::yard::Yard;

fn queued(words: &[&str]) -> Unsent {
    Unsent {
        queued: words.iter().map(|text| (*text).to_owned()).collect(),
        ..Unsent::default()
    }
}

async fn until(what: &str, is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_waits_in_a_chat_goes_out_when_the_last_window_is_gone() {
    let mut yard = Yard::opens().await;
    let chat = yard.begins_a_chat().await;
    yard.keeps(1, chat.id, queued(&["first", "then second"]))
        .await;
    until("the agent to stand", || !yard.read("started").is_empty()).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(yard.read("heard"), "", "a window looks and sends itself");
    let Yard { house, window, .. } = yard;
    drop(window);
    let at = |name: &str| house.folder.path().join(name);
    let heard = || std::fs::read_to_string(at("heard")).unwrap_or_default();
    until("both to be sent", || heard() == "first\nthen second\n").await;
    let store = Store::open(&at("usta.db")).unwrap();
    until("nothing to wait any more", || {
        store.unsent().unwrap().is_empty()
    })
    .await;
    assert_eq!(heard(), "first\nthen second\n", "each of them once");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_person_holds_back_stays_and_what_was_cut_comes_back() {
    let mut yard = Yard::opens().await;
    let chat = yard.begins_a_chat().await;
    let held = Unsent {
        is_held: true,
        ..queued(&["not yet"])
    };
    yard.keeps(1, chat.id, held.clone()).await;
    until("the agent to stand", || !yard.read("started").is_empty()).await;
    let Yard { house, window, .. } = yard;
    drop(window);
    tokio::time::sleep(Duration::from_secs(5)).await;
    let file = house.folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    assert_eq!(store.unsent().unwrap().get(&chat.id), Some(&held));
    assert!(!house.folder.path().join("heard").exists());

    let folder = house.stops().await;
    store
        .keep_unsent(chat.id, &queued(&["one", "two"]))
        .unwrap();
    store.message_sets_off(chat.id, time::now()).unwrap();
    let house = crate::house::House::keeping(folder).await;
    let window = house.lets_in(WindowId::new()).await;
    until("the message to come back", || {
        store.unsent().unwrap().get(&chat.id) == Some(&queued(&["one", "two"]))
    })
    .await;
    drop(window);
    let rows = store.last_page(chat.id, 50).unwrap().page.events;
    let refused = rows.iter().find(|row| row.kind == TraceKind::Error);
    assert_eq!(refused, None);
}
