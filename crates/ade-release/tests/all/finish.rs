use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use ade_release::{
    Arrival, Back, Errand, Fault, Hold, Opens, Patience, Plan, Signer, came_back, finish_within,
    is_being_replaced,
};

use crate::own_process::ran_in_its_own_process;
use crate::yard::{App, Yard, image_with, put_app};

const SOON: Patience = Patience {
    quits: Duration::from_secs(5),
    lets_go: Duration::from_millis(500),
    starts: Duration::from_secs(8),
};
const AT_ONCE: Patience = Patience {
    starts: Duration::from_secs(1),
    ..SOON
};
const ONLY_A_HANG_TAKES: Duration = Duration::from_secs(120);
const BEGINS_AND_NO_MORE: &str = r#"[ "$1" = --begins ] && exit 0"#;

fn ends_soon() -> i32 {
    let mut quits = Command::new("/bin/sleep").arg("0.3").spawn().unwrap();
    let pid = i32::try_from(quits.id()).unwrap();
    thread::spawn(move || quits.wait());
    pid
}

fn plan(yard: &Yard, does: &str) -> (Plan, PathBuf) {
    let bytes = image_with(&App {
        does: &format!("{BEGINS_AND_NO_MORE}\n{does}"),
        ..App::default()
    });
    let staged = yard.staged(&bytes, 31, &Signer::nobody()).unwrap();
    assert_eq!(staged.begins(), Ok(()), "only what begins is put in place");
    let told = yard.folder.path().join("told");
    let words = vec![told.to_string_lossy().into_owned()];
    let lock = yard.folder.path().join("usta.lock");
    let mut plan = Plan::of(&staged, Errand::Restarts, &yard.room, &lock, words);
    plan.pid = ends_soon();
    (plan, told)
}

fn left(yard: &Yard) -> (Plan, PathBuf) {
    let (mut plan, told) = plan(yard, "");
    plan.errand = Errand::Leaves;
    (plan, told)
}

fn first_start(yard: &Yard, quit: &Plan) -> Plan {
    let mut plan = Plan::looks_after(&arrival(yard), &quit.lock, quit.arguments.clone());
    plan.pid = ends_soon();
    plan
}

fn finish(plan: &Plan, patience: Patience) -> Result<bool, Fault> {
    finish_within(plan, &Signer::nobody(), Opens::Plainly, patience)
}

fn comes_to_say(told: &Path, words: &str) {
    let hangs = Instant::now() + ONLY_A_HANG_TAKES;
    loop {
        let said = fs::read_to_string(told).unwrap_or_default();
        if said == words {
            return;
        }
        let may_come = words.starts_with(&said) && Instant::now() < hangs;
        assert!(may_come, "{words:?} was waited for, {said:?} was said");
        thread::sleep(Duration::from_millis(50));
    }
}

fn arrival(yard: &Yard) -> Arrival {
    let program = yard.place.join("Contents/MacOS/Usta");
    Arrival::of(&program, &yard.room).unwrap()
}

#[test]
fn a_new_usta_takes_the_place_of_the_old_one_and_the_old_one_goes_when_she_stays() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "sleep 3");
    assert_eq!(yard.build(), 30, "nothing is changed before the quit");
    thread::scope(|scope| {
        let done = scope.spawn(|| finish(&plan, SOON));
        comes_to_say(&told, "31\n");
        assert_eq!(yard.beside(), [".Usta.app.update", "Usta.app"], "kept");
        let new = arrival(&yard);
        assert!(new.is_new() && !new.tidies(), "not yet hers to clean");
        assert!(new.stays());
        assert_eq!(done.join().unwrap(), Ok(true));
    });
    let new = arrival(&yard);
    new.tidies_soon();
    assert_eq!(yard.beside(), ["Usta.app"]);
    assert_eq!(yard.build(), 31);
    assert!(!new.is_new() && !new.stays(), "once is enough");
    assert_eq!(came_back(&yard.room), None);
}

#[test]
fn a_new_usta_that_does_not_start_gives_the_place_back() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "exit 1");
    assert_eq!(finish(&plan, AT_ONCE), Ok(false));
    comes_to_say(&told, "31\n30\n");
    assert_eq!(yard.build(), 30);
    assert_eq!(came_back(&yard.room), Some(Back::DidNotStart));
    let old = arrival(&yard);
    assert!(!old.is_new());
    old.tidies_soon();
    assert_eq!(yard.beside(), ["Usta.app"]);
}

