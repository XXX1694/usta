use std::fs::File;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

use ade_core::{
    BusEvent, Project, QueueAsk, QueueDo, QueueDraft, QueueRules, QueuedTask, Store, TaskAfter,
    time, wire,
};
use ade_host::wire::ToWindow;
use ade_host::{Stopped, holder, is_held, stop, stop_for_the_person};
use chrono::TimeDelta;

use crate::window::{PATIENCE, Room, Window};
use crate::yard::Yard;

const A_NIGHT: Duration = Duration::from_secs(8 * 60 * 60);

fn told_by_ps(args: &[&str]) -> String {
    let told = Command::new("/bin/ps").args(args).output().unwrap();
    String::from_utf8_lossy(&told.stdout).into_owned()
}

fn left_of(room: &Room) -> Vec<String> {
    let folder = room.folder.path().display().to_string();
    let all = told_by_ps(&["-axww", "-o", "pid=,command="]);
    let own = all.lines().filter(|line| line.contains(&folder));
    own.map(str::to_owned).collect()
}

fn parent_of(process: u32) -> i32 {
    let told = told_by_ps(&["-o", "ppid=", "-p", &process.to_string()]);
    told.trim().parse().unwrap()
}

fn sends(signal: i32, process: i32) {
    assert_eq!(unsafe { libc::kill(process, signal) }, 0);
}

async fn until(what: &str, is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn host_of(room: &Room) -> i32 {
    let window = Window::opens(room).await;
    i32::try_from(window.welcome.pid).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_was_killed_stands_again_without_a_window() {
    let room = Room::keeping();
    let first = host_of(&room).await;
    sends(libc::SIGKILL, first);
    let is_another = || {
        let now = holder(&room.place).unwrap();
        now.is_some_and(|now| i32::try_from(now).unwrap() != first)
    };
    until("another host to stand", is_another).await;
    let second = host_of(&room).await;
    assert_ne!(second, first);
    assert!(
        parent_of(u32::try_from(second).unwrap()) > 1,
        "it has a parent"
    );
    assert!(matches!(stop(&room.place).await, Ok(Stopped::Agents(0))));
    until("nothing to be left", || left_of(&room).is_empty()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_fell_and_was_told_to_stop_is_not_raised() {
    let room = Room::keeping();
    let host = host_of(&room).await;
    sends(libc::SIGKILL, host);
    until("the host to be gone", || !is_held(&room.place).unwrap()).await;
    assert!(matches!(stop(&room.place).await, Ok(Stopped::Agents(0))));
    until("nothing to be left", || left_of(&room).is_empty()).await;
    let again = stop(&room.place).await;
    assert!(matches!(again, Ok(Stopped::NobodyWasThere)));
}

#[tokio::test(flavor = "multi_thread")]
async fn who_stops_all_finds_a_queue_that_waits() {
    let room = Room::keeping();
    let store = Store::open(&room.folder.path().join("usta.db")).unwrap();
    let paused = |store: &Store| store.queue_rules().unwrap().paused;
    host_of(&room).await;
    assert!(stop_for_the_person(&room.place).await.is_ok());
    assert!(!paused(&store), "there was nothing to wait for");

    let shop = Project::new("shop", room.folder.path());
    store.upsert_project(&shop).unwrap();
    let mut draft = QueueDraft::new(shop.id, "Fix the rounding");
    draft.after = TaskAfter::Time(time::now() + TimeDelta::hours(3));
    let task = QueuedTask::new(draft, 0, time::now());
    let request = QueueAsk::new(QueueDo::Pause).request;
    store.put_in_the_queue(&task, request).unwrap();
    host_of(&room).await;
    assert!(stop(&room.place).await.is_ok());
    assert!(!paused(&store), "an update changes nothing");
    host_of(&room).await;
    assert!(stop_for_the_person(&room.place).await.is_ok());
    assert!(paused(&store), "nothing begins without the person");
}

async fn what_the_queue_says_first(window: &mut Window) -> QueueRules {
    loop {
        if let ToWindow::Event(written) = window.hears().await
            && let BusEvent::QueueState(rules) = wire::read(&written).unwrap()
        {
            return QueueRules::clone(&rules);
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_queue_goes_on_after_a_moment_without_a_host_and_waits_after_a_night() {
    let mut yard = Yard::opens().await;
    let later = QueueDraft {
        after: TaskAfter::Time(time::now() + TimeDelta::hours(3)),
        ..yard.draft("Fix the rounding")
    };
    yard.adds(later).await;
    let mut yard = yard.begins_anew().await;
    let soon = what_the_queue_says_first(&mut yard.window).await;
    assert!(!soon.paused, "a moment without a host changes nothing");

    let shop = yard.shop.clone();
    let sign = yard.house.place.folder.join("queue.sign");
    drop(yard.window);
    let folder = yard.house.stops().await;
    let last_sign = File::options().write(true).open(&sign).unwrap();
    last_sign.set_modified(SystemTime::now() - A_NIGHT).unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let late = what_the_queue_says_first(&mut yard.window).await;
    assert!(late.paused, "nothing begins alone after a night");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_frozen_host_is_ended_together_with_who_would_raise_it() {
    let room = Room::keeping();
    let host = host_of(&room).await;
    sends(libc::SIGSTOP, host);
    assert!(matches!(stop(&room.place).await, Ok(Stopped::ByForce)));
    until("nothing to be left", || left_of(&room).is_empty()).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(left_of(&room), Vec::<String>::new(), "nobody raised it");
}

#[tokio::test(flavor = "multi_thread")]
async fn who_ends_the_parent_ends_the_host() {
    let room = Room::keeping();
    let host = host_of(&room).await;
    sends(libc::SIGTERM, parent_of(u32::try_from(host).unwrap()));
    until("nothing to be left", || left_of(&room).is_empty()).await;
}
