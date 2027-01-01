use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    BusEvent, PermissionDecision, QueueStep, QueueTaskId, Store, TaskSession, TracePayload,
    UserReply, WindowId, wire,
};
use ade_host::wire::{Outfit, Spawn, ToHost, ToWindow, When};
use ade_host::{Frame, Lamp, Roll};

use crate::house::House;
use crate::window::{PATIENCE, Window, shell};
use crate::yard::{Yard, a_folder_with_a_shop, executable, outfit};

const LAMP: &str = r#"#!/bin/sh
echo lit >> '@ROOT@/lamp-lit'
(
  said=1
  while :; do
    until [ -e "@ROOT@/lamp-says-$said" ]; do sleep 0.05; done
    cat "@ROOT@/lamp-says-$said"
    said=$((said + 1))
  done
) &
says=$!
cat >> '@ROOT@/lamp-heard'
kill $says 2> /dev/null
echo out >> '@ROOT@/lamp-out'
"#;
const FALLS: &str = "#!/bin/sh\necho lit >> '@ROOT@/lamp-lit'\n";
const HEAD: usize = 5;
const ONLY_ANSWERS: &str = "the lamp only answers a card";

fn lamp_of(folder: &Path, script: &str) -> Lamp {
    let root = folder.canonicalize().unwrap();
    let program = root.join("lamp");
    executable(
        &program,
        &script.replace("@ROOT@", &root.display().to_string()),
    );
    Lamp {
        program,
        args: Vec::new(),
        again_after: Duration::from_millis(20),
    }
}

fn heard(root: &Path) -> Vec<ToWindow> {
    let bytes = fs::read(root.join("lamp-heard")).unwrap_or_default();
    let (mut rest, mut all) = (&bytes[..], Vec::new());
    while let Some((head, after)) = rest.split_first_chunk::<HEAD>() {
        let [a, b, c, d, kind] = *head;
        let length = usize::try_from(u32::from_be_bytes([a, b, c, d])).unwrap();
        let Some((body, after)) = after.split_at_checked(length) else {
            break;
        };
        let body = body.to_vec();
        all.extend(ToWindow::read(&Frame { kind, body }).unwrap());
        rest = after;
    }
    all
}

fn lines_of(root: &Path, name: &str) -> usize {
    fs::read_to_string(root.join(name))
        .unwrap_or_default()
        .lines()
        .count()
}

fn says(root: &Path, batch: usize, words: &[ToHost]) {
    let bytes = words
        .iter()
        .flat_map(|said| said.frame().unwrap().bytes().unwrap());
    let bytes: Vec<u8> = bytes.collect();
    let ready = root.join(format!("lamp-says-{batch}"));
    fs::write(ready.with_extension("new"), bytes).unwrap();
    fs::rename(ready.with_extension("new"), ready).unwrap();
}

