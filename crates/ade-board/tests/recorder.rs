#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_board::{Act, Aim, Claim, Expect, Platform, Privacy, Recorder, Step, read, write};
use ade_devices::{Key, Node};

fn page() -> Node {
    let named = |role: &str, name: &str, reference: &str| Node {
        name: name.to_owned(),
        reference: reference.to_owned(),
        ..Node::new(role)
    };
    Node {
        children: vec![
            named("heading", "Cart", "e2"),
            named("text", "Cart is ready", "e3"),
            named("textbox", "PIN code", "e4"),
        ],
        ..Node::new("screen")
    }
}

fn phone() -> Recorder {
    Recorder::on(Platform::Android, "Pixel 9")
}

#[test]
fn a_run_is_recorded_from_the_last_opening_of_the_app() {
    let mut recorder = phone();
    recorder.opened("com.old");
    recorder.tapped(Aim::named("button", "Old"));
    recorder.opened("com.shop");
    recorder.tapped(Aim::named("button", "Sign in"));
    recorder.begun("Sign in");
    recorder.opened("com.shop/.Cart");
    recorder.swiped((200, 700), (210, 300), Some((400, 800)));
    recorder.pressed(Key::Back);
    let there = Claim::There(Aim::named("text", "1 item"));
    recorder.checked("One item", true, there, None);
    let draft = recorder.finished();
    assert_eq!(draft.scenario.name, "Sign in");
    assert_eq!(draft.scenario.apps[&Platform::Android], "com.shop");
    let words: Vec<String> = draft.scenario.steps.iter().map(Step::words).collect();
    assert_eq!(
        words,
        [
            "Tap the button \"Sign in\"",
            "Open com.shop/.Cart",
            "Swipe up",
            "Press back",
            "Check: One item",
        ]
    );
    let Act::Swipe { by, .. } = draft.scenario.steps[2].act else {
        panic!("not a swipe");
    };
    assert_eq!((by, draft.remarks.len()), (0.5, 0));
    let named = draft.named(Some("Two"), "");
    assert_eq!(named.scenario.name, "Two");
    assert_eq!(named.missing_apps().len(), 2);
}

#[test]
fn only_what_is_surely_no_secret_is_written_down() {
    let mut recorder = phone();
    recorder.opened("com.shop");
    let page = page();
    recorder.typed("a {b}", None, None, Privacy::Open);
    recorder.typed("1234", None, page.children.last(), Privacy::Secret);
    recorder.typed("hunter2", None, None, Privacy::Secret);
    recorder.typed("maybe", None, None, Privacy::Unknown);
    let draft = recorder.finished();
    let written = write(&draft.scenario);
    for secret in ["1234", "hunter2", "maybe"] {
        assert!(!written.contains(secret), "{written}");
    }
    assert!(written.contains("type = \"a {{b}\""), "{written}");
    assert_eq!(
        draft.scenario.placeholders(),
        ["pin_code", "password", "typed"]
    );
    assert!(draft.remarks[0].contains("Step 4 types {typed}"));
    assert!(
        read("a.toml", &format!("{written}\n")).is_err(),
        "it has no name yet"
    );
}

#[test]
fn a_secret_that_shows_up_on_the_screen_is_not_written_down_either() {
    let mut recorder = phone();
    recorder.opened("com.shop");
    recorder.typed("aigerim", None, None, Privacy::Unknown);
    recorder.typed("hunter2", None, None, Privacy::Unknown);
    recorder.typed("aigerim", None, None, Privacy::Unknown);
    recorder.begun("Hello");
    let hello = Aim::named("heading", "Hello aigerim");
    recorder.checked("aigerim is greeted", true, Claim::There(hello), None);
    let draft = recorder.finished();
    let written = write(&draft.scenario);
    assert!(
        !written.contains("aigerim") && !written.contains("hunter2"),
        "{written}"
    );
    assert!(written.contains("name = \"Hello {typed}\""), "{written}");
    let typed: Vec<&Act> = draft.scenario.steps.iter().map(|step| &step.act).collect();
    let text = |act: &Act| match act {
        Act::Type { text, .. } => text.clone(),
        _ => String::new(),
    };
    let typed: Vec<String> = typed[..3].iter().map(|act| text(act)).collect();
    assert_eq!(typed, ["{typed}", "{typed_2}", "{typed}"]);
}

#[test]
fn a_check_without_a_target_is_read_from_its_words_or_said_to_compare_nothing() {
    let mut recorder = phone();
    recorder.opened("com.shop");
    recorder.begun("Cart");
    let page = page();
    let words = |text: &str| Claim::Words(text.to_owned());
    recorder.checked("Ready", true, words("The cart is ready now"), Some(&page));
    recorder.checked("Pretty", true, words("It looks good"), Some(&page));
    recorder.checked("Broken", false, words("The cart is empty"), Some(&page));
    let draft = recorder.finished();
    assert_eq!(
        draft.scenario.steps[0].act,
        Act::Check {
            name: "Ready".to_owned(),
            of: Aim::named("text", "Cart is ready"),
            expect: Expect::There,
        }
    );
    assert_eq!(draft.scenario.steps[1].act, Act::Note("Pretty".to_owned()));
    assert_eq!(draft.scenario.steps.len(), 2);
    assert!(draft.remarks[1].contains("nothing to compare with"));
    assert!(draft.remarks[2].contains("had failed and was left out"));
}

#[test]
fn a_run_without_an_opened_app_says_so() {
    let mut recorder = phone();
    recorder.begun("Cart");
    let remarks = recorder.finished().remarks;
    assert!(remarks[0].contains("No app was opened"), "{remarks:?}");
}
