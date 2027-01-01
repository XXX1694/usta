use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use ade_core::{QueueStep, QueueTaskId, Store, WindowId};
use ade_host::wire::{Outfit, ToHost, ToWindow};
use ade_host::{Frame, Lamp};

use crate::ends::lives;
use crate::house::House;
use crate::window::{PATIENCE, Window};
use crate::yard::{Yard, a_folder_with_a_shop, executable, outfit};

pub const LAMP: &str = r#"#!/bin/sh
echo lit >> '@ROOT@/lamp-lit'
(
  said=1
  while kill -0 $$; do
    if [ -e "@ROOT@/lamp-says-$said" ]; then
      cat "@ROOT@/lamp-says-$said"
      said=$((said + 1))
    else
      sleep 0.05
    fi
  done
) 2> /dev/null &
says=$!
echo $says > '@ROOT@/lamp-speaks'
cat >> '@ROOT@/lamp-heard'
kill $says 2> /dev/null
echo out >> '@ROOT@/lamp-out'
"#;
const FALLS: &str = "#!/bin/sh\necho lit >> '@ROOT@/lamp-lit'\n";
const HEAD: usize = 5;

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

pub fn heard(root: &Path) -> Vec<ToWindow> {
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

pub fn lines_of(root: &Path, name: &str) -> usize {
    fs::read_to_string(root.join(name))
        .unwrap_or_default()
        .lines()
        .count()
}

pub fn says(root: &Path, batch: usize, words: &[ToHost]) {
    let bytes = words
        .iter()
        .flat_map(|said| said.frame().unwrap().bytes().unwrap());
    let bytes: Vec<u8> = bytes.collect();
    let ready = root.join(format!("lamp-says-{batch}"));
    fs::write(ready.with_extension("new"), bytes).unwrap();
    fs::rename(ready.with_extension("new"), ready).unwrap();
}

pub async fn until<T>(what: &str, mut looks: impl FnMut() -> Option<T>) -> T {
    let begun = Instant::now();
    loop {
        if let Some(found) = looks() {
            return found;
        }
        assert!(begun.elapsed() < PATIENCE, "{what} did not come");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub fn step_of(root: &Path, id: QueueTaskId) -> Option<QueueStep> {
    let store = Store::open(&root.join("usta.db")).ok()?;
    let tasks = store.queue().ok()?;
    tasks
        .iter()
        .find(|task| task.id == id)
        .map(|task| task.step)
}

pub async fn a_yard_with(script: &str, menu_bar: bool) -> (Yard, PathBuf) {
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

pub fn refusals(root: &Path) -> Vec<(Option<u64>, String)> {
    let refused = heard(root).into_iter().filter_map(|said| match said {
        ToWindow::Refused(refusal) => Some((refusal.event, refusal.why)),
        _ => None,
    });
    refused.collect()
}

#[tokio::test]
async fn the_stand_in_of_the_sign_ends_with_whoever_started_it() {
    let folder = tempfile::tempdir().unwrap();
    let lamp = lamp_of(folder.path(), LAMP);
    let root = folder.path().canonicalize().unwrap();
    let mut stand_in = std::process::Command::new(&lamp.program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let speaks = until("the part of the stand-in that speaks", || {
        let told = fs::read_to_string(root.join("lamp-speaks")).ok()?;
        Some(told.trim().to_owned()).filter(|process| !process.is_empty())
    })
    .await;
    assert!(lives(&speaks));
    stand_in.kill().unwrap();
    stand_in.wait().unwrap();
    let gone = format!("the end of process {speaks}, which spoke for the stand-in");
    until(&gone, || (!lives(&speaks)).then_some(())).await;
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
