use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use ade_release::{Fault, Going, fetch, is_whole};

use crate::page::{Page, Serves};
use crate::yard::{App, image_with, offer, page_of};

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
fn a_page_that_has_no_rest_for_a_begun_file_is_asked_for_the_whole() {
    let bytes = image_with(&App::default());
    let offer = offer(&bytes, 31);
    let page = page_of(&bytes);
    page.changes(|serves| serves.stops_after = Some(bytes.len() / 2));
    let folder = tempfile::tempdir().unwrap();
    let get = || fetch(&page.web, &offer, folder.path(), &Going::default());
    assert!(matches!(get(), Err(Fault::Stopped { .. })));
    page.changes(|serves| {
        serves.stops_after = None;
        serves.refuses_the_rest = true;
    });
    assert_eq!(fs::read(get().unwrap()).unwrap(), bytes);
    assert_eq!(page.asked().len(), 3);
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
    assert_eq!(get(&page.web), Err(Fault::Refused));
    page.changes(|serves| serves.answers = Some("503 Service Unavailable"));
    assert_eq!(get(&page.web), Err(Fault::Refused));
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

#[test]
fn a_file_that_was_changed_later_is_noticed_before_it_is_opened() {
    let bytes = image_with(&App::default());
    let page = page_of(&bytes);
    let folder = tempfile::tempdir().unwrap();
    let offer = offer(&bytes, 31);
    let image = fetch(&page.web, &offer, folder.path(), &Going::default()).unwrap();
    assert!(is_whole(&image));
    fs::write(&image, "something else").unwrap();
    assert!(!is_whole(&image));
    fs::remove_file(&image).unwrap();
    assert!(!is_whole(&image));
}

#[test]
fn a_download_that_minds_the_network_neither_starts_nor_goes_on_over_a_dear_one() {
    let bytes = image_with(&App::default());
    let offer = offer(&bytes, 31);
    let page = Page::with(Serves {
        bytes: bytes.clone(),
        waits: Some(Duration::from_millis(100)),
        ..Serves::default()
    });
    let folder = tempfile::tempdir().unwrap();
    let is_free = Arc::new(AtomicBool::new(false));
    let minding = || {
        let is_free = Arc::clone(&is_free);
        Going::only_while(move || is_free.load(Ordering::SeqCst))
    };
    let get = |going: &Going| fetch(&page.web, &offer, folder.path(), going);
    assert_eq!(get(&minding()), Err(Fault::Cancelled));
    assert!(page.asked().is_empty(), "not a byte");

    is_free.store(true, Ordering::SeqCst);
    let going = minding();
    thread::scope(|scope| {
        let comes = scope.spawn(|| get(&going));
        while going.percent() < 20 {
            assert!(!comes.is_finished());
            thread::sleep(Duration::from_millis(10));
        }
        is_free.store(false, Ordering::SeqCst);
        assert_eq!(comes.join().unwrap(), Err(Fault::Cancelled));
    });

    is_free.store(true, Ordering::SeqCst);
    page.changes(|serves| serves.waits = None);
    let image = get(&minding()).unwrap();
    assert_eq!(fs::read(&image).unwrap(), bytes);
    let asked = page.asked();
    assert!(
        asked.last().unwrap().ends_with('-'),
        "it goes on: {asked:?}"
    );

    is_free.store(false, Ordering::SeqCst);
    assert_eq!(get(&minding()), Ok(image), "what is here costs nothing");
    assert_eq!(page.asked().len(), asked.len());
}
