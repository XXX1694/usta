use ade_bridge::Stands;
use serde_json::{Value, json};

use crate::by_cable::{Harbor, IPHONE, put};

const REMOVE: &str = "device_app";
const THIS: Option<&str> = Some("toolu_this");

fn remove() -> Value {
    json!({ "do": "remove" })
}

#[test]
fn a_card_that_was_only_shown_or_refused_lets_nothing_run() {
    let harbor = Harbor::with_a_phone();
    let plan = harbor.shows(REMOVE, remove());
    let unread = harbor.calls(REMOVE, remove(), THIS).unwrap_err();
    assert!(unread.contains("was not asked about this"), "{unread}");

    assert!(harbor.turns(REMOVE, &plan, THIS, Stands::Shown));
    for other in [None, Some("toolu_other")] {
        let shown = harbor.calls(REMOVE, remove(), other).unwrap_err();
        assert!(shown.contains("heard no yes"), "{shown}");
    }
    assert!(harbor.turns(REMOVE, &plan, THIS, Stands::Refused));
    for call in [None, THIS, Some("toolu_other")] {
        let refused = harbor.calls(REMOVE, remove(), call).unwrap_err();
        assert!(refused.contains("was not asked about this"), "{refused}");
    }
    assert!(!harbor.turns(REMOVE, &plan, THIS, Stands::Allowed));
    assert!(!harbor.said().contains("uninstall"), "{}", harbor.said());
}

#[test]
fn an_answer_in_the_terminal_counts_only_for_the_call_it_was_about() {
    let harbor = Harbor::with_a_phone();
    let plan = harbor.shows(REMOVE, remove());
    assert!(harbor.turns(REMOVE, &plan, THIS, Stands::Shown));
    assert!(harbor.turns(REMOVE, &plan, THIS, Stands::Left));
    let after_a_no = harbor.asks(REMOVE, remove()).unwrap_err();
    assert!(after_a_no.contains("heard no yes"), "{after_a_no}");
    let next = harbor.calls(REMOVE, remove(), Some("toolu_next"));
    assert!(next.unwrap_err().contains("answer on the card in Usta"));
    assert!(!harbor.said().contains("uninstall"), "{}", harbor.said());

    harbor.calls(REMOVE, remove(), THIS).unwrap();
    assert!(harbor.said().contains("uninstall com.example.shop"));
    assert!(harbor.calls(REMOVE, remove(), THIS).is_err(), "once");

    let plan = harbor.shows(REMOVE, remove());
    harbor.turns(REMOVE, &plan, None, Stands::Shown);
    harbor.turns(REMOVE, &plan, None, Stands::Left);
    let nameless = harbor.asks(REMOVE, remove()).unwrap_err();
    assert!(nameless.contains("heard no yes"), "{nameless}");
}

#[test]
fn a_yes_counts_for_the_words_that_stood_on_the_card() {
    let harbor = Harbor::with_a_phone();
    let clear = json!({ "do": "clear_data" });
    let removes = harbor.shows(REMOVE, remove());
    let clears = harbor.shows(REMOVE, clear.clone());
    assert!(!harbor.turns(REMOVE, "On a phone\nDoes something", None, Stands::Shown));
    assert!(harbor.turns(REMOVE, &removes, None, Stands::Shown));
    assert!(harbor.turns(REMOVE, &clears, None, Stands::Shown));
    assert!(harbor.turns(REMOVE, &clears, None, Stands::Allowed));
    let other = harbor.asks(REMOVE, remove()).unwrap_err();
    assert!(other.contains("not what the person was shown"), "{other}");
    assert!(harbor.asks(REMOVE, clear).is_err(), "a yes is spent once");
    assert!(!harbor.said().contains("uninstall"), "{}", harbor.said());
}

fn of_an_iphone(harbor: &Harbor, built_by_developer: bool) {
    let app = json!({
        "bundleIdentifier": "com.example.shop",
        "builtByDeveloper": built_by_developer,
    });
    let answer = json!({ "result": { "apps": [app] } });
    put(harbor.home.path(), "apps.json", &answer.to_string());
}

const INFO: &str = "<plist version=\"1.0\"><dict><key>CFBundleName</key><string>Shop</string>\
                    <key>CFBundleIdentifier</key><string>com.example.shop</string></dict></plist>";

#[test]
fn a_link_reaches_only_an_app_that_a_developer_put_on_the_iphone() {
    let harbor = Harbor::open();
    let project = "PRODUCT_BUNDLE_IDENTIFIER = com.example.shop;\n";
    put(
        harbor.project.path(),
        "ios/Shop.xcodeproj/project.pbxproj",
        project,
    );
    put(
        harbor.project.path(),
        "pubspec.yaml",
        "name: shop\nflutter:\n",
    );
    harbor
        .toolbox
        .open_the_way_to_a_phone(harbor.session, IPHONE);
    let link = json!({ "link": "shop://cart/7" });
    of_an_iphone(&harbor, false);
    let refused = harbor.asks("device_link", link.clone()).unwrap_err();
    assert!(
        refused.contains("an app a developer put there"),
        "{refused}"
    );
    assert!(!harbor.said().contains("launch"), "{}", harbor.said());
    of_an_iphone(&harbor, true);
    harbor.asks("device_link", link).unwrap();
    assert!(harbor.said().contains("--payload-url shop://cart/7"));
}

#[test]
fn the_card_names_the_app_inside_the_build_and_sees_its_program_change() {
    const SHOP: &str = "build/ios/iphoneos/Runner.app";
    let harbor = Harbor::open();
    let project = "PRODUCT_BUNDLE_IDENTIFIER = com.example.shop;\n";
    let root = harbor.project.path();
    put(root, "ios/Runner.xcodeproj/project.pbxproj", project);
    put(root, "pubspec.yaml", "name: shop\nflutter:\n");
    put(root, &format!("{SHOP}/Info.plist"), INFO);
    put(root, &format!("{SHOP}/Frameworks/App.framework/App"), "one");
    harbor
        .toolbox
        .open_the_way_to_a_phone(harbor.session, IPHONE);
    let install = || json!({ "file": SHOP });

    let card = harbor.agrees("device_install", install());
    assert!(card.contains("Installs com.example.shop\n"), "{card}");
    assert!(!card.contains("Careful"), "{card}");
    put(
        root,
        &format!("{SHOP}/Frameworks/App.framework/App"),
        "other",
    );
    let changed = harbor.asks("device_install", install()).unwrap_err();
    assert!(
        changed.contains("not what the person was shown"),
        "{changed}"
    );

    let of_another = INFO.replace("example.shop", "example.bank");
    put(root, &format!("{SHOP}/Info.plist"), &of_another);
    let card = harbor.shows("device_install", install());
    assert!(card.contains("Installs com.example.bank\n"), "{card}");
    let warns = "Careful: the app of this project is com.example.shop, not com.example.bank.";
    assert!(card.ends_with(warns), "{card}");
    put(root, &format!("{SHOP}/Info.plist"), "bplist00 broken");
    let card = harbor.shows("device_install", install());
    assert!(
        card.contains("could not read from this file which app"),
        "{card}"
    );
}
