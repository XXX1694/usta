use std::collections::HashMap;

use super::*;
use crate::live::Place;

fn node(role: &str, name: &str, reference: &str, children: Vec<Node>) -> Node {
    Node {
        name: name.to_owned(),
        reference: reference.to_owned(),
        children,
        ..Node::new(role)
    }
}

fn spot(left: f32, top: f32, width: f32, height: f32) -> Spot {
    Spot::from(Area {
        left,
        top,
        width,
        height,
    })
}

fn sketched(tree: &Node, spots: &[(&str, Spot)]) -> Sketch {
    let spots: HashMap<&str, &Spot> = spots.iter().map(|(at, spot)| (*at, spot)).collect();
    Sketch::of(tree, |node| {
        spots
            .get(node.reference.as_str())
            .map(|spot| (*spot).clone())
    })
}

fn named(sketch: &Sketch, at: Option<usize>) -> (&str, &str) {
    let part = at.and_then(|at| sketch.part(at));
    part.map_or(("nothing", ""), |part| (&part.role, &part.name))
}

fn shop() -> Sketch {
    let pay = node(
        "button",
        "",
        "pay",
        vec![
            node("image", "Card", "icon", vec![]),
            node("text", "Pay now", "words", vec![]),
        ],
    );
    let row = node(
        "cell",
        "Lisbon in October",
        "row",
        vec![
            node("text", "Lisbon", "title", vec![]),
            node("text", "$120", "price", vec![]),
            pay,
        ],
    );
    let tree = node("application", "Harbor", "app", vec![row]);
    sketched(
        &tree,
        &[
            ("app", spot(0.0, 0.0, 1.0, 1.0)),
            ("row", spot(0.1, 0.2, 0.8, 0.2)),
            ("title", spot(0.15, 0.22, 0.3, 0.04)),
            ("price", spot(0.6, 0.22, 0.2, 0.04)),
            ("pay", spot(0.15, 0.3, 0.4, 0.06)),
            ("icon", spot(0.17, 0.31, 0.04, 0.04)),
            ("words", spot(0.25, 0.31, 0.2, 0.04)),
        ],
    )
}

#[test]
fn the_smallest_thing_under_the_finger_is_meant_and_a_button_as_a_whole() {
    let shop = shop();
    let at = |x, y| named(&shop, shop.at(Place::new(x, y)));
    assert_eq!(at(0.2, 0.23), ("text", "Lisbon"));
    assert_eq!(at(0.18, 0.32), ("button", ""), "not the icon inside");
    assert_eq!(at(0.8, 0.35), ("cell", "Lisbon in October"));
    assert_eq!(at(0.5, 0.9), ("screen", "Harbor"));
    assert_eq!(shop.at(Place::new(1.2, 0.5)), None);
}

#[test]
fn the_keyboard_walks_out_in_and_along() {
    let shop = shop();
    let row = shop.inner(0).unwrap();
    assert_eq!(named(&shop, Some(row)), ("cell", "Lisbon in October"));
    let title = shop.inner(row).unwrap();
    assert_eq!(named(&shop, Some(title)), ("text", "Lisbon"));
    let price = shop.beside(title, 1).unwrap();
    assert_eq!(named(&shop, Some(price)), ("text", "$120"));
    assert_eq!(shop.beside(price, -1), Some(title));
    assert_eq!(shop.beside(title, -1), None);
    assert_eq!(shop.outer(title), Some(row));
    assert_eq!(shop.outer(0), None);
    let around: Vec<&str> = shop.holders(title).iter().map(|it| &*it.name).collect();
    assert_eq!(around, ["Harbor", "Lisbon in October"]);
    let beside: Vec<&str> = shop.neighbours(price).iter().map(|it| &*it.name).collect();
    assert_eq!(beside, ["Lisbon", ""]);
}

#[test]
fn what_is_painted_above_hides_what_lies_under_it() {
    let tree = node(
        "page",
        "Cart",
        "page",
        vec![
            node("link", "Terms", "under", vec![]),
            node("dialog", "Delete the cart?", "dialog", vec![]),
        ],
    );
    let above = Spot {
        paint: 9,
        ..spot(0.2, 0.2, 0.6, 0.6)
    };
    let page = sketched(
        &tree,
        &[("under", spot(0.4, 0.4, 0.1, 0.05)), ("dialog", above)],
    );
    let found = page.at(Place::new(0.45, 0.42));
    assert_eq!(named(&page, found), ("dialog", "Delete the cart?"));
}

#[test]
fn what_is_out_of_sight_is_not_there_and_what_sticks_out_is_cut() {
    let tree = node(
        "page",
        "",
        "page",
        vec![
            node("text", "Above", "above", vec![]),
            node("text", "Half", "half", vec![]),
        ],
    );
    let page = sketched(
        &tree,
        &[
            ("above", spot(0.1, -0.4, 0.5, 0.2)),
            ("half", spot(0.1, 0.9, 0.5, 0.3)),
        ],
    );
    assert_eq!(page.parts().len(), 2);
    let area = page.parts()[1].area;
    assert!((area.top + area.height - 1.0).abs() < 1e-6, "{area:?}");
}