#[test]
fn an_old_usta_that_was_opened_in_between_proves_nothing_and_cleans_nothing() {
    let yard = Yard::new();
    let (plan, _) = plan(&yard, "sleep 2");
    let old = arrival(&yard);
    thread::scope(|scope| {
        let done = scope.spawn(|| finish(&plan, AT_ONCE));
        while yard.build() == 30 {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(!old.is_new() && !old.stays());
        assert!(!old.tidies());
        assert!(yard.beside().contains(&".Usta.app.update".to_owned()));
        assert_eq!(done.join().unwrap(), Ok(false), "nobody has stayed");
    });
    assert_eq!(yard.build(), 30);
}

#[test]
fn whoever_took_the_data_in_between_is_left_alone() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "");
    let other = fs::File::create(&plan.lock).unwrap();
    other.try_lock().unwrap();
    let folder = yard.place.parent().unwrap().to_owned();
    assert_eq!(finish(&plan, AT_ONCE), Err(Fault::Taken { folder }));
    assert_eq!(yard.build(), 30);
    assert!(!told.exists(), "no second one is opened");
}

#[test]
fn a_copy_that_somebody_holds_is_not_cleaned() {
    if ran_in_its_own_process() {
        return;
    }
    let yard = Yard::new();
    let (plan, _) = plan(&yard, "");
    let held = Hold::on(&[&plan.staged]);
    assert!(!arrival(&yard).tidies());
    assert!(plan.staged.exists());
    drop(held);
    assert!(arrival(&yard).tidies());
    assert!(!plan.staged.exists());
}

#[test]
fn a_copy_that_was_changed_after_its_proof_is_not_put_in_place() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "");
    put_app(
        &plan.staged,
        &App {
            build: 32,
            ..App::default()
        },
    );
    assert_eq!(finish(&plan, SOON), Err(Fault::WrongSignature));
    comes_to_say(&told, "30\n");
    assert_eq!(yard.build(), 30);
    let why = Back::Refused(Fault::WrongSignature);
    assert_eq!(came_back(&yard.room), Some(why), "the reason is not lost");
}

#[test]
fn an_exchange_without_rights_names_the_folder_and_opens_the_old_one() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "");
    let folder = yard.place.parent().unwrap().to_owned();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let done = finish(&plan, SOON);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    let why = Fault::NoRights { folder };
    assert_eq!(done, Err(why.clone()));
    comes_to_say(&told, "30\n");
    assert_eq!(came_back(&yard.room), Some(Back::Refused(why)));
}

#[test]
fn an_old_copy_that_was_changed_meanwhile_does_not_come_back() {
    let yard = Yard::new();
    let forged = yard.folder.path().join("forged/Usta.app");
    put_app(
        &forged,
        &App {
            build: 99,
            ..App::default()
        },
    );
    let beside = yard.place.with_file_name(".Usta.app.update");
    let (from, to) = (forged.display(), beside.display());
    let does = format!("rm -rf '{to}'; cp -R '{from}' '{to}'; exit 1");
    let (plan, _) = plan(&yard, &does);
    assert_eq!(finish(&plan, AT_ONCE), Err(Fault::WrongSignature));
    assert_eq!(yard.build(), 31, "what is not known is never put in place");
}

#[test]
fn nothing_is_changed_while_the_old_usta_still_runs() {
    let yard = Yard::new();
    let (mut plan, told) = plan(&yard, "");
    plan.pid = i32::try_from(std::process::id()).unwrap();
    let soon = Patience {
        quits: Duration::from_millis(300),
        ..SOON
    };
    assert!(finish(&plan, soon).is_err());
    assert_eq!(yard.build(), 30);
    assert!(!told.exists());
}

#[test]
fn a_quit_puts_the_new_one_in_place_and_opens_nothing() {
    if ran_in_its_own_process() {
        return;
    }
    let yard = Yard::new();
    let (plan, told) = left(&yard);
    assert_eq!(yard.build(), 30, "nothing is changed before the quit");
    assert_eq!(finish(&plan, SOON), Ok(true));
    assert_eq!(yard.build(), 31);
    assert!(!told.exists(), "nobody asked for a window");
    assert_eq!(yard.beside(), [".Usta.app.update", "Usta.app"], "kept");
    let new = arrival(&yard);
    assert!(new.is_new() && new.has_nobody_to_look_after_it());
    assert_eq!(came_back(&yard.room), None);
}

#[test]
fn the_first_start_after_a_quit_gives_the_place_back_when_it_falls() {
    let yard = Yard::new();
    let (quit, told) = left(&yard);
    assert_eq!(finish(&quit, SOON), Ok(true));
    assert_eq!(finish(&first_start(&yard, &quit), AT_ONCE), Ok(false));
    comes_to_say(&told, "30\n");
    assert_eq!(yard.build(), 30);
    assert_eq!(came_back(&yard.room), Some(Back::DidNotStart));
    assert!(!arrival(&yard).is_new());
}

