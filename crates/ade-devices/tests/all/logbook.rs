use ade_devices::android::Sdk;
use ade_devices::logbook::{Book, Entry, Filter, Journal, Level, State, reports_of};

use crate::support::emulator::until;
use crate::support::{Stage, fails, says};

const LOG: &str = include_str!("../fixtures/logcat_time.txt");
const CRASHES: &str = include_str!("../fixtures/logcat_crash.txt");
const REPORT: &str = include_str!("../fixtures/shop.ips");
const APP: &str = "com.example.shop";
const PID: &str = "-s R58N12ABCDE shell pidof -s com.example.shop";
const CRASH: &str = "-s R58N12ABCDE logcat -b crash -v time -d";
const FOLLOW: &str = "-s R58N12ABCDE logcat -v time --pid=4242";

fn texts<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Vec<&'a str> {
    entries.into_iter().map(|entry| &*entry.text).collect()
}

fn recorded() -> Vec<Entry> {
    let mut book = Book::default();
    LOG.lines().for_each(|line| book.logcat(line));
    book.entries()
}

#[test]
fn a_line_of_logcat_falls_into_time_level_tag_and_text() {
    let entries = recorded();
    let first = &entries[0];
    assert_eq!(
        (&*first.at, &*first.tag),
        ("12-30 15:24:32.123", "ActivityThread")
    );
    assert_eq!(
        (first.level, &*first.text),
        (Level::Verbose, "Loading (cached) shop")
    );
    assert_eq!(&*entries[2].tag, "Net (cart)");
    assert_eq!(
        entries[1].told(),
        "12-30 15:24:32.200 flutter Observatory listening"
    );
    let marks = |entry: &&Entry| entry.text.contains("beginning of");
    assert!(entries.iter().find(marks).is_none(), "dividers say nothing");
}

#[test]
fn a_level_and_a_word_narrow_the_log() {
    let entries = recorded();
    let shown = |least: Level, sought: &str| -> Vec<&str> {
        let filter = Filter {
            least,
            sought: sought.to_owned(),
        };
        texts(entries.iter().filter(|entry| filter.lets(entry)))
    };
    assert_eq!(shown(Level::Verbose, "").len(), entries.len());
    assert_eq!(
        shown(Level::Warning, "")[..2],
        ["Slow answer: 1200 ms", "Cart is empty"]
    );
    assert_eq!(shown(Level::Verbose, "CART").len(), 4);
    assert_eq!(shown(Level::Verbose, " net ("), ["Slow answer: 1200 ms"]);
    assert_eq!(
        shown(Level::Fatal, "nullpointer").len(),
        1,
        "a crash is never hidden by a level"
    );
}

#[test]
fn a_crash_stands_out_from_its_first_line_to_its_last() {
    let entries = recorded();
    let crash = texts(entries.iter().filter(|entry| entry.is_a_crash));
    assert_eq!(
        crash,
        [
            "FATAL EXCEPTION: main",
            "Process: com.example.shop, PID: 4242",
            "java.lang.NullPointerException: cart",
            "\tat com.example.shop.Cart.pay(Cart.kt:31)",
        ]
    );
    assert_eq!(entries.last().map(|entry| entry.is_a_crash), Some(false));
}

#[test]
fn what_a_console_prints_has_levels_and_crashes_too() {
    let mut book = Book::default();
    for line in [
        "flutter: cart opened",
        "",
        "[ERROR:flutter/runtime/dart_vm_initializer.cc(40)] Unhandled Exception: Bad state",
        "#0      Cart.pay (package:shop/cart.dart:31:5)",
        "flutter: still here",
    ] {
        book.console(line);
    }
    let entries = book.entries();
    let told: Vec<(Level, bool)> = entries.iter().map(|it| (it.level, it.is_a_crash)).collect();
    assert_eq!(
        told,
        [
            (Level::Info, false),
            (Level::Error, true),
            (Level::Info, true),
            (Level::Info, false),
        ]
    );
}

