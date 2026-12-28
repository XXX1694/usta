use std::sync::{Arc, Mutex};

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Answers {
    Obeys,
    Refuses,
    Nods,
}

pub(crate) struct Told {
    pub(crate) mac: MacNow,
    brings_sleep: Option<bool>,
    answers: Answers,
    heard: Vec<bool>,
}

#[derive(Clone)]
pub(crate) struct Pretended(Arc<Mutex<Told>>);

impl Pretended {
    pub(crate) fn mac() -> Self {
        Self(Arc::new(Mutex::new(Told {
            mac: MacNow {
                is_plugged: true,
                is_hot: false,
            },
            brings_sleep: Some(true),
            answers: Answers::Obeys,
            heard: Vec::new(),
        })))
    }

    pub(crate) fn is(&self, change: impl FnOnce(&mut Told)) {
        change(&mut self.0.lock().unwrap());
    }

    pub(crate) fn heard(&self) -> Vec<bool> {
        self.0.lock().unwrap().heard.clone()
    }

    fn brings_sleep_now(&self) -> Option<bool> {
        self.0.lock().unwrap().brings_sleep
    }

    pub(crate) fn kept_in(&self, folder: &Path) -> LidKeeper {
        LidKeeper::at(Box::new(self.clone()), folder)
    }
}

impl Lid for Pretended {
    fn mac(&self) -> MacNow {
        self.0.lock().unwrap().mac
    }

    fn brings_sleep(&self) -> Option<bool> {
        self.0.lock().unwrap().brings_sleep
    }

    fn is_told(&mut self, brings_sleep: bool) -> bool {
        let mut told = self.0.lock().unwrap();
        assert!(told.brings_sleep.is_some(), "a Mac without a lid is told");
        told.heard.push(brings_sleep);
        if told.answers == Answers::Obeys {
            told.brings_sleep = Some(brings_sleep);
        }
        told.answers != Answers::Refuses
    }
}

type Ends = fn(&Pretended, &mut LidKeeper);

fn is_marked(folder: &Path) -> bool {
    folder.join(MARK).exists()
}

#[test]
fn the_lid_is_held_only_when_it_is_wanted_at_the_wall_and_cool() {
    let cases = [
        (false, true, false, LidHold::Rests),
        (false, false, true, LidHold::Rests),
        (true, true, false, LidHold::Holds),
        (true, false, false, LidHold::HeldBack(LidGuard::Power)),
        (true, true, true, LidHold::HeldBack(LidGuard::Heat)),
        (true, false, true, LidHold::HeldBack(LidGuard::Power)),
    ];
    for (is_wanted, is_plugged, is_hot, stands) in cases {
        let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
        lid.is(|told| told.mac = MacNow { is_plugged, is_hot });
        let mut keeper = lid.kept_in(folder.path());
        assert_eq!(
            keeper.looks(is_wanted),
            stands,
            "{is_wanted} {is_plugged} {is_hot}"
        );
        let is_held = stands == LidHold::Holds;
        assert_eq!(lid.heard(), [false][..usize::from(is_held)]);
        assert_eq!(lid.brings_sleep_now(), Some(!is_held));
        assert_eq!(is_marked(folder.path()), is_held);
    }
}

#[test]
fn each_way_of_ending_puts_the_sleep_of_the_lid_back() {
    let ends: [(&str, Ends); 4] = [
        ("nobody works", |_, keeper| {
            assert_eq!(keeper.looks(false), LidHold::Rests);
        }),
        ("the power is lost", |lid, keeper| {
            lid.is(|told| told.mac.is_plugged = false);
            assert_eq!(keeper.looks(true), LidHold::HeldBack(LidGuard::Power));
        }),
        ("the Mac is hot", |lid, keeper| {
            lid.is(|told| told.mac.is_hot = true);
            assert_eq!(keeper.looks(true), LidHold::HeldBack(LidGuard::Heat));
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
        assert_eq!(lid.brings_sleep_now(), Some(true), "{what}");
        assert!(!is_marked(folder.path()), "{what}");
    }
}

#[test]
fn a_lid_somebody_else_holds_is_neither_taken_nor_given_back() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.brings_sleep = Some(false));
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    assert_eq!(keeper.looks(false), LidHold::Rests);
    drop(keeper);
    assert_eq!(lid.heard(), Vec::<bool>::new());
    assert_eq!(lid.brings_sleep_now(), Some(false), "as it stood before");
    assert!(!is_marked(folder.path()));
}

