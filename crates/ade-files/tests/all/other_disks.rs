use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ade_files::{Kept, Refused};

use crate::support::{Room, make, names, opened, put, run};

const HANGS: Duration = Duration::from_secs(120);

struct Disk {
    at: PathBuf,
}

impl Disk {
    fn attached(room: &Room, system: &str, size: &str) -> Self {
        let image = room.elsewhere().join("disk.dmg");
        let at = room.elsewhere().join("disk");
        fs::create_dir(&at).unwrap();
        let made = ["create", "-size", size, "-fs", system, "-volname", "usta"];
        run("/usr/bin/hdiutil", &made, &image);
        let place = at.to_str().unwrap();
        let attached = ["attach", "-nobrowse", "-mountpoint", place];
        run("/usr/bin/hdiutil", &attached, &image);
        Self { at }
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        let began = Instant::now();
        let mut detach = Command::new("/usr/bin/hdiutil");
        detach.args(["detach", "-force"]).arg(&self.at);
        while !detach.output().unwrap().status.success() {
            assert!(began.elapsed() < HANGS, "somebody holds {:?}", self.at);
            thread::sleep(Duration::from_millis(200));
        }
    }
}

#[test]
#[ignore = "attaches disk images, run by hand"]
fn on_disks_of_other_kinds_a_file_is_saved_whole() {
    for system in ["ExFAT", "MS-DOS FAT32", "HFS+", "Case-sensitive APFS"] {
        let room = Room::new();
        let disk = Disk::attached(&room, system, "40m");
        let path = disk.at.join("счёт 1.txt");
        fs::write(&path, "x\r\nё\n").unwrap();
        let there = names(&disk.at);
        let kept = room.kept();
        put(&path, &opened(&path), "y\nё\n", &kept).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "y\r\nё\n", "{system}");
        assert_eq!(names(&disk.at), there, "{system}");
        assert_eq!(kept.versions(&path).len(), 1, "{system}");
        let new = disk.at.join("new.txt");
        make(&new, "one\n", None, &kept).unwrap();
        let again = make(&new, "two\n", None, &kept);
        assert!(matches!(again, Err(Refused::Changed(_))), "{system}");
        assert_eq!(fs::read_to_string(&new).unwrap(), "one\n", "{system}");
        println!("{system}: saved, nothing beside the file, the old text is kept");
    }
}

#[test]
#[ignore = "attaches disk images, run by hand"]
fn on_another_disk_no_name_beside_a_private_file_is_ever_seen() {
    let room = Room::new();
    let disk = Disk::attached(&room, "Case-sensitive APFS", "40m");
    let path = disk.at.join(".env");
    fs::write(&path, "KEY=0\n").unwrap();
    let there = names(&disk.at);
    let is_over = AtomicBool::new(false);
    let strange = thread::scope(|scope| {
        let looking = scope.spawn(|| {
            let mut strange = BTreeSet::new();
            while !is_over.load(Ordering::Relaxed) {
                let now = names(&disk.at).into_iter();
                strange.extend(now.filter(|name| !there.contains(name)));
            }
            strange
        });
        let kept = room.kept();
        for turn in 1..=60 {
            let text = format!("KEY={}\n", turn.to_string().repeat(100_000));
            put(&path, &opened(&path), &text, &kept).unwrap();
        }
        make(&disk.at.join("new.env"), "KEY=1\n", None, &kept).unwrap();
        is_over.store(true, Ordering::Relaxed);
        looking.join().unwrap()
    });
    let strange: Vec<_> = strange.iter().filter(|name| *name != "new.env").collect();
    assert!(strange.is_empty(), "{strange:?}");
}

#[test]
#[ignore = "attaches disk images, run by hand"]
fn on_a_full_disk_the_old_text_stays() {
    for system in ["Case-sensitive APFS", "ExFAT"] {
        let room = Room::new();
        let disk = Disk::attached(&room, system, "20m");
        let path = disk.at.join("total.txt");
        fs::write(&path, "short\n").unwrap();
        let before = opened(&path);
        let rest = "z".repeat(40 * 1024 * 1024);
        let there = names(&disk.at);
        let refused = put(&path, &before, &rest, &room.kept()).unwrap_err();
        assert!(matches!(refused, Refused::NoSpace), "{system}: {refused:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), "short\n", "{system}");
        assert_eq!(names(&disk.at), there, "{system}");
        println!("{system}: no space is told, the old text stands");
    }
}

#[test]
#[ignore = "attaches disk images, run by hand"]
fn in_place_on_a_full_disk_the_old_text_stays() {
    for system in ["Case-sensitive APFS", "ExFAT", "HFS+"] {
        let room = Room::new();
        let disk = Disk::attached(&room, system, "40m");
        let path = disk.at.join("total.txt");
        let old = "old line\n".repeat(900_000);
        fs::write(&path, &old).unwrap();
        fs::hard_link(&path, disk.at.join("twin.txt")).ok();
        let filler = fs::File::create(disk.at.join("filler")).unwrap();
        let mut piece = vec![7_u8; 1024 * 1024];
        while piece.len() > 512 {
            if (&filler).write_all(&piece).is_err() {
                piece.truncate(piece.len() / 2);
            }
        }
        filler.sync_all().ok();
        let new = "new line\n".repeat(900_000);
        let kept = room.kept();
        let saved = put(&path, &opened(&path), &new, &kept);
        let there = fs::read_to_string(&path).unwrap();
        let (is_old, is_new) = (there == old, there == new);
        println!(
            "{system}: refused {}, old {is_old}, new {is_new}",
            saved.is_err()
        );
        match saved {
            Ok(_) => assert!(is_new, "{system}"),
            Err(Refused::NoSpace) => assert!(is_old, "{system}"),
            Err(other) => panic!("{system}: {other:?}"),
        }
    }
}

fn leaves_free(disk: &Disk, megabytes: usize) {
    let told = run("/bin/df", &["-k"], &disk.at);
    let last = told.lines().last().unwrap();
    let kilobytes: usize = last.split_whitespace().nth(3).unwrap().parse().unwrap();
    let ballast = vec![1_u8; kilobytes * 1024 - megabytes * 1024 * 1024];
    fs::write(disk.at.join("ballast"), ballast).unwrap();
}

#[test]
#[ignore = "attaches disk images, run by hand"]
fn with_little_room_left_the_file_goes_before_the_copy_of_it() {
    for (free, is_saved) in [(16, true), (7, false)] {
        let room = Room::new();
        let disk = Disk::attached(&room, "HFS+", "80m");
        let kept = Kept::new(disk.at.join("data").join("kept"), |_| false);
        let path = disk.at.join("big.sql");
        let line = |letter: &str| format!("{}\n", letter.repeat(10 * 1024 * 1024));
        fs::write(&path, line("a")).unwrap();
        let new = disk.at.join("new.sql");
        leaves_free(&disk, free);
        let saved = put(&path, &opened(&path), &line("b"), &kept);
        assert_eq!(saved.is_ok(), is_saved, "{free} MB free: {saved:?}");
        let there = fs::read_to_string(&path).unwrap();
        assert!(
            there == line(if is_saved { "b" } else { "a" }),
            "{free} MB free"
        );
        let empty = kept
            .versions(&path)
            .iter()
            .filter(|kept| kept.size == 0)
            .count();
        assert_eq!(empty, 0, "{free} MB free: an empty version");
        if !is_saved {
            assert!(matches!(saved, Err(Refused::NoSpace)));
            assert!(make(&new, &line("c"), None, &kept).is_err());
            assert!(!new.exists() && kept.versions(&new).is_empty());
        }
    }
}
