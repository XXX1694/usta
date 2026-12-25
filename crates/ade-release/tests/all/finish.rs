use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use ade_release::{
    Arrival, Back, Fault, Hold, Opens, Patience, Plan, Signer, came_back, finish_within,
};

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

fn plan(yard: &Yard, does: &str) -> (Plan, PathBuf) {
    let bytes = image_with(&App {
        does,
        ..App::default()
    });
    let staged = yard.staged(&bytes, 31, &Signer::nobody()).unwrap();
    let told = yard.folder.path().join("told");
    let words = vec![told.to_string_lossy().into_owned()];
    let lock = yard.folder.path().join("usta.lock");
    let mut plan = Plan::of(&staged, &yard.room, &lock, words);
    let mut quits = Command::new("/bin/sleep").arg("0.3").spawn().unwrap();
    plan.pid = i32::try_from(quits.id()).unwrap();
    thread::spawn(move || quits.wait());
    (plan, told)
}

fn finish(plan: &Plan, patience: Patience) -> Result<bool, Fault> {
    finish_within(plan, &Signer::nobody(), Opens::Plainly, patience)
}

fn comes_to_say(told: &Path, words: &str) {
    for _ in 0..200 {
        if fs::read_to_string(told).is_ok_and(|it| it == words) {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("{words:?} is not {:?}", fs::read_to_string(told));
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