#[test]
fn a_mac_without_a_lid_is_never_told_anything() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.brings_sleep = None);
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Rests);
    drop(keeper);
    assert_eq!(lid.heard(), Vec::<bool>::new());
}

#[test]
fn a_mac_that_refuses_or_only_nods_is_told_so_and_keeps_its_own_rule() {
    for answers in [Answers::Refuses, Answers::Nods] {
        let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
        lid.is(|told| told.answers = answers);
        let mut keeper = lid.kept_in(folder.path());
        assert_eq!(keeper.looks(true), LidHold::Refused);
        assert_eq!(lid.heard(), [false, true], "asked once, then taken back");
        assert!(!is_marked(folder.path()));
        drop(keeper);
        assert_eq!(lid.heard(), [false, true]);
    }
}

#[test]
fn without_a_place_for_the_mark_the_lid_is_not_touched() {
    let lid = Pretended::mac();
    let mut keeper = lid.kept_in(Path::new("/nowhere/at/all"));
    assert_eq!(keeper.looks(true), LidHold::Refused);
    assert_eq!(lid.heard(), Vec::<bool>::new());
}

#[test]
fn what_macos_took_back_meanwhile_is_asked_for_again() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    lid.is(|told| told.brings_sleep = Some(true));
    assert_eq!(keeper.looks(true), LidHold::Holds);
    assert_eq!(lid.heard(), [false, false]);
    assert_eq!(lid.brings_sleep_now(), Some(false));
}

#[test]
fn a_host_that_was_killed_leaves_a_mark_and_the_next_one_gives_the_lid_back() {
    let (folder, lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    std::mem::forget(keeper);
    assert_eq!(lid.brings_sleep_now(), Some(false), "nobody gave it back");
    assert!(is_marked(folder.path()));

    let raised = lid.kept_in(folder.path());
    assert_eq!(lid.heard(), [false, true]);
    assert_eq!(lid.brings_sleep_now(), Some(true));
    assert!(!is_marked(folder.path()));
    drop(raised);
    assert_eq!(lid.heard(), [false, true], "given back once");
}

#[test]
fn whoever_watches_the_host_gives_back_a_marked_lid_and_no_other() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.brings_sleep = Some(false));
    assert!(!gives_the_lid_back(folder.path(), &mut lid));
    assert_eq!(lid.heard(), Vec::<bool>::new(), "somebody else holds it");

    fs::write(folder.path().join(MARK), "1").unwrap();
    assert!(gives_the_lid_back(folder.path(), &mut lid));
    assert_eq!(lid.heard(), [true]);
    assert!(!gives_the_lid_back(folder.path(), &mut lid));
    assert_eq!(lid.heard(), [true]);
}

#[test]
fn a_lid_whose_host_is_silent_for_five_minutes_is_given_back() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    let now = SystemTime::now();
    let soon = now + LEFT_ALONE_AFTER - Duration::from_secs(30);
    assert!(!gives_back_a_lid_left_alone(folder.path(), &mut lid, soon));
    assert_eq!(lid.heard(), [false]);
    let late = now + LEFT_ALONE_AFTER + Duration::from_secs(30);
    assert!(gives_back_a_lid_left_alone(folder.path(), &mut lid, late));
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
    assert!(
        !gives_back_a_lid_left_alone(folder.path(), &mut lid, now),
        "it gave a sign"
    );
    assert_eq!(lid.heard(), [false, true, false]);
}
