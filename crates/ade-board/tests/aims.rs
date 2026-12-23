#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_board::{Aim, Found, Purpose};
use ade_devices::{Bounds, Node};

fn node(role: &str, name: &str, reference: &str, at: [i32; 4]) -> Node {
    Node {
        name: name.to_owned(),
        reference: reference.to_owned(),
        bounds: Some(Bounds {
            x: at[0],
            y: at[1],
            width: at[2],
            height: at[3],
        }),
        ..Node::new(role)
    }
}

fn page() -> Node {
    let mut save = node("button", "Save", "e4", [0, 300, 100, 40]);
    save.id = "com.shop:id/save".to_owned();
    let mut icon = node("button", "", "e6", [300, 0, 100, 100]);
    icon.id = "com.shop:id/close".to_owned();
    Node {
        children: vec![
            node("heading", "Your  cart", "e2", [0, 0, 200, 40]),
            node("button", "Remove", "e3", [0, 100, 100, 40]),
            node("button", "Remove", "e5", [0, 200, 100, 40]),
            save,
            icon,
            node("image", "", "e7", [200, 400, 100, 100]),
        ],
        ..node("screen", "", "e1", [0, 0, 400, 800])
    }
}

fn reference(aim: &Aim) -> Option<String> {
    aim.find(&page())
        .and_then(|found| found.node().map(|node| node.reference.clone()))
}

#[test]
fn a_target_is_recorded_by_the_most_stable_thing_it_has() {
    let page = page();
    let of = |at: usize| Aim::of(&page.children[at], &page, "Pixel 9");
    assert_eq!(of(0), Aim::named("heading", "Your cart"));
    assert_eq!(of(2).nth, Some(2));
    assert_eq!(of(4).id.as_deref(), Some("close"));
    let place = of(5);
    assert_eq!(place.at, Some((0.625, 0.563)));
    assert_eq!(place.from.as_deref(), Some("an image on Pixel 9"));
    assert!(place.name.is_none() && place.role.is_none());
    for (at, node) in page.children.iter().enumerate().take(5) {
        assert_eq!(reference(&of(at)), Some(node.reference.clone()));
    }
    assert_eq!(place.find(&page), Some(Found::Place((250, 450))));
}

#[test]
fn a_point_is_turned_into_what_lies_under_it() {
    let page = page();
    assert_eq!(
        Aim::at_point((50, 310), &page, "Pixel 9"),
        Aim::named("button", "Save")
    );
    assert_eq!(
        Aim::at_point((390, 790), &page, "Pixel 9").at,
        Some((0.975, 0.988))
    );
}

#[test]
fn another_role_or_other_letters_still_find_it_but_never_a_place_instead_of_a_name() {
    assert_eq!(
        reference(&Aim::named("link", "Save")).as_deref(),
        Some("e4")
    );
    assert_eq!(
        reference(&Aim::named("button", "SAVE")).as_deref(),
        Some("e4")
    );
    let gone = Aim {
        at: Some((0.5, 0.5)),
        ..Aim::named("button", "Pay")
    };
    assert_eq!(gone.find(&page()), None);
}

#[test]
fn a_field_without_a_name_is_found_by_the_label_before_it() {
    let form = Node {
        children: vec![
            node("textbox", "", "e2", [0, 0, 400, 40]),
            node("text", "Passenger", "e3", [0, 50, 100, 20]),
            node("textbox", "", "e4", [0, 80, 400, 40]),
            node("textbox", "", "e5", [0, 130, 400, 40]),
            node("checkbox", "", "e6", [0, 180, 20, 20]),
            node("text", "Return ticket", "e7", [30, 180, 100, 20]),
            node("button", "", "e8", [0, 220, 100, 20]),
        ],
        ..node("screen", "", "e1", [0, 0, 400, 800])
    };
    let found = |role: &str, name: &str| {
        let found = Aim::named(role, name).find(&form)?;
        found.node().map(|node| node.reference.clone())
    };
    assert_eq!(found("textbox", "Passenger").as_deref(), Some("e4"));
    assert_eq!(found("checkbox", "Return ticket").as_deref(), Some("e6"));
    assert_eq!(found("button", "Return ticket").as_deref(), Some("e7"));
    assert_eq!(found("textbox", "Harbour"), None);
}

#[test]
fn a_miss_says_what_was_there_instead_the_closest_first() {
    let missed = Aim::named("button", "Save all").missed(&page());
    assert_eq!(
        missed,
        "looked for the button \"Save all\", the screen shows \"Save\", \"Your cart\", \
         \"Remove\""
    );
    let empty = Aim::named("button", "Pay").missed(&Node::new("screen"));
    assert!(empty.ends_with("nothing with a name"), "{empty}");
}

#[test]
fn a_name_alone_means_the_field_when_typing_and_the_button_when_pressing() {
    let form = Node {
        children: vec![
            node("text", "Name", "e2", [0, 0, 100, 20]),
            node("textbox", "Name", "e3", [0, 30, 400, 40]),
            node("text", "City", "e4", [0, 80, 100, 20]),
            node("textbox", "", "e5", [0, 110, 400, 40]),
            node("text", "Send", "e6", [0, 160, 100, 20]),
            node("button", "Send", "e7", [0, 190, 100, 20]),
        ],
        ..node("screen", "", "e1", [0, 0, 400, 800])
    };
    let found = |name: &str, purpose: Purpose| {
        let aim = Aim {
            name: Some(name.to_owned()),
            ..Aim::default()
        };
        let found = aim.find_to(purpose, &form)?;
        found.node().map(|node| node.reference.clone())
    };
    assert_eq!(found("Name", Purpose::Type).as_deref(), Some("e3"));
    assert_eq!(found("City", Purpose::Type).as_deref(), Some("e5"));
    assert_eq!(found("Send", Purpose::Press).as_deref(), Some("e7"));
    assert_eq!(found("City", Purpose::Press).as_deref(), Some("e4"));
    assert_eq!(found("Name", Purpose::Look).as_deref(), Some("e2"));
    assert_eq!(found("Country", Purpose::Type), None);
}