#[test]
fn a_first_start_that_stays_keeps_the_place() {
    let yard = Yard::new();
    let (quit, told) = left(&yard);
    assert_eq!(finish(&quit, SOON), Ok(true));
    let plan = first_start(&yard, &quit);
    assert!(arrival(&yard).stays());
    assert_eq!(finish(&plan, SOON), Ok(true));
    assert_eq!(yard.build(), 31);
    assert!(!told.exists());
    arrival(&yard).tidies_soon();
    assert_eq!(yard.beside(), ["Usta.app"]);
}

#[test]
fn a_quit_puts_nothing_in_place_that_was_changed_after_its_proof() {
    let yard = Yard::new();
    let (plan, told) = left(&yard);
    put_app(
        &plan.staged,
        &App {
            build: 32,
            ..App::default()
        },
    );
    assert_eq!(finish(&plan, SOON), Err(Fault::WrongSignature));
    assert_eq!(yard.build(), 30);
    assert!(!told.exists(), "the old one is not opened either");
    let why = Back::Refused(Fault::WrongSignature);
    assert_eq!(came_back(&yard.room), Some(why));
}

#[test]
fn only_an_older_usta_comes_back() {
    let yard = Yard::new();
    let (quit, _) = left(&yard);
    assert_eq!(finish(&quit, SOON), Ok(true));
    put_app(
        &quit.staged,
        &App {
            build: 99,
            ..App::default()
        },
    );
    let plan = first_start(&yard, &quit);
    assert_eq!(finish(&plan, AT_ONCE), Err(Fault::AnotherVersion));
    assert_eq!(yard.build(), 31);
}

#[test]
fn who_is_opened_in_the_middle_of_an_exchange_knows_it() {
    if ran_in_its_own_process() {
        return;
    }
    let yard = Yard::new();
    let program = yard.place.join("Contents/MacOS/Usta");
    assert!(!is_being_replaced(&program));
    let held = Hold::on(&[&yard.place]);
    assert!(is_being_replaced(&program));
    drop(held);
    assert!(!is_being_replaced(&program));
}

#[test]
fn a_new_usta_that_does_not_even_begin_is_known_before_it_is_put_in_place() {
    for (does, wanted) in [("exit 0", Ok(())), ("exit 1", Err(Fault::DoesNotBegin))] {
        let yard = Yard::new();
        let bytes = image_with(&App {
            does,
            ..App::default()
        });
        let staged = yard.staged(&bytes, 31, &Signer::nobody()).unwrap();
        assert_eq!(staged.begins(), wanted, "{does}");
        assert_eq!(yard.build(), 30);
    }
}

#[test]
fn a_new_usta_that_stays_keeps_the_place_also_when_it_cannot_write_so() {
    let yard = Yard::new();
    let (quit, told) = left(&yard);
    assert_eq!(finish(&quit, SOON), Ok(true));
    let plan = first_start(&yard, &quit);
    let mark = yard.room.join("arrived");
    symlink(yard.room.join("nowhere/arrived"), &mark).unwrap();

    let of_the_exchange = fs::read_to_string(yard.room.join("replaced")).unwrap();
    assert!(arrival(&yard).stays());
    let said = fs::read_to_string(&mark).unwrap();
    assert_eq!(said, of_the_exchange, "the mark became the arrival");
    assert!(said.ends_with("31") && !yard.room.join("replaced").exists());

    assert_eq!(finish(&plan, AT_ONCE), Ok(true));
    assert_eq!(yard.build(), 31);
    assert!(!told.exists(), "nobody opened the old one");
    assert_eq!(came_back(&yard.room), None);
}

#[test]
fn nothing_is_put_in_place_when_it_cannot_be_marked_as_new() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "");
    let mark = yard.room.join("replaced");
    symlink(yard.room.join("nowhere/replaced"), &mark).unwrap();
    let folder = yard.room.clone();

    assert_eq!(finish(&plan, AT_ONCE), Err(Fault::NoRights { folder }));

    comes_to_say(&told, "30\n");
    assert_eq!(yard.build(), 30);
    assert!(
        fs::symlink_metadata(&mark).is_err(),
        "half a mark is taken away"
    );
    let folder = yard.room.clone();
    let refused = Back::Refused(Fault::NoRights { folder });
    assert_eq!(came_back(&yard.room), Some(refused));
}

#[test]
fn a_mark_that_somebody_else_took_away_is_no_arrival() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "exit 1");
    let mark = yard.room.join("replaced");
    let done = thread::scope(|scope| {
        let done = scope.spawn(|| finish(&plan, SOON));
        comes_to_say(&told, "31\n");
        fs::remove_file(&mark).unwrap();
        done.join().unwrap()
    });
    assert_eq!(done, Ok(false), "the new one never said that it stays");
    comes_to_say(&told, "31\n30\n");
    assert_eq!(yard.build(), 30);
    assert_eq!(came_back(&yard.room), Some(Back::DidNotStart));
}
