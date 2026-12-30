use std::cell::Cell;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use ade_host::parent::{Watched, Worker, watches_beside};
use ade_host::{Given, Lid, READY, watches_the_lid, watches_with_the_lid};

use crate::house::PretendedLid;
use crate::lid::heard;
use crate::own_process::ran_in_its_own_process;
use crate::window::PATIENCE;

const MARK: &str = "lid-held";

struct Beside {
    folder: tempfile::TempDir,
    lid: PretendedLid,
    seen: Mutex<Vec<(Worker, Given)>>,
}

impl Beside {
    fn a_held_lid() -> Arc<Self> {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(MARK), "1").unwrap();
        Arc::new(Self {
            folder,
            lid: PretendedLid::default(),
            seen: Mutex::default(),
        })
    }

    fn sees_at(&self, worker: Worker, now: SystemTime) {
        let mut lid = self.lid.clone();
        let given = watches_the_lid(self.folder.path(), &mut lid, worker, now);
        self.seen.lock().unwrap().push((worker, given));
    }

    fn sees(&self, worker: Worker) {
        self.sees_at(worker, SystemTime::now());
    }

    fn was_given(&self, at: Worker) -> Vec<Given> {
        let seen = self.seen.lock().unwrap();
        let of_it = seen.iter().filter(|(worker, _)| *worker == at);
        of_it.map(|(_, given)| *given).collect()
    }

    fn is_marked(&self) -> bool {
        self.folder.path().join(MARK).exists()
    }
}

fn a_worker_that(does: &str) -> [OsString; 2] {
    [OsString::from("-c"), OsString::from(does)]
}

