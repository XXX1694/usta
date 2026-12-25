use std::fs;
use std::io::Write as _;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use ade_files::Watch;

use crate::support::{Room, opened, put};

const HANGS: Duration = Duration::from_secs(60);
const LONG_QUIET: Duration = Duration::from_millis(700);

struct Watched {
    watch: Watch,
    news: Receiver<Vec<PathBuf>>,
}

impl Watched {
    fn begin() -> Self {
        let (tell, news) = mpsc::channel();
        let watch = Watch::begin(move |paths| tell.send(paths).unwrap()).unwrap();
        Self { watch, news }
    }

    fn following(path: &Path) -> Self {
        let watched = Self::begin();
        watched.watch.follow(path, Some(&opened(path).stamp));
        watched
    }

    fn waits_for(&self, path: &Path, is_there: impl Fn() -> bool) {
        let began = Instant::now();
        loop {
            let left = HANGS
                .checked_sub(began.elapsed())
                .expect("no news of the file");
            let paths = self.news.recv_timeout(left).expect("no news of the file");
            assert_eq!(paths, [path]);
            if is_there() {
                return;
            }
        }
    }

    fn is_quiet(&self) {
        let told = self.news.recv_timeout(LONG_QUIET);
        assert_eq!(told, Err(RecvTimeoutError::Timeout));
    }
}

fn says(path: &Path, text: &str) -> bool {
    fs::read_to_string(path).is_ok_and(|now| now == text)
}

#[test]
fn every_way_to_write_a_file_is_told() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let watched = Watched::following(&path);

    fs::write(&path, b"in place\n").unwrap();
    watched.waits_for(&path, || says(&path, "in place\n"));

    let spare = room.elsewhere().join("spare");
    fs::write(&spare, b"by a rename\n").unwrap();
    fs::rename(&spare, &path).unwrap();
    watched.waits_for(&path, || says(&path, "by a rename\n"));

    let mut file = fs::File::options().append(true).open(&path).unwrap();
    file.write_all(b"at the end\n").unwrap();
    drop(file);
    watched.waits_for(&path, || says(&path, "by a rename\nat the end\n"));

    fs::remove_file(&path).unwrap();
    watched.waits_for(&path, || !path.exists());

    fs::write(&path, b"again\n").unwrap();
    watched.waits_for(&path, || says(&path, "again\n"));

    put(&path, &opened(&path), "saved here\n", &room.kept()).unwrap();
    watched.waits_for(&path, || says(&path, "saved here\n"));
}

#[test]
fn a_neighbour_is_no_news() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let watched = Watched::following(&path);
    room.file("other.txt", b"two\n");
    fs::create_dir(room.project().join("folder")).unwrap();
    watched.is_quiet();
}

#[test]
fn what_changed_before_one_began_to_follow_is_told_at_once() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let known = opened(&path).stamp;
    fs::write(&path, b"changed\n").unwrap();
    let watched = Watched::begin();
    watched.watch.follow(&path, Some(&known));
    watched.waits_for(&path, || true);
    watched.is_quiet();
}

#[test]
fn many_writes_in_a_row_are_told_in_few_words_and_the_last_one_is_seen() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let watched = Watched::following(&path);
    let last = 200;
    for number in 0..=last {
        fs::write(&path, format!("{number}\n")).unwrap();
        thread::sleep(Duration::from_millis(3));
    }
    let mut told = 0;
    let began = Instant::now();
    while !says(&path, &format!("{last}\n")) || told == 0 {
        assert!(began.elapsed() < HANGS);
        watched.news.recv_timeout(HANGS).unwrap();
        told += 1;
    }
    while watched.news.recv_timeout(LONG_QUIET).is_ok() {
        told += 1;
    }
    println!("{last} writes in {told} words");
    assert!(told < 40, "{told}");
}

#[test]
fn the_file_behind_a_link_is_followed() {
    let room = Room::new();
    let real = room.elsewhere().join("real.txt");
    fs::write(&real, b"one\n").unwrap();
    let link = room.project().join("link.txt");
    symlink(&real, &link).unwrap();
    let watched = Watched::following(&link);
    fs::write(&real, b"two\n").unwrap();
    watched.waits_for(&link, || says(&link, "two\n"));
}

#[test]
fn a_folder_that_went_and_came_back_is_followed_again() {
    let room = Room::new();
    let folder = room.project().join("a").join("b");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("total.txt");
    fs::write(&path, b"one\n").unwrap();
    let watched = Watched::following(&path);
    fs::remove_dir_all(room.project().join("a")).unwrap();
    watched.waits_for(&path, || !path.exists());
    fs::create_dir_all(&folder).unwrap();
    fs::write(&path, b"back\n").unwrap();
    watched.waits_for(&path, || says(&path, "back\n"));
    fs::write(&path, b"and changed\n").unwrap();
    watched.waits_for(&path, || says(&path, "and changed\n"));
}

#[test]
fn a_file_one_has_left_is_told_no_more_and_the_others_are() {
    let room = Room::new();
    let (one, two) = (room.file("one.txt", b"1\n"), room.file("two.txt", b"2\n"));
    let watched = Watched::following(&one);
    watched.watch.follow(&two, Some(&opened(&two).stamp));
    watched.watch.leave(&one);
    let three = room.file("three.txt", b"3\n");
    watched.watch.follow(&three, None);
    watched.waits_for(&three, || true);
    fs::write(&one, b"changed\n").unwrap();
    fs::write(&two, b"changed\n").unwrap();
    watched.waits_for(&two, || says(&two, "changed\n"));
    watched.is_quiet();
}

#[test]
fn asked_to_look_it_looks() {
    let room = Room::new();
    let path = room.project().join("not yet.txt");
    let watched = Watched::begin();
    watched.watch.follow(&path, None);
    watched.is_quiet();
    fs::write(&path, b"there\n").unwrap();
    watched.watch.look_now();
    watched.waits_for(&path, || true);
}
