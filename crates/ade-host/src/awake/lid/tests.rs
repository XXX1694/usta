use std::sync::{Arc, Mutex};

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answers {
    Obeys,
    Refuses,
    DoesNotTakeBack,
}

pub(crate) struct Told {
    pub(crate) mac: MacNow,
    pub(crate) has_a_lid: bool,
    pub(crate) answers: Answers,
    pub(crate) brings_no_sleep: bool,
    heard: Vec<bool>,
}

#[derive(Clone)]
pub(crate) struct Pretended(Arc<Mutex<Told>>);

pub(crate) const ALONE_COOL_AT_THE_WALL: MacNow = MacNow {
    has_another_display: Some(false),
    is_plugged: Some(true),
    is_hot: Some(false),
};

impl Pretended {
    pub(crate) fn mac() -> Self {
        Self(Arc::new(Mutex::new(Told {
            mac: ALONE_COOL_AT_THE_WALL,
            has_a_lid: true,
            answers: Answers::Obeys,
            brings_no_sleep: false,
            heard: Vec::new(),
        })))
    }

    pub(crate) fn is(&self, change: impl FnOnce(&mut Told)) {
        change(&mut self.0.lock().unwrap());
    }

    pub(crate) fn heard(&self) -> Vec<bool> {
        let mut heard = self.0.lock().unwrap().heard.clone();
        heard.dedup();
        heard
    }

    pub(crate) fn was_asked(&self) -> usize {
        self.0.lock().unwrap().heard.len()
    }

    pub(crate) fn brings_no_sleep(&self) -> bool {
        self.0.lock().unwrap().brings_no_sleep
    }

    pub(crate) fn kept_in(&self, folder: &Path) -> LidKeeper {
        LidKeeper::at(Box::new(self.clone()), folder)
    }
}

impl Lid for Pretended {
    fn has_a_lid(&self) -> bool {
        self.0.lock().unwrap().has_a_lid
    }

    fn mac(&self) -> MacNow {
        self.0.lock().unwrap().mac
    }

    fn is_told(&mut self, brings_sleep: bool) -> bool {
        let mut told = self.0.lock().unwrap();
        assert!(told.has_a_lid, "a Mac without a lid is told");
        let alone = told.mac.has_another_display == Some(false);
        assert!(alone, "the lid is touched beside another display");
        told.heard.push(brings_sleep);
        let is_taken = match (told.answers, brings_sleep) {
            (Answers::Obeys, _) | (Answers::DoesNotTakeBack, false) => true,
            (Answers::Refuses, _) | (Answers::DoesNotTakeBack, true) => false,
        };
        if is_taken {
            told.brings_no_sleep = !brings_sleep;
        }
        is_taken
    }
}

fn is_marked(folder: &Path) -> bool {
    folder.join(MARK).exists()
}

type Change = fn(&mut Told);

#[test]
fn the_lid_is_held_only_when_it_is_wanted_alone_at_the_wall_and_cool() {
    let power = LidGuard::Power;
    let cases: [(bool, Change, LidHold); 9] = [
        (false, |_| {}, LidHold::Rests),
        (
            false,
            |told| told.mac.is_plugged = Some(false),
            LidHold::Rests,
        ),
        (true, |_| {}, LidHold::Holds),
        (
            true,
            |told| told.mac.is_plugged = Some(false),
            LidHold::HeldBack(power),
        ),
        (
            true,
            |told| told.mac.is_hot = Some(true),
            LidHold::HeldBack(LidGuard::Heat),
        ),
        (
            true,
            |told| told.mac.has_another_display = Some(true),
            LidHold::HeldBack(LidGuard::Display),
        ),
        (
            true,
            |told| told.mac.is_plugged = None,
            LidHold::Unread(power),
        ),
        (
            true,
            |told| told.mac.is_hot = None,
            LidHold::Unread(LidGuard::Heat),
        ),
        (
            true,
            |told| told.mac.has_another_display = None,
            LidHold::Unread(LidGuard::Display),
        ),
    ];
    for (is_wanted, change, stands) in cases {
        let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
        lid.is(change);
        let mut keeper = lid.kept_in(folder.path());
        assert_eq!(keeper.looks(is_wanted), stands);
        let is_held = stands == LidHold::Holds;
        assert_eq!(lid.heard(), [false][..usize::from(is_held)], "{stands:?}");
        assert_eq!(lid.brings_no_sleep(), is_held, "{stands:?}");
        assert_eq!(is_marked(folder.path()), is_held, "{stands:?}");
    }
}

type Ends = fn(&Pretended, &mut LidKeeper);

