use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use ade_release::{Arrival, Back, Errand, Patience, Pulse, came_back};

use crate::errand::{SOON, arrival, comes_to_say, finish, first_start, left, plan, plan_for};
use crate::yard::Yard;

const TOLD: &str = "USTA_TEST_TOLD";
const BEATS: &str = "USTA_TEST_BEATS";
const BEATS_EVERY: Duration = Duration::from_millis(20);
const NOBODY_WAITS_SO_LONG: Duration = Duration::from_secs(600);
const HANGS_SOON: Patience = Patience {
    hangs: Duration::from_secs(2),
    ..SOON
};

const IS_PATIENT: Patience = Patience {
    hangs: Duration::from_secs(8),
    ..SOON
};

fn becomes(beats: &str) -> String {
    let own = std::env::current_exe().unwrap();
    format!(
        "{TOLD}=\"$1\" {BEATS}={beats} exec '{}' --exact hangs::a_new_usta_in_a_test",
        own.display()
    )
}

#[test]
fn a_new_usta_in_a_test() {
    let Some(told) = std::env::var_os(TOLD).map(PathBuf::from) else {
        return;
    };
    let folder = told.parent().unwrap();
    let program = folder.join("Apps/Usta.app/Contents/MacOS/Usta");
    let new = Arrival::of(&program, &folder.join("update")).unwrap();
    assert!(new.is_new());
    let pulse = Pulse::of(&new);
    let beats: usize = std::env::var(BEATS).unwrap().parse().unwrap();
    for _ in 0..beats {
        pulse.beats();
        thread::sleep(BEATS_EVERY);
    }
    if beats > 0 {
        new.stays();
    }
    thread::sleep(NOBODY_WAITS_SO_LONG);
}

fn is_over(yard: &Yard) -> bool {
    fs::File::open(yard.room.join("pulse")).is_ok_and(|kept| kept.try_lock_shared().is_ok())
}

#[test]
fn a_new_usta_that_hangs_gives_the_place_back() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, &becomes("0"));
    assert_eq!(finish(&plan, HANGS_SOON), Ok(false));
    comes_to_say(&told, "31\n30\n");
    assert_eq!(yard.build(), 30);
    assert!(is_over(&yard), "the one that hung is ended");
    assert_eq!(came_back(&yard.room), Some(Back::DidNotStart));
    let old = arrival(&yard);
    assert!(!old.is_new());
    old.tidies_soon();
    assert_eq!(yard.beside(), ["Usta.app"]);
}

#[test]
fn a_new_usta_that_is_slow_and_beats_is_waited_for() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, &becomes("500"));
    assert_eq!(finish(&plan, IS_PATIENT), Ok(true));
    assert_eq!(yard.build(), 31);
    assert_eq!(came_back(&yard.room), None);
    assert!(!is_over(&yard), "nobody ended it");
    comes_to_say(&told, "31\n");
    let kept = fs::read_to_string(yard.room.join("pulse")).unwrap();
    let pid = kept.split(' ').next().unwrap().parse().unwrap();
    crate::yard::ends(pid);
}

#[test]
fn a_first_start_after_a_quit_that_hangs_gives_the_place_back() {
    let yard = Yard::new();
    let (quit, told) = left(&yard);
    assert_eq!(finish(&quit, SOON), Ok(true));
    let new = std::process::Command::new("/bin/sh")
        .args(["-c", &becomes("0"), "sh"])
        .arg(&told)
        .stdout(std::process::Stdio::null())
        .spawn();
    let mut new = new.unwrap();
    let mut plan = first_start(&yard, &quit);
    plan.pid = i32::try_from(new.id()).unwrap();
    let ends = thread::spawn(move || new.wait().unwrap());
    assert_eq!(finish(&plan, HANGS_SOON), Ok(false));
    assert!(!ends.join().unwrap().success(), "it was ended");
    comes_to_say(&told, "30\n");
    assert_eq!(yard.build(), 30);
    assert_eq!(came_back(&yard.room), Some(Back::DidNotStart));
}

#[test]
fn a_new_usta_that_falls_in_its_place_goes_back_at_the_quit() {
    let only_there = "case \"$0\" in */.Usta.app.update/*) exit 0;; *) exit 1;; esac";
    let yard = Yard::new();
    let (mut plan, told) = plan_for(&yard, &format!("[ \"$1\" = --begins ] && {only_there}"));
    plan.errand = Errand::Leaves;
    assert_eq!(finish(&plan, SOON), Ok(false));
    assert_eq!(yard.build(), 30, "the first start is not the first to know");
    assert!(!told.exists(), "nobody asked for a window");
    assert_eq!(came_back(&yard.room), Some(Back::DidNotStart));
    let old = arrival(&yard);
    assert!(!old.is_new());
    old.tidies_soon();
    assert_eq!(yard.beside(), ["Usta.app"]);
}

#[test]
fn a_new_usta_that_does_not_answer_in_its_place_is_left_to_her_first_start() {
    let only_there = "case \"$0\" in */.Usta.app.update/*) exit 0;; *) exec sleep 5;; esac";
    let yard = Yard::new();
    let (mut plan, _) = plan_for(&yard, &format!("[ \"$1\" = --begins ] && {only_there}"));
    plan.errand = Errand::Leaves;
    let soon = Patience {
        begins: Duration::from_millis(300),
        ..SOON
    };
    assert_eq!(finish(&plan, soon), Ok(true));
    assert_eq!(yard.build(), 31);
    let new = arrival(&yard);
    assert!(new.is_new() && new.has_nobody_to_look_after_it());
}
