use gpui_kit::px;

use super::*;
use crate::bar::cell::What;

const fn millis(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn placed(what: What, text: &str, width: f32) -> Placed {
    Placed {
        cell: Cell::new(what, vec![Run::quiet(text)], text),
        side: Side::Left,
        width: px(width),
    }
}

fn ground(room: f32) -> Ground {
    Ground {
        room: px(room),
        letters: px(13.),
        chat: None,
        is_at_home: false,
        tongue: Tongue::English,
    }
}

fn widths(rooms: &Rooms, now: Instant) -> Vec<Pixels> {
    rooms.drawn(now).iter().map(|cell| cell.width).collect()
}

fn started(now: Instant) -> Rooms {
    let mut rooms = Rooms::default();
    let first = vec![
        placed(What::Settings, "", 30.),
        placed(What::Version, "0.7.0", 50.),
    ];
    rooms.follow(first, ground(1000.), now, false);
    rooms
}

fn with_edits(text: &str, width: f32) -> Vec<Placed> {
    vec![
        placed(What::Settings, "", 30.),
        placed(What::Changes, text, width),
        placed(What::Version, "0.7.0", 50.),
    ]
}

#[test]
fn the_first_cells_are_simply_there() {
    let now = Instant::now();
    let rooms = started(now);
    assert_eq!(widths(&rooms, now), [px(30.), px(50.)]);
    assert!(!rooms.moves(now) && rooms.fades_in(now).is_none());
}

#[test]
fn a_cell_that_comes_opens_its_room_and_its_words_follow() {
    let now = Instant::now();
    let mut rooms = started(now);
    rooms.follow(with_edits("3 files", 80.), ground(1000.), now, false);
    assert!(rooms.moves(now));
    let begins = &rooms.drawn(now)[1];
    assert_eq!((begins.width, begins.words, begins.lit), (px(0.), 0., 1.));
    let half = &rooms.drawn(now + millis(120))[1];
    assert!(half.width > px(40.) && half.width < px(80.) && half.words < 0.5);
    let there = &rooms.drawn(now + millis(430))[1];
    assert_eq!((there.width, there.words), (px(80.), 1.));
    assert!(
        !rooms.moves(now + millis(430)),
        "it stands bright without frames"
    );
    assert_eq!(rooms.fades_in(now + millis(430)), Some(millis(170)));
    assert!(rooms.moves(now + millis(650)), "then its light goes");
    let rests = now + millis(720);
    assert_eq!(rooms.drawn(rests)[1].lit, 0.);
    assert!(!rooms.moves(rests));
}

#[test]
fn a_cell_that_goes_gives_its_room_slowly_and_its_words_at_once() {
    let now = Instant::now();
    let mut rooms = started(now);
    rooms.follow(with_edits("3 files", 80.), ground(1000.), now, false);
    let later = now + millis(1_000);
    let left = vec![
        placed(What::Settings, "", 30.),
        placed(What::Version, "0.7.0", 50.),
    ];
    rooms.follow(left.clone(), ground(1000.), later, false);
    let goes = &rooms.drawn(later + millis(60))[1];
    assert!(goes.is_leaving && goes.words == 0. && goes.width > px(20.));
    rooms.follow(left, ground(1000.), later + millis(360), false);
    assert_eq!(rooms.drawn(later + millis(360)).len(), 2);
}

#[test]
fn a_figure_that_changes_glides_and_is_not_lit() {
    let now = Instant::now();
    let mut rooms = started(now);
    rooms.follow(with_edits("3 файла +61", 80.), ground(1000.), now, false);
    let later = now + millis(1_000);
    rooms.follow(
        with_edits("5 файлов +161", 96.),
        ground(1000.),
        later,
        false,
    );
    let glides = &rooms.drawn(later + millis(80))[1];
    assert!(glides.width > px(80.) && glides.width < px(96.));
    assert_eq!((glides.lit, glides.comes, glides.words), (0., 1., 1.));
}

#[test]
fn another_word_comes_on_its_place_and_is_lit_for_a_moment() {
    let now = Instant::now();
    let mut rooms = started(now);
    rooms.follow(with_edits("Tests passed", 80.), ground(1000.), now, false);
    let later = now + millis(1_000);
    rooms.follow(with_edits("2 failed", 60.), ground(1000.), later, false);
    let turned = &rooms.drawn(later)[1];
    assert_eq!((turned.comes, turned.lit, turned.words), (0., 1., 1.));
}

#[test]
fn another_chat_another_width_and_reduced_motion_move_nothing() {
    let now = Instant::now();
    let other = Ground {
        chat: Some(SessionId::new()),
        ..ground(1000.)
    };
    let home = Ground {
        is_at_home: true,
        ..ground(1000.)
    };
    for (ground, is_still) in [
        (home, false),
        (ground(900.), false),
        (other, false),
        (ground(1000.), true),
    ] {
        let mut rooms = started(now);
        rooms.follow(with_edits("3 files", 80.), ground, now, is_still);
        assert_eq!(widths(&rooms, now), [px(30.), px(80.), px(50.)]);
        assert!(!rooms.moves(now));
    }
}