#[test]
fn the_log_follows_the_process_of_the_app_and_no_other() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(PID, &[fails(""), says("4242\n")])
        .on(CRASH, says(CRASHES))
        .on(FOLLOW, says(LOG))
        .build();
    let sdk = Sdk::with(adb.program(), None);
    let journal = Journal::of_an_app(&sdk, "R58N12ABCDE", APP).unwrap();
    until("an old crash", || !journal.entries().is_empty());
    let entries = journal.entries();
    assert!(entries.iter().all(|entry| !entry.text.contains("whatsapp")));
    until("the app", || journal.state() == State::Follows);
    until("its lines", || {
        texts(&journal.entries()).contains(&"Observatory listening")
    });
    let turned = journal.pages();
    journal.clear();
    assert!(journal.entries().is_empty() && journal.pages() > turned);
    drop(journal);
    let calls = adb.calls();
    let is_known = |call: &String| [PID, CRASH, FOLLOW].contains(&call.as_str());
    assert!(calls.iter().all(is_known), "{calls:?}");
}

#[test]
fn a_log_that_ended_by_itself_is_taken_up_where_it_ended() {
    const FIRST: &str = "12-30 15:24:32.123 I/flutter ( 4242): cart opened\n\
        12-30 15:24:32.200 I/flutter ( 4242): cart paid\n";
    const AGAIN: &str = "12-30 15:24:32.200 I/flutter ( 4242): cart paid\n\
        12-30 15:24:32.200 I/flutter ( 4242): receipt printed\n";
    const GOES_ON: &str = "-s R58N12ABCDE logcat -v time --pid=4242 -T <12-30 15:24:32.200>";
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(PID, says("4242\n"))
        .on(FOLLOW, says(FIRST))
        .on(GOES_ON, says(AGAIN))
        .build();
    let sdk = Sdk::with(adb.program(), None);
    let journal = Journal::of_an_app(&sdk, "R58N12ABCDE", APP).unwrap();
    until("the rest of the log", || {
        texts(&journal.entries()).contains(&"receipt printed")
    });
    let entries = journal.entries();
    assert_eq!(
        texts(&entries),
        ["cart opened", "cart paid", "receipt printed"]
    );
}

#[test]
fn a_phone_that_left_says_so() {
    let stage = Stage::open();
    let gone = fails("adb: device 'R58N12ABCDE' not found");
    let adb = stage
        .fake("adb")
        .on(PID, gone.clone())
        .on(CRASH, gone)
        .build();
    let sdk = Sdk::with(adb.program(), None);
    let journal = Journal::of_an_app(&sdk, "R58N12ABCDE", APP).unwrap();
    until("the loss", || journal.state() == State::Lost);
}

#[test]
fn only_the_last_crashes_of_the_app_leave_an_iphone() {
    let stage = Stage::open();
    let names = [
        "Shop-2026-12-28-101010.ips",
        "Shop-2026-12-30-101010.ips",
        "WhatsApp-2026-12-30-111111.ips",
        "Shop-2026-12-29-101010.ips",
        "Shop-2026-12-27-101010.ips",
    ];
    let files: Vec<serde_json::Value> = names
        .iter()
        .map(|name| serde_json::json!({ "name": name, "relativePath": name }))
        .collect();
    let listed = serde_json::json!({ "result": { "files": files } }).to_string();
    let xcrun = stage
        .fake("xcrun")
        .saving("devicectl device info files", listed.as_bytes())
        .saving("devicectl device copy from", REPORT.as_bytes())
        .build();
    let folder = stage.path().join("kept");
    let app = ("Shop", Some("com.example.Shop"));

    let reports = reports_of(&xcrun.program(), "UDID", app, &folder).unwrap();

    assert_eq!(reports.len(), 3);
    assert_eq!(reports[0].file, folder.join("Shop-2026-12-30-101010.ips"));
    assert_eq!(reports[0].at, "2026-12-30 10:10:10.00 +0500");
    assert_eq!(
        reports[0].why,
        "EXC_CRASH, SIGABRT, Abort trap: 6, abort() called"
    );
    let calls = xcrun.calls();
    assert_eq!(calls.len(), 4);
    assert!(calls.iter().all(|call| !call.contains("WhatsApp")));
    let copy = "devicectl device copy from --device UDID --domain-type systemCrashLogs --source \
                Shop-2026-12-30-101010.ips --destination";
    assert!(calls[1].starts_with(copy), "{}", calls[1]);

    let other = ("Shop", Some("com.example.Other"));
    let none = reports_of(&xcrun.program(), "UDID", other, &folder).unwrap();
    assert!(none.is_empty());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}