async fn until<T>(what: &str, mut looks: impl FnMut() -> Option<T>) -> T {
    let begun = Instant::now();
    loop {
        if let Some(found) = looks() {
            return found;
        }
        assert!(begun.elapsed() < PATIENCE, "{what} did not come");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn step_of(root: &Path, id: QueueTaskId) -> Option<QueueStep> {
    let store = Store::open(&root.join("usta.db")).ok()?;
    let tasks = store.queue().ok()?;
    tasks
        .iter()
        .find(|task| task.id == id)
        .map(|task| task.step)
}

async fn a_yard_with(script: &str, menu_bar: bool) -> (Yard, PathBuf) {
    let (folder, shop) = a_folder_with_a_shop();
    let lamp = lamp_of(folder.path(), script);
    let mut yard = Yard::with_a_lamp(folder, shop, lamp).await;
    let root = yard.house.folder.path().canonicalize().unwrap();
    the_switch_is(&mut yard.window, &root, menu_bar).await;
    (yard, root)
}

async fn the_switch_is(window: &mut Window, root: &Path, menu_bar: bool) {
    let told = Outfit {
        menu_bar,
        ..outfit(root)
    };
    window.says(ToHost::Outfit(told.clone())).await;
    until("the host to keep what the window wears", || {
        let kept = fs::read(root.join("host/queue.json")).ok()?;
        let kept: Outfit = serde_json::from_slice(&kept).ok()?;
        (kept == told).then_some(())
    })
    .await;
}

fn refusals(root: &Path) -> Vec<(Option<u64>, String)> {
    let refused = heard(root).into_iter().filter_map(|said| match said {
        ToWindow::Refused(refusal) => Some((refusal.event, refusal.why)),
        _ => None,
    });
    refused.collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn who_waits_with_the_window_closed_is_told_and_answered_through_the_guard() {
    let (mut yard, root) = a_yard_with(LAMP, true).await;
    let id = yard.adds(yard.draft("one asks")).await;
    let card = yard.shows_a_card().await;
    let asked = yard.is_in(id, QueueStep::Asked).await;
    let terminal = yard.terminal_of(asked.session_id.unwrap()).await.unwrap();
    assert_eq!(lines_of(&root, "lamp-lit"), 0, "a window is open");
    let TracePayload::Permission { request_id, .. } = &card.payload else {
        unreachable!("a request was waited for");
    };
    let Yard { house, window, .. } = yard;
    drop(window);

    let waits = |roll: &Roll| roll.cards().any(|number| number == request_id);
    let roll = until("the roll with the one who waits", || {
        let mut rolls = heard(&root).into_iter().filter_map(|said| match said {
            ToWindow::Roll(roll) => Some(roll),
            _ => None,
        });
        rolls.find(waits)
    })
    .await;
    assert_eq!((roll.works, roll.waiting()), (0, 1));
    assert_eq!(roll.waits[0].session.id, card.session_id);
    assert_eq!(lines_of(&root, "lamp-lit"), 1);

    let reply = |request: &str, decision, reason: Option<&str>| {
        BusEvent::Reply(Arc::new(UserReply::Permission {
            session_id: card.session_id,
            request_id: request.to_owned(),
            decision,
            reason: reason.map(str::to_owned),
        }))
    };
    let told = |number, event: &BusEvent| ToHost::Publish(number, wire::write(event).unwrap());
    let spawned = root.join("spawned");
    let touches = format!("touch '{}'", spawned.display());
    let stranger = BusEvent::Session(Arc::new(TaskSession::new("From the lamp", "", "/work")));
    let (once, always) = (
        PermissionDecision::AllowOnce,
        PermissionDecision::AllowAlways,
    );
    let not_its_words = [
        ToHost::Spawn(Spawn::of(
            ade_core::TerminalId::new(),
            None,
            &shell(&touches),
        )),
        ToHost::Input(terminal, b"yes\r".to_vec()),
        ToHost::Stop(When::Now),
        told(1, &stranger),
        told(2, &reply(request_id, always, None)),
        told(3, &reply("guessed", once, None)),
        told(4, &reply(request_id, once, Some("and go on"))),
    ];
    says(&root, 1, &not_its_words);
    let refused = until("every refusal", || {
        Some(refusals(&root)).filter(|all| all.len() == not_its_words.len())
    })
    .await;
    let (plain, numbered): (Vec<_>, Vec<_>) =
        refused.iter().partition(|(event, _)| event.is_none());
    assert!(
        plain.iter().all(|(_, why)| why == ONLY_ANSWERS),
        "{plain:?}"
    );
    assert_eq!(plain.len(), 3, "no terminal, no typing, no stop");
    let numbers: Vec<Option<u64>> = numbered.iter().map(|(event, _)| *event).collect();
    assert_eq!(
        numbers,
        [Some(1), Some(2), Some(3), Some(4)],
        "{numbered:?}"
    );
    assert_eq!(
        fs::read_to_string(root.join("answers")).unwrap_or_default(),
        ""
    );
    assert_eq!(step_of(&root, id), Some(QueueStep::Asked));

    says(&root, 2, &[told(5, &reply(request_id, once, None))]);
    until("the word that the answer was heard", || {
        heard(&root).contains(&ToWindow::Heard(5)).then_some(())
    })
    .await;
    until("the task to end", || {
        (step_of(&root, id) == Some(QueueStep::Done)).then_some(())
    })
    .await;
    let answers = fs::read_to_string(root.join("answers")).unwrap();
    assert_eq!(answers.matches("\"allow\"").count(), 1, "{answers}");
    until("the lamp to go out when nobody is left", || {
        (lines_of(&root, "lamp-out") == 1).then_some(())
    })
    .await;
    assert_eq!(lines_of(&root, "lamp-lit"), 1);
    assert!(!spawned.exists(), "the lamp starts nothing");
    let typed = fs::read_to_string(root.join("raw")).unwrap_or_default();
    assert!(!typed.contains("yes"), "the lamp types nothing: {typed}");
    drop(house);
}

async fn lets_go_and_ends(house: &House, root: &Path, id: QueueTaskId) {
    fs::write(root.join("let-go"), "").unwrap();
    until("the task to end", || {
        (step_of(root, id) == Some(QueueStep::Done)).then_some(())
    })
    .await;
    fs::remove_file(root.join("let-go")).unwrap();
    drop(house.lets_in(WindowId::new()).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_lamp_burns_only_by_the_word_of_a_person_and_goes_out_when_a_window_comes() {
    let (mut yard, root) = a_yard_with(LAMP, false).await;
    let id = yard.adds(yard.draft("one holds")).await;
    yard.is_in(id, QueueStep::Working).await;
    let Yard {
        house,
        window,
        shop,
        ..
    } = yard;
    drop(window);
    lets_go_and_ends(&house, &root, id).await;
    assert_eq!(lines_of(&root, "lamp-lit"), 0, "nobody asked for a sign");

    let mut window = house.lets_in(WindowId::new()).await;
    the_switch_is(&mut window, &root, true).await;
    let draft = ade_core::QueueDraft::new(shop.id, "two broods");
    let add = ade_core::QueueAsk::new(ade_core::QueueDo::Add(draft));
    window.says(ToHost::Queue(add)).await;
    let second = until("the second task to work", || {
        let store = Store::open(&root.join("usta.db")).ok()?;
        let tasks = store.queue().ok()?;
        let works = |task: &&ade_core::QueuedTask| task.step == QueueStep::Working;
        tasks.iter().find(works).map(|task| task.id)
    })
    .await;
    assert_eq!(lines_of(&root, "lamp-lit"), 0, "a window is open");
    drop(window);
    until("the lamp to be lit", || {
        (lines_of(&root, "lamp-lit") == 1).then_some(())
    })
    .await;
    let roll = until("the roll with the one who works", || {
        heard(&root).into_iter().find_map(|said| match said {
            ToWindow::Roll(roll) if roll.works == 1 => Some(roll),
            _ => None,
        })
    })
    .await;
    assert_eq!(roll.waiting(), 0);

    let mut window = house.lets_in(WindowId::new()).await;
    until("the lamp to go out before a window", || {
        (lines_of(&root, "lamp-out") == 1).then_some(())
    })
    .await;
    the_switch_is(&mut window, &root, false).await;
    drop(window);
    lets_go_and_ends(&house, &root, second).await;
    assert_eq!(lines_of(&root, "lamp-lit"), 1, "the switch is off again");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lamp_that_falls_is_lit_three_times_and_then_only_at_the_next_need() {
    let (mut yard, root) = a_yard_with(FALLS, true).await;
    let id = yard.adds(yard.draft("one holds")).await;
    yard.is_in(id, QueueStep::Working).await;
    let Yard { house, window, .. } = yard;
    drop(window);
    until("the third try", || {
        (lines_of(&root, "lamp-lit") == 3).then_some(())
    })
    .await;
    let window = house.lets_in(WindowId::new()).await;
    assert_eq!(lines_of(&root, "lamp-lit"), 3, "it waits for the next need");
    drop(window);
    until("a new try after a window came and went", || {
        (lines_of(&root, "lamp-lit") > 3).then_some(())
    })
    .await;
    let mut window = house.lets_in(WindowId::new()).await;
    the_switch_is(&mut window, &root, false).await;
    drop(window);
    lets_go_and_ends(&house, &root, id).await;
    assert!(lines_of(&root, "lamp-lit") <= 6, "three tries for one need");
}