#[test]
fn each_way_of_ending_gives_the_lid_back() {
    let ends: [(&str, Ends); 6] = [
        ("nobody works", |_, keeper| {
            assert_eq!(keeper.looks(false), LidHold::Rests);
        }),
        ("the power is lost", |lid, keeper| {
            lid.is(|told| told.mac.is_plugged = Some(false));
            assert_eq!(keeper.looks(true), LidHold::HeldBack(LidGuard::Power));
        }),
        ("the Mac is hot", |lid, keeper| {
            lid.is(|told| told.mac.is_hot = Some(true));
            assert_eq!(keeper.looks(true), LidHold::HeldBack(LidGuard::Heat));
        }),
        ("the power cannot be read", |lid, keeper| {
            lid.is(|told| told.mac.is_plugged = None);
            assert_eq!(keeper.looks(true), LidHold::Unread(LidGuard::Power));
        }),
        ("the heat cannot be read", |lid, keeper| {
            lid.is(|told| told.mac.is_hot = None);
            assert_eq!(keeper.looks(true), LidHold::Unread(LidGuard::Heat));
        }),
        ("the host leaves", |lid, keeper| {
            drop(std::mem::replace(
                keeper,
                lid.kept_in(Path::new("/nowhere")),
            ));
        }),
    ];
    for (what, ends) in ends {
        let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
        let mut keeper = lid.kept_in(folder.path());
        assert_eq!(keeper.looks(true), LidHold::Holds);
        assert_eq!(keeper.looks(true), LidHold::Holds);
        ends(&lid, &mut keeper);
        assert_eq!(lid.heard(), [false, true], "{what}");
        assert!(!lid.brings_no_sleep(), "{what}");
        assert!(!is_marked(folder.path()), "{what}");
    }
}

#[test]
fn beside_another_display_the_lid_is_neither_asked_for_nor_given_back() {
    for display in [Some(true), None] {
        let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
        lid.is(|told| {
            told.mac.has_another_display = display;
            told.brings_no_sleep = true;
        });
        let mut keeper = lid.kept_in(folder.path());
        assert_ne!(keeper.looks(true), LidHold::Holds);
        assert_eq!(keeper.looks(false), LidHold::Rests);
        drop(keeper);
        assert_eq!(lid.was_asked(), 0, "{display:?}");
        assert!(lid.brings_no_sleep(), "macOS holds it for its display");
        assert!(!is_marked(folder.path()));
    }
}

#[test]
fn a_display_that_comes_while_the_lid_is_held_leaves_it_to_macos_until_it_is_gone() {
    for display in [Some(true), None] {
        let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
        let mut keeper = lid.kept_in(folder.path());
        assert_eq!(keeper.looks(true), LidHold::Holds);
        lid.is(|told| told.mac.has_another_display = display);
        assert_ne!(keeper.looks(true), LidHold::Holds);
        assert_eq!(keeper.looks(false), LidHold::Rests);
        let mut watcher = lid.clone();
        let given = gives_the_lid_back(folder.path(), &mut watcher);
        assert_eq!(given, Given::LeftToMacos);
        drop(keeper);
        assert_eq!(lid.heard(), [false], "{display:?}: nobody took it back");
        assert!(lid.brings_no_sleep());
        assert!(is_marked(folder.path()), "it is still ours to give back");

        lid.is(|told| told.mac.has_another_display = Some(false));
        let mut next = lid.kept_in(folder.path());
        assert_eq!(next.looks(false), LidHold::Rests);
        assert_eq!(lid.heard(), [false, true]);
        assert!(!is_marked(folder.path()));
    }
}

#[test]
fn a_mac_without_a_lid_is_never_told_anything() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.has_a_lid = false);
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Rests);
    drop(keeper);
    assert_eq!(lid.was_asked(), 0);
    assert!(!is_marked(folder.path()));
}

#[test]
fn a_mac_that_refuses_is_told_so_and_nothing_is_left_behind() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.answers = Answers::Refuses);
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Refused);
    assert!(!is_marked(folder.path()));
    assert_eq!(keeper.looks(false), LidHold::Rests);
    drop(keeper);
    assert_eq!(
        lid.heard(),
        [false],
        "what was never taken is not given back"
    );
}

#[test]
fn a_lid_macos_does_not_take_back_keeps_its_mark_and_is_given_back_again() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.answers = Answers::DoesNotTakeBack);
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    assert_eq!(keeper.looks(false), LidHold::NotGivenBack);
    assert_eq!(keeper.looks(false), LidHold::NotGivenBack);
    assert_eq!(lid.was_asked(), 3, "asked for once, given back twice");
    assert!(lid.brings_no_sleep());
    assert!(
        is_marked(folder.path()),
        "somebody still has to give it back"
    );

    let mut watcher = lid.clone();
    let given = gives_the_lid_back(folder.path(), &mut watcher);
    assert_eq!(given, Given::NotTaken);
    assert!(is_marked(folder.path()));

    lid.is(|told| told.answers = Answers::Obeys);
    assert_eq!(keeper.looks(false), LidHold::Rests);
    assert!(!lid.brings_no_sleep());
    assert!(!is_marked(folder.path()));
}