fn stands_and(then: &str) -> String {
    format!("printf '{}'; {then}", char::from(READY))
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_watches_a_worker_gives_the_lid_back_when_it_was_killed() {
    let beside = Beside::a_held_lid();
    let was = beside.folder.path().join("was").display().to_string();
    let dies_once = format!("[ -e '{was}' ] && exit 0; : > '{was}'; ");
    let words = a_worker_that(&(dies_once + &stands_and("kill -9 $$")));
    let sees = |worker| beside.sees(worker);
    let watched = watches_beside(Path::new("/bin/sh"), &words, || {}, sees).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    let ended = beside.was_given(Worker::Ended);
    assert_eq!(
        ended,
        [Given::Back, Given::NothingWasHeld],
        "the kill, the end"
    );
    assert_eq!(heard(&beside.lid), [true]);
    assert!(!beside.is_marked());
}

#[tokio::test]
async fn a_worker_that_never_stood_leaves_no_lid_behind() {
    let beside = Beside::a_held_lid();
    let words = a_worker_that("exit 3");
    let sees = |worker| beside.sees(worker);
    let watched = watches_beside(Path::new("/bin/sh"), &words, || {}, sees).await;
    assert_eq!(watched.unwrap(), Watched::NeverStood);
    assert_eq!(beside.was_given(Worker::Ended), [Given::Back]);
    assert_eq!(heard(&beside.lid), [true]);
    assert!(!beside.is_marked());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_watcher_that_is_told_to_stop_gives_the_lid_back_after_its_worker() {
    if ran_in_its_own_process() {
        return;
    }
    let beside = Beside::a_held_lid();
    let words = a_worker_that(&stands_and("exec sleep 30"));
    let (stands, stood) = tokio::sync::oneshot::channel();
    let own = Arc::clone(&beside);
    let watches = tokio::spawn(async move {
        let is_ready = || {
            let _ = stands.send(());
        };
        let sees = |worker| own.sees(worker);
        watches_beside(Path::new("/bin/sh"), &words, is_ready, sees).await
    });
    stood.await.unwrap();
    assert!(
        beside.was_given(Worker::Ended).is_empty(),
        "the worker lives"
    );
    assert_eq!(unsafe { libc::kill(libc::getpid(), libc::SIGHUP) }, 0);
    let watched = tokio::time::timeout(PATIENCE, watches).await;
    assert_eq!(watched.unwrap().unwrap().unwrap(), Watched::LeftInOrder);
    assert_eq!(beside.was_given(Worker::Ended), [Given::Back]);
    assert_eq!(heard(&beside.lid), [true]);
    assert!(!beside.is_marked());
}

#[tokio::test(start_paused = true)]
async fn the_watcher_looks_every_minute_and_gives_back_a_lid_that_gave_no_sign_for_five() {
    let beside = Beside::a_held_lid();
    let words = a_worker_that(&stands_and("sleep 0.5"));
    let (began, wall) = (tokio::time::Instant::now(), SystemTime::now());
    let sees = |worker| beside.sees_at(worker, wall + began.elapsed());
    let watched = watches_beside(Path::new("/bin/sh"), &words, || {}, sees).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    let lives = beside.was_given(Worker::Lives);
    assert!(lives.len() > 6, "it looked {} times", lives.len());
    assert_eq!(lives[..5], [Given::StillKept; 5], "minutes 0 to 4");
    assert_eq!(lives[5], Given::Back, "after five minutes without a sign");
    assert_eq!(heard(&beside.lid), [true]);
    assert_eq!(beside.was_given(Worker::Ended), [Given::NothingWasHeld]);
}

const A_MINUTE: Duration = Duration::from_secs(60);

struct Waited {
    began: tokio::time::Instant,
    wall: SystemTime,
    looked: Cell<usize>,
    let_in: Cell<Option<(Duration, usize)>>,
}

impl Waited {
    fn begins() -> Self {
        Self {
            began: tokio::time::Instant::now(),
            wall: SystemTime::now(),
            looked: Cell::new(0),
            let_in: Cell::new(None),
        }
    }

    fn now(&self) -> SystemTime {
        self.looked.set(self.looked.get() + 1);
        self.wall + self.began.elapsed()
    }

    fn lets_others_in(&self) {
        self.let_in
            .set(Some((self.began.elapsed(), self.looked.get())));
    }

    fn since_others_were_let_in(&self) -> Option<Duration> {
        let (at, looked) = self.let_in.get()?;
        let is_endless = self.looked.get() - looked > 5_000;
        let waited = self.began.elapsed() - at;
        Some(if is_endless { Duration::MAX } else { waited })
    }
}

#[tokio::test(start_paused = true)]
async fn a_watcher_whose_host_left_beside_a_display_stays_and_gives_the_lid_back_when_it_may() {
    let beside = Beside::a_held_lid();
    let display = Arc::clone(&beside.lid.has_another_display);
    *display.lock().unwrap() = Some(true);
    let words = a_worker_that(&stands_and("true"));
    let waited = Waited::begins();
    let now = || {
        let since = waited.since_others_were_let_in();
        if since.is_some_and(|since| since >= A_MINUTE * 8) {
            *display.lock().unwrap() = Some(false);
        }
        waited.now()
    };
    let mut lid = beside.lid.clone();
    let held = (beside.folder.path(), &mut lid as &mut dyn Lid);
    let (program, lets_in) = (Path::new("/bin/sh"), || waited.lets_others_in());
    let watched = watches_with_the_lid(program, &words, || {}, held, now, lets_in).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    let stayed = waited
        .since_others_were_let_in()
        .expect("others were let in");
    assert!(stayed >= A_MINUTE * 8, "it stayed for {stayed:?}");
    assert!(stayed < A_MINUTE * 12, "and left when it could: {stayed:?}");
    assert_eq!(
        heard(&beside.lid),
        [true],
        "given back once the display was gone"
    );
    assert!(!beside.is_marked());
}

#[tokio::test(start_paused = true)]
async fn a_watcher_that_stays_leaves_alone_a_lid_whose_mark_a_new_host_keeps_fresh() {
    let beside = Beside::a_held_lid();
    let display = Arc::clone(&beside.lid.has_another_display);
    *display.lock().unwrap() = Some(true);
    let words = a_worker_that(&stands_and("true"));
    let waited = Waited::begins();
    let mark = beside.folder.path().join(MARK);
    let now = || {
        let now = waited.now();
        match waited.since_others_were_let_in() {
            None => {}
            Some(since) if since < A_MINUTE * 10 => {
                *display.lock().unwrap() = Some(false);
                let kept = fs::File::options().write(true).open(&mark).unwrap();
                kept.set_modified(now).unwrap();
            }
            Some(_) => drop(fs::remove_file(&mark)),
        }
        now
    };
    let mut lid = beside.lid.clone();
    let held = (beside.folder.path(), &mut lid as &mut dyn Lid);
    let (program, lets_in) = (Path::new("/bin/sh"), || waited.lets_others_in());
    let watched = watches_with_the_lid(program, &words, || {}, held, now, lets_in).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    let stayed = waited
        .since_others_were_let_in()
        .expect("others were let in");
    assert!(stayed >= A_MINUTE * 10, "it stayed for {stayed:?}");
    assert_eq!(
        heard(&beside.lid),
        Vec::<bool>::new(),
        "the lid of a living host"
    );
}
