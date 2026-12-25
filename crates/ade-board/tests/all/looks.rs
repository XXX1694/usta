use std::path::Path;

use ade_board::{LaneState, Look, RunState, Stands, StepState, accept, pairs};

use crate::support::{Desk, NINE, TWO, Traits, desk};

fn looking(paints: Option<[u8; 3]>, clock: bool) -> Traits {
    Traits {
        paints,
        ticks: clock,
        ..Traits::default()
    }
}

fn run_on(desk: &Desk, devices: &[&str]) -> RunState {
    desk.board.keep_looks(true);
    let id = desk.board.start(desk.order(devices, vec![])).unwrap();
    desk.finished(&id).as_ref().clone()
}

fn changed(run: &RunState, accepted: &Path) -> Vec<(usize, usize)> {
    let pairs = pairs(run, accepted).into_iter();
    pairs
        .filter_map(|pair| match pair.stands {
            Stands::Changed(places) => Some((pair.lane, places.len())),
            _ => None,
        })
        .collect()
}

#[test]
fn a_run_without_a_change_shows_none_ten_times_and_another_colour_is_found_on_each_platform() {
    let accepted = tempfile::tempdir().unwrap();
    let place = accepted.path();
    let usual = [(TWO, looking(None, true)), (NINE, looking(None, true))];
    let desk_before = desk(&usual);
    let first = run_on(&desk_before, &[TWO, NINE]);
    let found = pairs(&first, place);
    assert_eq!(found.len(), 2, "the last check of the cart, on each phone");
    assert!(found.iter().all(|pair| pair.stands == Stands::First));
    assert!(found.iter().all(|pair| pair.before.is_none()));
    for pair in &found {
        accept(&first, pair, place).unwrap();
    }
    for _ in 0..10 {
        let again = run_on(&desk_before, &[TWO, NINE]);
        let stands: Vec<Stands> = pairs(&again, place)
            .into_iter()
            .map(|it| it.stands)
            .collect();
        assert_eq!(stands, [Stands::Same, Stands::Same]);
    }

    let red = Some([200, 30, 30]);
    let desk_after = desk(&[(TWO, looking(red, true)), (NINE, looking(red, true))]);
    let after = run_on(&desk_after, &[TWO, NINE]);
    assert_eq!(changed(&after, place), [(0, 1), (1, 1)]);
    let pair = pairs(&after, place).remove(0);
    let Stands::Changed(places) = &pair.stands else {
        panic!("{pair:?}");
    };
    let area = places[0].share_of(pair.after.size);
    assert!((area.top - 0.5).abs() < 0.01 && (area.height - 0.1).abs() < 0.01);
    assert!(pair.before.is_some_and(|look| look.file.starts_with(place)));

    accept(&after, &pairs(&after, place)[0], place).unwrap();
    assert_eq!(changed(&after, place), [(1, 1)], "only what was accepted");
}

#[test]
fn a_picture_of_another_size_or_mood_is_no_pair() {
    let accepted = tempfile::tempdir().unwrap();
    let place = accepted.path();
    let first = run_on(&desk(&[(TWO, looking(None, false))]), &[TWO]);
    accept(&first, &pairs(&first, place)[0], place).unwrap();
    let wider = Traits {
        wide: 20,
        ..looking(Some([9, 9, 9]), false)
    };
    let dark = Traits {
        mood: "dark",
        ..looking(Some([9, 9, 9]), false)
    };
    for traits in [wider, dark] {
        let after = run_on(&desk(&[(TWO, traits)]), &[TWO]);
        assert_eq!(pairs(&after, place)[0].stands, Stands::NotAlike);
    }
}

#[test]
fn a_private_field_is_painted_over_and_compared_with_nothing() {
    let accepted = tempfile::tempdir().unwrap();
    let hides = Traits {
        hides_the_button: true,
        ..looking(Some([200, 30, 30]), false)
    };
    let run = run_on(&desk(&[(TWO, hides)]), &[TWO]);
    let pair = pairs(&run, accepted.path()).remove(0);
    let picture = image::open(&pair.after.file).unwrap().into_rgb8();
    let (width, height) = picture.dimensions();
    assert_eq!(picture.get_pixel(width / 2, height * 55 / 100).0, [128; 3]);
    assert!(!picture.pixels().any(|pixel| pixel.0 == [200, 30, 30]));
}

#[test]
fn nobody_who_did_not_ask_for_pictures_waits_for_them() {
    let desk = desk(&[(TWO, looking(None, false))]);
    let id = desk.board.start(desk.order(&[TWO], vec![])).unwrap();
    let run = desk.finished(&id);
    assert!(run.lanes[0].steps.iter().all(|step| step.look.is_none()));
}

#[test]
fn a_report_read_again_finds_its_pictures_beside_it() {
    let desk = desk(&[(TWO, looking(None, false))]);
    let run = run_on(&desk, &[TWO]);
    let reports = run.report.as_ref().unwrap().parent().unwrap();
    let archived = ade_board::archive(reports.parent().unwrap()).remove(0);
    let look = archived.run.unwrap().lanes[0]
        .steps
        .last()
        .cloned()
        .unwrap();
    assert!(look.look.is_some_and(|look| look.file.is_file()));
}

#[test]
fn looks_accepted_at_the_same_moment_are_all_kept() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("looks");
    let file = folder.path().join("shown.png");
    image::RgbImage::new(4, 4).save(&file).unwrap();
    let look = Look {
        file,
        size: (4, 4),
        ..Look::default()
    };
    let shown = StepState {
        look: Some(look),
        ..StepState::default()
    };
    let run = RunState {
        id: "20261226-0330-pay-aaaaaa".to_owned(),
        scenario: "Pay".to_owned(),
        steps: (0..8).map(|at| format!("Step {at}")).collect(),
        lanes: vec![LaneState {
            name: "Phone Two".to_owned(),
            platform: "ios".to_owned(),
            steps: vec![shown; 8],
            ..LaneState::default()
        }],
        ..RunState::default()
    };
    let found = pairs(&run, &place);
    std::thread::scope(|scope| {
        for pair in &found {
            scope.spawn(|| accept(&run, pair, &place).unwrap());
        }
    });
    let stands: Vec<Stands> = pairs(&run, &place)
        .into_iter()
        .map(|it| it.stands)
        .collect();
    assert_eq!(stands, vec![Stands::Same; 8]);
}