#[test]
fn without_a_place_for_the_mark_the_lid_is_not_touched() {
    let lid = Pretended::mac();
    let mut keeper = lid.kept_in(Path::new("/nowhere/at/all"));
    assert_eq!(keeper.looks(true), LidHold::Refused);
    assert_eq!(lid.was_asked(), 0);
}

#[test]
fn the_lid_is_asked_for_at_every_look_because_macos_may_have_taken_it_back() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    lid.is(|told| told.brings_no_sleep = false);
    assert_eq!(keeper.looks(true), LidHold::Holds);
    assert_eq!(lid.was_asked(), 2);
    assert!(lid.brings_no_sleep());
}

#[test]
fn a_host_that_was_killed_leaves_a_mark_and_the_next_one_takes_the_lid_over() {
    for goes_on in [false, true] {
        let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
        let mut keeper = lid.kept_in(folder.path());
        assert_eq!(keeper.looks(true), LidHold::Holds);
        std::mem::forget(keeper);
        assert!(lid.brings_no_sleep(), "nobody gave it back");
        assert!(is_marked(folder.path()));

        let mut raised = lid.kept_in(folder.path());
        assert_eq!(lid.was_asked(), 1, "it looks before it acts");
        let stands = raised.looks(goes_on);
        match goes_on {
            true => assert_eq!((stands, lid.heard()), (LidHold::Holds, vec![false])),
            false => assert_eq!((stands, lid.heard()), (LidHold::Rests, vec![false, true])),
        }
        assert_eq!(lid.brings_no_sleep(), goes_on);
        assert_eq!(is_marked(folder.path()), goes_on);
    }
}

#[test]
fn whoever_watches_the_host_gives_back_a_marked_lid_and_no_other() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.brings_no_sleep = true);
    let given = gives_the_lid_back(folder.path(), &mut lid);
    assert_eq!(given, Given::NothingWasHeld);
    assert_eq!(lid.was_asked(), 0, "somebody else holds it");

    fs::write(folder.path().join(MARK), "1").unwrap();
    assert_eq!(gives_the_lid_back(folder.path(), &mut lid), Given::Back);
    assert_eq!(lid.heard(), [true]);
    let again = gives_the_lid_back(folder.path(), &mut lid);
    assert_eq!(again, Given::NothingWasHeld);
    assert_eq!(lid.was_asked(), 1);
}

#[test]
fn a_lid_whose_host_is_silent_for_five_minutes_is_given_back() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    let now = SystemTime::now();
    let soon = now + LEFT_ALONE_AFTER - Duration::from_secs(30);
    let given = gives_back_a_lid_left_alone(folder.path(), &mut lid, soon);
    assert_eq!(given, Given::NothingWasHeld);
    assert_eq!(lid.heard(), [false]);
    let late = now + LEFT_ALONE_AFTER + Duration::from_secs(30);
    let given = gives_back_a_lid_left_alone(folder.path(), &mut lid, late);
    assert_eq!(given, Given::Back);
    assert_eq!(lid.heard(), [false, true]);

    assert_eq!(keeper.looks(true), LidHold::Holds, "the host was only slow");
    assert_eq!(lid.heard(), [false, true, false]);

    let mark = fs::File::options()
        .write(true)
        .open(folder.path().join(MARK));
    mark.unwrap()
        .set_modified(now - LEFT_ALONE_AFTER * 2)
        .unwrap();
    assert_eq!(keeper.looks(true), LidHold::Holds);
    let now = SystemTime::now();
    let given = gives_back_a_lid_left_alone(folder.path(), &mut lid, now);
    assert_eq!(given, Given::NothingWasHeld, "it gave a sign");
    assert_eq!(lid.heard(), [false, true, false]);
}

#[test]
fn the_watcher_gives_back_at_the_end_of_a_worker_and_only_a_silent_lid_while_it_lives() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    let now = SystemTime::now();
    let lives = watches_the_lid(folder.path(), &mut lid, Worker::Lives, now);
    assert_eq!(lives, Given::NothingWasHeld);
    assert_eq!(lid.heard(), [false], "a worker that lives keeps its lid");
    let late = now + LEFT_ALONE_AFTER + Duration::from_secs(1);
    let silent = watches_the_lid(folder.path(), &mut lid, Worker::Lives, late);
    assert_eq!(silent, Given::Back);
    assert_eq!(lid.heard(), [false, true]);

    assert_eq!(keeper.looks(true), LidHold::Holds);
    std::mem::forget(keeper);
    let ended = watches_the_lid(folder.path(), &mut lid, Worker::Ended, now);
    assert_eq!(ended, Given::Back);
    assert_eq!(lid.heard(), [false, true, false, true]);
    assert!(!is_marked(folder.path()));
}