#[test]
fn the_text_of_a_password_is_nowhere() {
    let secret = |name: &str, value: &str, secret: bool, inside: &str| Node {
        value: value.to_owned(),
        secret,
        children: match inside.is_empty() {
            true => vec![],
            false => vec![node("text", inside, "inside", vec![])],
        },
        ..node("textbox", name, "field", vec![])
    };
    let fields = [
        secret("Password", "••••••••", true, "••••••••"),
        secret("Password", "hunter2", true, ""),
        secret("hunter2", "hunter2", true, ""),
        secret("Введите пароль", "hunter2", false, "hunter2"),
        secret("PIN", "", false, "hunter2"),
        Node {
            role: "passwordview".to_owned(),
            ..secret("hunter2", "", true, "hunter2")
        },
    ];
    for field in fields {
        let around = node("group", "Sign in hunter2", "group", vec![field.clone()]);
        let tree = node("page", "", "page", vec![around]);
        let spots = [
            ("group", spot(0.1, 0.1, 0.8, 0.5)),
            ("field", spot(0.1, 0.4, 0.8, 0.1)),
            ("inside", spot(0.1, 0.4, 0.4, 0.1)),
        ];
        let page = sketched(&tree, &spots);
        let inside = field.children.iter().any(|child| child.name == "hunter2");
        let known = field.value.contains("hunter2") || inside;
        let said = format!("{page:?}");
        assert!(!known || !said.contains("hunter2"), "{said}");
        let found = page.at(Place::new(0.2, 0.45)).unwrap();
        assert!(page.parts()[found].is_private, "{said}");
    }
    let named = |field: Node| {
        let tree = node("page", "", "page", vec![field]);
        let page = sketched(&tree, &[("field", spot(0.1, 0.4, 0.8, 0.1))]);
        page.parts()[1].name.clone()
    };
    assert_eq!(named(secret("Password", "••••", true, "")), "Password");
    assert_eq!(named(secret("Email", "me@home.kz", false, "")), "Email");
}

#[test]
fn what_the_agent_typed_as_a_secret_is_covered_in_every_name() {
    let tree = node(
        "page",
        "",
        "page",
        vec![node("text", "Your code is 4242!", "note", vec![])],
    );
    let page = sketched(&tree, &[("note", spot(0.1, 0.1, 0.5, 0.1))]);
    let page = page.without(&["4242".to_owned()]);
    assert_eq!(page.parts()[1].name, "Your code is ••••!");
}

fn field(name: &str, value: &str, reference: &str) -> Node {
    Node {
        value: value.to_owned(),
        ..node("textbox", name, reference, vec![])
    }
}

#[test]
fn a_shown_password_without_a_name_is_known_by_the_words_before_it() {
    let tree = node(
        "view",
        "Ferry",
        "page",
        vec![
            node("text", "Email", "e1", vec![]),
            field("", "anya@harbor.example", "email"),
            node("text", "Password again", "e2", vec![]),
            node("text", "At least 8 letters", "e3", vec![]),
            field("", "hunter2", "again"),
            node("text", "hunter2 is short", "e4", vec![]),
            field("", "Lisbon", "town"),
            node("text", "Пароль", "e5", vec![]),
            field("swordfish", "swordfish", "shown"),
            node("button", "Forgot password", "forgot", vec![]),
            field("Search", "ferry", "search"),
        ],
    );
    let tall = |at: u8| spot(0.1, f32::from(at) * 0.1, 0.8, 0.05);
    let sketch = sketched(
        &tree,
        &[
            ("email", tall(0)),
            ("again", tall(1)),
            ("e4", tall(2)),
            ("town", tall(3)),
            ("shown", tall(4)),
            ("search", tall(5)),
        ],
    );
    let private = sketch.parts().iter().filter(|part| part.is_private);
    let private: Vec<&str> = private.map(|part| part.reference.as_str()).collect();
    assert_eq!(private, ["again", "shown"]);
    let said = format!("{sketch:?}");
    assert!(
        !said.contains("hunter2") && !said.contains("swordfish"),
        "{said}"
    );
}

fn form(shift: f32, has_a_field: bool) -> Sketch {
    let mut children = vec![
        node("button", "Pay", "e1", vec![]),
        node("button", "Pay", "e2", vec![]),
    ];
    if has_a_field {
        children.push(field("Password", "hunter2", "e3"));
    }
    let tree = node("view", "Ferry", "page", children);
    let row = |top: f32| spot(0.1, top + shift, 0.8, 0.05);
    sketched(
        &tree,
        &[("e1", row(0.2)), ("e2", row(0.4)), ("e3", row(0.6))],
    )
}

#[test]
fn an_element_that_stands_still_is_the_same_one_and_a_moved_field_is_seen() {
    let first = form(0.0, true);
    assert_eq!(first.stands_still_in(&form(0.001, true), 2), Some(2));
    for moved in [form(0.02, true), form(0.0, false)] {
        assert_eq!(first.stands_still_in(&moved, 2), None);
        assert_eq!(first.found_again_in(&moved, 2), Some(2), "the near one");
    }
    assert_eq!(first.stands_still_in(&form(0.0, true), 0), Some(0));
    assert_eq!(form(0.0, false).stands_still_in(&form(0.0, true), 1), None);
}

#[test]
fn the_buttons_of_the_browser_are_not_the_page() {
    let named = |id: &str, reference: &str| Node {
        id: id.to_owned(),
        ..node("button", "", reference, vec![])
    };
    let tree = node(
        "view",
        "Ferry",
        "page",
        vec![
            named("com.android.chrome:id/tab_switcher_button", "tabs"),
            named("app.harbor.expenses:id/pay", "own"),
            named("pay", "of the page"),
        ],
    );
    let (tabs, own) = (spot(0.8, 0.05, 0.1, 0.05), spot(0.1, 0.5, 0.8, 0.1));
    let sketch = sketched(
        &tree,
        &[
            ("tabs", tabs.clone()),
            ("own", own.clone()),
            ("of the page", own),
        ],
    );
    let areas = sketch.browser_areas();
    assert_eq!(areas.len(), 1, "{areas:?}");
    let (seen, tabs) = (areas[0].center(), tabs.area.center());
    assert!((seen.x - tabs.x).abs() < 0.001 && (seen.y - tabs.y).abs() < 0.001);
}
