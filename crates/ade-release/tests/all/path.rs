use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ade_release::{
    Came, Fault, Going, Opens, Patience, Place, Plan, Signer, arrive, fetch, finish_within,
};

use crate::page::{Page, Serves};
use crate::yard::{App, Yard, image_with, offer, page_of, put_app};

const SOON: Patience = Patience {
    quits: Duration::from_secs(5),
    starts: Duration::from_secs(8),
};

fn plan(yard: &Yard, does: &str) -> (Plan, std::path::PathBuf) {
    let bytes = image_with(&App {
        does,
        ..App::default()
    });
    let staged = yard.staged(&bytes, 31, &Signer::nobody()).unwrap();
    let told = yard.folder.path().join("told");
    let words = vec![told.to_string_lossy().into_owned()];
    let mut plan = Plan::of(&staged, &yard.room, words);
    let mut quits = Command::new("/bin/sleep").arg("0.3").spawn().unwrap();
    plan.pid = i32::try_from(quits.id()).unwrap();
    thread::spawn(move || quits.wait());
    (plan, told)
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

#[test]
fn a_new_usta_takes_the_place_of_the_old_one_and_the_old_one_goes_when_she_has_arrived() {
    let yard = Yard::new();
    let place = Place::at(&yard.place).unwrap();
    let arrives = format!("sleep 0.5; : > '{}/arrived'; sleep 2", yard.room.display());
    let (plan, told) = plan(&yard, &arrives);
    assert_eq!(yard.build(), 30, "nothing is changed before the quit");
    assert_eq!(yard.beside(), [".Usta.app.update", "Usta.app"]);

    let done = finish_within(&plan, &Signer::nobody(), Opens::Plainly, SOON);

    assert_eq!(done, Ok(true));
    comes_to_say(&told, "31\n");
    assert_eq!(yard.build(), 31);
    assert_eq!(
        yard.beside(),
        [".Usta.app.update", "Usta.app"],
        "the old one is kept"
    );
    let came = arrive(&yard.room, Some(&place));
    assert_eq!(
        came,
        Came {
            is_new: true,
            did_not_start: false
        }
    );
    assert_eq!(yard.beside(), ["Usta.app"]);
    let left: Vec<_> = fs::read_dir(&yard.room)
        .unwrap()
        .flatten()
        .map(|it| it.file_name())
        .collect();
    assert_eq!(left, ["arrived"]);
    assert_eq!(arrive(&yard.room, Some(&place)), Came::default());
}

#[test]
fn a_new_usta_that_does_not_start_gives_the_place_back() {
    let yard = Yard::new();
    let (plan, told) = plan(&yard, "exit 1");
    let soon = Patience {
        starts: Duration::from_secs(1),
        ..SOON
    };
    let done = finish_within(&plan, &Signer::nobody(), Opens::Plainly, soon);
    assert_eq!(done, Ok(false));
    comes_to_say(&told, "31\n30\n");
    assert_eq!(yard.build(), 30);
    let came = arrive(&yard.room, Some(&Place::at(&yard.place).unwrap()));
    assert!(came.did_not_start && !came.is_new);
    assert_eq!(yard.beside(), ["Usta.app"]);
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
    let done = finish_within(&plan, &Signer::nobody(), Opens::Plainly, SOON);
    assert_eq!(done, Err(Fault::WrongSignature));
    comes_to_say(&told, "30\n");
    assert_eq!(yard.build(), 30);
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
    assert!(finish_within(&plan, &Signer::nobody(), Opens::Plainly, soon).is_err());
    assert_eq!(yard.build(), 30);
    assert!(!told.exists());
}

#[test]
fn a_download_that_broke_off_goes_on_where_it_was() {
    let bytes = image_with(&App::default());
    let offer = offer(&bytes, 31);
    let page = page_of(&bytes);
    page.changes(|serves| serves.stops_after = Some(bytes.len() * 41 / 100 + 64));
    let folder = tempfile::tempdir().unwrap();
    let going = Going::default();
    let stopped = fetch(&page.web, &offer, folder.path(), &going);
    assert_eq!(stopped, Err(Fault::Stopped { at: 41 }));

    page.changes(|serves| serves.stops_after = None);
    let file = fetch(&page.web, &offer, folder.path(), &Going::default()).unwrap();
    assert_eq!(fs::read(&file).unwrap(), bytes);
    let asked = page.asked();
    assert_eq!(asked.len(), 2);
    assert!(
        asked[0].starts_with("GET /v0.6.0-beta.31/Usta.dmg "),
        "{asked:?}"
    );
    assert!(asked[1].ends_with('-'), "the rest is asked for: {asked:?}");

    fetch(&page.web, &offer, folder.path(), &Going::default()).unwrap();
    assert_eq!(page.asked().len(), 2, "what is here is not asked for again");
}

#[test]
fn a_page_that_gives_no_parts_gives_the_whole_again() {
    let bytes = image_with(&App::default());
    let offer = offer(&bytes, 31);
    let page = page_of(&bytes);
    page.changes(|serves| {
        serves.stops_after = Some(bytes.len() / 2);
        serves.knows_no_ranges = true;
    });
    let folder = tempfile::tempdir().unwrap();
    let get = || fetch(&page.web, &offer, folder.path(), &Going::default());
    assert!(matches!(get(), Err(Fault::Stopped { .. })));
    page.changes(|serves| serves.stops_after = None);
    assert_eq!(fs::read(get().unwrap()).unwrap(), bytes);
}

#[test]
fn a_file_that_is_not_the_published_one_is_thrown_away() {
    let bytes = image_with(&App::default());
    let offer = offer(&bytes, 31);
    let mut other = bytes.clone();
    other[bytes.len() / 2] ^= 1;
    let page = page_of(&other);
    let folder = tempfile::tempdir().unwrap();
    let get = || fetch(&page.web, &offer, folder.path(), &Going::default());
    assert_eq!(get(), Err(Fault::Damaged));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    page.changes(|serves| serves.bytes.clone_from(&bytes));
    assert_eq!(fs::read(get().unwrap()).unwrap(), bytes);
}

#[test]
fn a_page_that_is_away_or_says_no_stops_the_download() {
    let bytes = image_with(&App::default());
    let offer = offer(&bytes, 31);
    let folder = tempfile::tempdir().unwrap();
    let page = page_of(&bytes);
    page.changes(|serves| serves.answers = Some("404 Not Found"));
    let get = |web| fetch(web, &offer, folder.path(), &Going::default());
    assert_eq!(get(&page.web), Err(Fault::Stopped { at: 0 }));
    let mut nobody = page.web.clone();
    nobody.home = "http://127.0.0.1:9/".to_owned();
    assert_eq!(get(&nobody), Err(Fault::Stopped { at: 0 }));
    let mut elsewhere = page.web.clone();
    elsewhere.speaks = "=https";
    assert_eq!(get(&elsewhere), Err(Fault::Stopped { at: 0 }), "only https");
}

#[test]
fn a_download_is_called_off_and_tells_how_far_it_is() {
    let bytes = image_with(&App::default());
    let offer = offer(&bytes, 31);
    let page = Page::with(Serves {
        bytes,
        waits: Some(Duration::from_millis(100)),
        ..Serves::default()
    });
    let folder = tempfile::tempdir().unwrap();
    let going = Arc::new(Going::default());
    thread::scope(|scope| {
        let get = scope.spawn(|| fetch(&page.web, &offer, folder.path(), &going));
        while going.percent() < 20 {
            assert!(!get.is_finished());
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!going.is_checking());
        going.cancel();
        assert_eq!(get.join().unwrap(), Err(Fault::Cancelled));
    });
}
