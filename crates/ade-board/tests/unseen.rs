#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;

use ade_board::{Act, Expect, LaneIs, Order, RunIs, RunState, Step, Variant};
use ade_devices::Theme;
use support::{Desk, TWO, Traits, aim, check, desk};

const CARD: &str = "4242424242424242";
const ON_THE_SCREEN: &str = "4242 4242 4242 4242";

fn typing(desk: &Desk, into: &str, then: Vec<Step>, variants: Vec<Variant>) -> Order {
    let mut order = desk.order(&[TWO], variants);
    order.values = [("card".to_owned(), CARD.to_owned())].into();
    order.scenario.secrets.clear();
    order.scenario.steps = vec![Step::from(Act::Type {
        text: "{card}".to_owned(),
        into: Some(aim("textbox", into)),
    })];
    order.scenario.steps.extend(then);
    order
}

fn tap(name: &str) -> Step {
    Step::from(Act::Tap(aim("button", name)))
}

fn written(desk: &Desk, run: &RunState) -> String {
    let folder = run.report.as_ref().unwrap().parent().unwrap();
    let mut all = format!("{run:?}{}", desk.board.result(None, "a session").unwrap());
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let kind = path.extension().unwrap().to_owned();
        assert!(
            kind == "html" || kind == "json",
            "{} is kept",
            path.display()
        );
        all.push_str(&fs::read_to_string(path).unwrap());
    }
    all
}

#[test]
fn a_value_in_a_field_that_shows_it_leaves_no_picture_and_no_words() {
    let desk = desk(&[(TWO, Traits::default())]);
    let order = typing(&desk, "Email", vec![tap("Nowhere")], vec![]);
    let id = desk.board.start(order).unwrap();
    let run = desk.finished(&id);

    assert_eq!(run.is, RunIs::Failed);
    let lane = &run.lanes[0];
    assert!(lane.still.is_none() && lane.film.is_none(), "{lane:?}");
    let all = written(&desk, &run);
    assert!(!all.contains(CARD) && !all.contains(ON_THE_SCREEN), "{all}");
    let said = desk.board.result(Some(&id), "").unwrap();
    assert!(said.contains("No picture and no film are kept"), "{said}");
    assert!(all.matches("No picture and no film are kept").count() >= 3);
}

#[test]
fn the_next_variant_on_the_same_phone_keeps_no_picture_of_the_last_one() {
    let refuses_dark = Traits {
        refuses: Some("theme"),
        ..Traits::default()
    };
    let desk = desk(&[(TWO, refuses_dark)]);
    let dark = Variant {
        theme: Some(Theme::Dark),
        ..Variant::default()
    };
    let variants = vec![Variant::default(), dark];
    let order = typing(&desk, "Email", vec![], variants);
    let id = desk.board.start(order).unwrap();
    let run = desk.finished(&id);

    assert_eq!(run.lanes[0].state, LaneIs::Passed);
    assert!(run.lanes[0].unseen.is_none());
    let next = &run.lanes[1];
    assert!(matches!(next.state, LaneIs::Failed { step: None, .. }));
    assert!(next.still.is_none() && next.film.is_none(), "{next:?}");
    assert!(next.unseen.is_some());
}

#[test]
fn a_field_that_hides_what_is_typed_leaves_its_pictures() {
    let desk = desk(&[(TWO, Traits::default())]);
    let order = typing(&desk, "Password", vec![tap("Nowhere")], vec![]);
    let id = desk.board.start(order).unwrap();
    let run = desk.finished(&id);
    let lane = &run.lanes[0];
    assert!(lane.still.is_some() && lane.film.is_some(), "{lane:?}");
    assert!(lane.unseen.is_none());
}

#[test]
fn a_check_still_finds_a_value_that_the_screen_writes_in_its_own_way() {
    let desk = desk(&[(TWO, Traits::default())]);
    let shown = |wanted: &str| {
        let wanted = Expect::Value(wanted.to_owned());
        check("The card is there", aim("textbox", "Email"), wanted)
    };
    let checks = vec![shown("{card}"), shown(ON_THE_SCREEN), shown(CARD)];
    let id = desk
        .board
        .start(typing(&desk, "Email", checks, vec![]))
        .unwrap();
    let run = desk.finished(&id);
    assert_eq!(run.is, RunIs::Passed, "{:#?}", run.lanes[0]);
}
