#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::Device;
use ade_devices::android::Sdk;
use support::{Stage, says};

const DUMP: &str = "-s emulator-5554 exec-out uiautomator dump /dev/tty";
const HOME: &str = "-s emulator-5554 shell am start -a android.intent.action.MAIN -c \
                    android.intent.category.HOME";
const ICON: &str =
    "-s emulator-5554 shell monkey -p com.android.chrome -c android.intent.category.LAUNCHER 1";

fn browser(page: &str) -> String {
    format!(
        "<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation=\"0\">\
         <node index=\"0\" text=\"\" resource-id=\"com.android.chrome:id/compositor_view_holder\" \
         class=\"android.widget.FrameLayout\" package=\"com.android.chrome\" content-desc=\"\" \
         enabled=\"true\" bounds=\"[0,0][1280,2856]\">{page}</node></hierarchy>\n\
         UI hierchary dumped to: /dev/tty\n"
    )
}

fn lost() -> String {
    browser("")
}

fn shown() -> String {
    browser(
        "<node index=\"0\" text=\"Tickets\" resource-id=\"\" class=\"android.webkit.WebView\" \
         package=\"com.android.chrome\" content-desc=\"\" enabled=\"true\" \
         bounds=\"[0,324][1280,2784]\" />",
    )
}

fn nudges_while_reading(dumps: &[String]) -> (Vec<bool>, usize) {
    let stage = Stage::open();
    let turns: Vec<_> = dumps.iter().map(|dump| says(dump)).collect();
    let adb = stage
        .fake("adb")
        .in_turns(DUMP, &turns)
        .on(HOME, says("Starting"))
        .on(ICON, says("Events injected: 1"))
        .build();
    let mut device = Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap();
    let mut seen = Vec::new();
    while adb.calls().iter().filter(|call| *call == DUMP).count() < dumps.len() {
        let tree = device.tree().unwrap();
        seen.push(format!("{tree:?}").contains("Tickets"));
    }
    let calls = adb.calls();
    let homes = calls.iter().filter(|call| *call == HOME).count();
    let icons = calls.iter().filter(|call| *call == ICON).count();
    assert_eq!(homes, icons);
    (seen, homes)
}

#[test]
fn a_page_that_stays_away_from_the_tree_is_woken_and_the_same_reading_has_it() {
    let (seen, nudges) = nudges_while_reading(&[shown(), lost(), lost(), lost(), shown()]);
    assert_eq!((seen, nudges), (vec![true, false, false, true], 1));
}

#[test]
fn a_page_that_comes_by_itself_is_left_alone() {
    let (_, nudges) = nudges_while_reading(&[lost(), lost(), shown(), lost(), lost(), shown()]);
    assert_eq!(nudges, 0);
}

#[test]
fn a_browser_without_any_page_is_not_nudged_for_ever() {
    let (_, nudges) = nudges_while_reading(&vec![lost(); 14]);
    assert_eq!(nudges, 2);
}
