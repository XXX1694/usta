use super::*;

const fn millis(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn turn(start: Instant) -> Turn {
    Turn::standing("Reading auth.rs".into(), start)
}

fn turned(to: &'static str) -> (Turn, Instant) {
    let start = Instant::now();
    let mut turn = turn(start);
    let changed = start + NOW_STOOD;
    turn.follows(&to.into(), changed, false);
    (turn, changed)
}

fn seen(layer: &Layer) -> &str {
    match layer.place {
        Place::Told => "",
        _ => &layer.text[layer.shown.clone()],
    }
}

#[test]
fn what_two_lines_begin_with_is_kept_by_whole_words() {
    assert_eq!(
        stem("Reading auth.rs", "Reading login.rs"),
        "Reading ".len()
    );
    assert_eq!(stem("Reading a.rs", "Running tests"), 0, "no word is cut");
    let waits = "Claude is waiting for Builder ";
    let (two, one) = (format!("{waits}1 and Builder 2"), format!("{waits}2"));
    assert_eq!(stem(&two, &one), waits.len(), "a digit is a word too");
    assert_eq!(stem("Thinking", "Thinking hard"), "Thinking".len());
    assert_eq!(stem("Thinking hard", "Thinking"), "Thinking".len());
    assert_eq!(stem("Reading", "Readings"), 0);
    assert_eq!(stem("Пишу тест", "Пишу код"), "Пишу ".len());
}

#[test]
fn only_the_end_that_changed_moves_and_never_two_ends_at_once() {
    let (turn, changed) = turned("Reading login.rs");
    let whole = NOW_GOES + NOW_COMES;
    let mut came = false;
    for after in 0..=whole.as_millis() as u64 + 20 {
        let layers = turn.layers(changed + millis(after));
        let stands: Vec<_> = layers
            .iter()
            .filter(|it| it.place == Place::Stands)
            .collect();
        assert_eq!(stands.len(), 1, "one line holds the place, at {after} ms");
        let leaves = layers
            .iter()
            .find(|it| matches!(it.place, Place::Leaves(_)));
        let comes = layers.iter().find(|it| matches!(it.place, Place::Comes(_)));
        assert!(
            leaves.is_none() || comes.is_none(),
            "two ends at {after} ms"
        );
        came |= comes.is_some();
        assert!(
            !(came && leaves.is_some()),
            "the old end is back at {after} ms"
        );
        let said: String = layers.iter().map(seen).collect();
        let was = ["Reading auth.rs", "Reading login.rs"];
        assert!(was.contains(&said.as_str()), "{said:?} was never said");
        if let Some(end) = leaves.or(comes) {
            assert_eq!(seen(stands[0]), "Reading ", "the beginning stands");
            assert_eq!(end.text, stands[0].text, "both are cut from one line");
        }
    }
    assert_eq!(turn.face(changed + whole), Face::Whole);
    assert!(came);
}

#[test]
fn the_old_end_is_gone_before_the_new_one_begins() {
    let (turn, changed) = turned("Reading login.rs");
    let Face::Goes { left, .. } = turn.face(changed) else {
        panic!("it goes first");
    };
    assert_eq!(left, 1.0);
    let Face::Goes { left, .. } = turn.face(changed + NOW_GOES / 2) else {
        panic!("it still goes");
    };
    assert!(left > 0.4 && left < 0.6, "{left}");
    let Face::Comes { come, .. } = turn.face(changed + NOW_GOES) else {
        panic!("then the new end comes");
    };
    assert_eq!(come, 0.0);
    let comes: Vec<f32> = (0..200)
        .map(
            |after| match turn.face(changed + NOW_GOES + millis(after)) {
                Face::Comes { come, .. } => come,
                other => panic!("{other:?}"),
            },
        )
        .collect();
    assert!(comes.is_sorted(), "the new words never step back");
}

#[test]
fn a_line_with_nothing_in_common_goes_and_comes_whole() {
    let (turn, changed) = turned("Running the tests");
    let layers = turn.layers(changed);
    assert_eq!(seen(&layers[0]), "", "nothing stands");
    assert_eq!(seen(&layers[1]), "Reading auth.rs");
    let layers = turn.layers(changed + NOW_GOES);
    assert_eq!(seen(&layers[1]), "Running the tests");
}

#[test]
fn an_end_that_is_not_there_takes_no_time() {
    let start = Instant::now();
    let mut longer = Turn::standing("Thinking".into(), start);
    let changed = start + NOW_STOOD;
    longer.follows(&"Thinking hard".into(), changed, false);
    assert!(matches!(longer.face(changed), Face::Comes { .. }));
    let mut shorter = Turn::standing("Thinking hard".into(), start);
    shorter.follows(&"Thinking".into(), changed, false);
    assert!(matches!(shorter.face(changed), Face::Goes { .. }));
    assert_eq!(shorter.face(changed + NOW_GOES), Face::Whole);
}

#[test]
fn words_nobody_could_read_are_simply_replaced() {
    let start = Instant::now();
    let mut turn = turn(start);
    let soon = start + NOW_STOOD - millis(1);
    turn.follows(&"Reading login.rs".into(), soon, false);
    assert_eq!(turn.face(soon), Face::Whole);
    let burst = soon + millis(100);
    turn.follows(&"Reading token.rs".into(), burst, false);
    assert_eq!(turn.face(burst), Face::Whole);
    let calm = burst + NOW_STOOD;
    turn.follows(&"Editing token.rs".into(), calm, false);
    assert!(matches!(turn.face(calm), Face::Goes { .. }), "after a rest");
}

#[test]
fn a_change_half_way_goes_on_with_the_newest_words_and_starts_nothing_over() {
    let (mut turn, changed) = turned("Reading login.rs");
    let again = changed + NOW_GOES + millis(60);
    let Face::Comes { come: before, .. } = turn.face(again) else {
        panic!("the new end comes");
    };
    turn.follows(&"Reading token.rs".into(), again, false);
    let Face::Comes { come, stem } = turn.face(again) else {
        panic!("it goes on coming");
    };
    assert_eq!((come, stem), (before, "Reading ".len()));
    assert_eq!(turn.shown, SharedString::from("Reading token.rs"));
    assert_eq!(turn.face(changed + NOW_GOES + NOW_COMES), Face::Whole);
}

#[test]
fn with_reduced_motion_the_words_are_simply_there() {
    let start = Instant::now();
    let mut turn = turn(start);
    let changed = start + NOW_STOOD * 2;
    turn.follows(&"Running the tests".into(), changed, true);
    assert_eq!(turn.face(changed), Face::Whole);
}

#[test]
fn motion_reduced_half_way_ends_the_turn_at_once() {
    let (mut turn, changed) = turned("Reading login.rs");
    let soon = changed + millis(30);
    assert!(matches!(turn.face(soon), Face::Goes { .. }));
    turn.follows(&"Reading login.rs".into(), soon, true);
    assert_eq!(turn.face(soon), Face::Whole);
    assert_eq!(turn.layers(soon).len(), 1, "and no frame is asked for");
}

#[test]
fn the_same_words_move_nothing() {
    let start = Instant::now();
    let mut turn = turn(start);
    let later = start + NOW_STOOD * 3;
    turn.follows(&"Reading auth.rs".into(), later, false);
    assert_eq!(turn.face(later), Face::Whole);
    assert_eq!(turn.stands_since, start);
}
