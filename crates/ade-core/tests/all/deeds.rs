use ade_core::deeds::{self, Tense};
use ade_core::{RowKind, TimelineItem, ToolRow, ToolStatus, TraceEvent, TraceKind, TracePayload};
use serde_json::{Value, json};

use crate::common::turn::{Turn, by};

const PHONE: &str = "ios:6388779C-AC1B-4B1F-8657-D314B0FB1CB5";
const PIXEL: &str = "android:emulator-5554";

fn call(turn: &mut Turn, tool: &str, input: Value, status: ToolStatus) -> TraceEvent {
    said(turn, tool, tool, input, status)
}

fn said(turn: &mut Turn, tool: &str, words: &str, input: Value, status: ToolStatus) -> TraceEvent {
    let mut event = turn
        .event(TraceKind::ToolCall, words)
        .with_payload(TracePayload::Tool {
            tool: tool.to_owned(),
            input,
            output: None,
            status,
        });
    if status == ToolStatus::Running {
        event.finished_at = None;
    }
    event
}

fn step(turn: &mut Turn, action: &str, detail: &str) -> TraceEvent {
    turn.event(TraceKind::DeviceAction, &format!("{action} · {detail}"))
        .with_payload(TracePayload::Device {
            platform: "android".to_owned(),
            action: action.to_owned(),
            detail: detail.to_owned(),
            capture: None,
        })
}

fn rows(turn: &Turn) -> Vec<&ToolRow> {
    let items = turn.timeline.items().iter();
    items
        .filter_map(|item| match item {
            TimelineItem::Row(row) => Some(row),
            _ => None,
        })
        .collect()
}

fn is_raw(text: &str) -> bool {
    [
        "usta",
        "_",
        "mcp",
        "ios:",
        "android:",
        "emulator-",
        "e220",
        "6388779C",
    ]
    .iter()
    .any(|raw| text.contains(raw))
}

#[test]
fn every_tense_of_a_deed_reads_like_a_person_says_it() {
    let tap = |tense| deeds::say("mcp__usta__device_tap", tense, Some("Wait"));
    assert_eq!(tap(Tense::Asked), "Tap Wait");
    assert_eq!(tap(Tense::Running), "Tapping Wait");
    assert_eq!(tap(Tense::Done), "Tapped Wait");
    let read = |tense| deeds::say("usta: get_accessibility_tree", tense, None);
    assert_eq!(read(Tense::Running), "Reading the screen");
    assert_eq!(read(Tense::Done), "Read the screen");
    assert_eq!(
        deeds::say(
            "mcp__usta__device_steps",
            Tense::Running,
            Some("Settings on Pixel 9 Pro")
        ),
        "Tapping through Settings on Pixel 9 Pro"
    );
}

#[test]
fn a_call_names_what_it_is_about_from_its_own_words() {
    let named = |tool: &str, input: Value| {
        let named = deeds::named(tool, &input);
        deeds::say(tool, Tense::Done, named.as_deref())
    };
    let started = "mcp__usta__device_start";
    assert_eq!(
        named(started, json!({ "device": PHONE })),
        "Started an iOS simulator"
    );
    assert_eq!(
        named(started, json!({ "device": PIXEL })),
        "Started an Android emulator"
    );
    assert_eq!(
        named(started, json!({ "device": "android:Pixel_9_Pro_API35" })),
        "Started Pixel 9 Pro"
    );
    assert_eq!(named(started, json!({})), "Started a web page");
    let opened = "mcp__usta__open_app";
    for (target, name) in [
        ("com.apple.Preferences", "Settings"),
        ("com.android.settings", "Settings"),
        ("com.android.settings/.Settings", "Settings"),
        ("com.google.android.apps.maps", "Maps"),
        ("app.harbor.expenses", "Expenses"),
        ("com.example.animeshelf.debug", "Animeshelf"),
        ("https://usta.dev/", "usta.dev"),
        ("http://localhost:3000/cart", "localhost:3000/cart"),
    ] {
        assert_eq!(
            named(opened, json!({ "target": target })),
            format!("Opened {name}")
        );
    }
    assert_eq!(
        named("mcp__usta__device_key", json!({ "key": "back" })),
        "Pressed Back"
    );
    let up = json!({ "from_x": 540, "from_y": 1600, "to_x": 540, "to_y": 400 });
    assert_eq!(named("mcp__usta__device_swipe", up), "Swiped up");
    assert_eq!(
        named("mcp__usta__device_tap", json!({ "ref": "e220" })),
        "Tapped the screen"
    );
}

#[test]
fn what_was_typed_is_never_named() {
    let secret = "hunter2";
    for (tool, input) in [
        (
            "mcp__usta__device_type",
            json!({ "ref": "e4", "text": secret }),
        ),
        (
            "mcp__usta__device_steps",
            json!({ "steps": [{ "type": secret, "into": { "name": "Password" } }] }),
        ),
        (
            "mcp__usta__scenario_run",
            json!({ "name": "Sign in", "values": { "password": secret } }),
        ),
    ] {
        for tense in [Tense::Asked, Tense::Running, Tense::Done] {
            assert!(!deeds::retold(tool, tool, &input, tense).contains(secret));
        }
    }
}

#[test]
fn tools_of_other_servers_say_the_server_and_the_act() {
    for (tool, words) in [
        ("memory: memory_read", "Memory: read"),
        ("mcp__github__create_issue", "GitHub: create issue"),
        (
            "mcp__claude_ai_Google_Drive__search_files",
            "Google Drive: search files",
        ),
        (
            "mcp__plugin_figma_figma__get_screenshot",
            "Figma: get screenshot",
        ),
        (
            "mcp__346cb60d-b8b7-467e-9fb0-fafc052f181f__search_threads",
            "Connector: search threads",
        ),
        ("mcp__jira__getJiraIssue", "Jira: get jira issue"),
    ] {
        assert_eq!(deeds::say(tool, Tense::Done, None), words);
        assert_eq!(deeds::label(tool), words);
    }
    assert_eq!(deeds::say("Skill", Tense::Running, None), "Using a skill");
    assert_eq!(
        deeds::say("CronCreate", Tense::Done, None),
        "Used cron create"
    );
}

#[test]
fn a_step_kept_long_ago_is_told_without_its_ids() {
    for (action, detail, words) in [
        ("device_start", PHONE, "Started an iOS simulator"),
        ("device_start", "Pixel 9 Pro", "Started Pixel 9 Pro"),
        ("open_app", "com.apple.Preferences", "Opened Settings"),
        ("open_app", "Settings", "Opened Settings"),
        ("read_screen", "37 elements", "Read the screen"),
        ("steps", "3 of 3 steps", "Tapped through 3 of 3 steps"),
        ("key", "back", "Pressed Back"),
        ("tap", "e220", "Tapped the screen"),
        ("tap", "120, 400", "Tapped the screen"),
        ("tap", "Wait", "Tapped Wait"),
        ("swipe", "540, 1600 to 540, 400", "Swiped up"),
        ("swipe", "left", "Swiped left"),
        ("type", "password ••••", "Typed password ••••"),
        ("screenshot", "failure_capture", "Took a screenshot"),
        (
            "check_passed",
            "The total is right",
            "Checked The total is right",
        ),
        (
            "verify_finish",
            "3 passed, 0 failed",
            "Finished the check, 3 passed, 0 failed",
        ),
    ] {
        assert_eq!(deeds::told_step(action, detail), words);
    }
}

#[test]
fn a_list_of_steps_is_counted_in_the_tongue_of_the_person_and_stays_english_for_the_agent() {
    let played = "Harbor, 6 of 6 steps";
    assert_eq!(
        deeds::written_step("steps", played),
        "Tapped through Harbor, 6 of 6 steps"
    );
    let _here = ade_words::here(ade_words::Tongue::Russian);
    assert_eq!(
        deeds::told_step("steps", played),
        "Прошёл Harbor, 6 из 6 шагов"
    );
    assert_eq!(
        deeds::told_step("steps", "0 of 1 steps"),
        "Прошёл 0 из 1 шага"
    );
}

#[test]
fn the_first_group_of_the_real_run_speaks_like_a_person() {
    let mut turn = Turn::new();
    let done = ToolStatus::Completed;
    let memory = json!({ "path": ["/repos/2e00ef01dcc08c1f2434b9a2f3715c7e/flat.md"] });
    let events = [
        call(&mut turn, "memory: memory_list", json!({}), done),
        call(&mut turn, "memory: memory_read", memory, done),
        call(
            &mut turn,
            "ToolSearch",
            json!({ "query": "select:mcp__usta__device_tap" }),
            done,
        ),
        call(&mut turn, "usta: list_devices", json!({}), done),
        call(
            &mut turn,
            "usta: device_start",
            json!({ "device": PHONE }),
            done,
        ),
        step(&mut turn, "device_start", PHONE),
        call(
            &mut turn,
            "usta: device_start",
            json!({ "device": PIXEL }),
            done,
        ),
        step(&mut turn, "device_start", PIXEL),
        call(
            &mut turn,
            "usta: open_app",
            json!({ "target": "com.apple.Preferences" }),
            done,
        ),
        step(&mut turn, "open_app", "com.apple.Preferences"),
        call(
            &mut turn,
            "usta: open_app",
            json!({ "target": "com.android.settings" }),
            ToolStatus::Failed,
        ),
        said(
            &mut turn,
            "usta: device_steps",
            "Tapping through Settings on iPhone 17 Pro",
            json!({ "steps": [] }),
            ToolStatus::Running,
        ),
    ];
    for event in events {
        turn.push(event);
    }
    let rows = rows(&turn);
    assert_eq!(rows.len(), 1);
    let head = rows[0].label();
    assert_eq!(head.text, "Made 6 device actions, used Memory, 1 MCP error");
    assert_eq!(
        head.note.as_deref(),
        Some("Tapping through Settings on iPhone 17 Pro")
    );
    assert_eq!(rows[0].failures(), 1);
    for event in rows[0].events() {
        let label = ade_core::timeline::event_label(RowKind::Work, event);
        let shown = [Some(label.text), label.code, label.note]
            .into_iter()
            .flatten();
        for text in shown {
            assert!(!is_raw(&text), "{text}");
        }
    }
}

#[test]
fn a_group_of_device_calls_only_counts_them_once() {
    let mut turn = Turn::new();
    for reference in ["e1", "e2", "e3"] {
        let tapped = call(
            &mut turn,
            "usta: device_tap",
            json!({ "ref": reference }),
            ToolStatus::Completed,
        );
        turn.push(tapped);
        let told = step(&mut turn, "tap", "Wait");
        turn.push(told);
    }
    let found = rows(&turn);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind(), RowKind::Device);
    assert_eq!(found[0].label().text, "3 device actions");
    let steps: Vec<_> = turn.timeline.device_steps().collect();
    assert_eq!(steps.len(), 3, "the panel still hears every step");
}

#[test]
fn steps_nobody_called_for_stand_in_the_chat_themselves() {
    let mut turn = Turn::new();
    for (action, detail) in [("open_app", "app.harbor.expenses"), ("tap", "Sign in")] {
        let told = step(&mut turn, action, detail);
        turn.push(told);
    }
    let found = rows(&turn);
    assert_eq!(found[0].label().text, "2 device actions");
    let label = |at: usize| {
        let event = &found[0].events()[at];
        ade_core::timeline::event_label(RowKind::Device, event).text
    };
    assert_eq!(
        (label(0), label(1)),
        ("Opened Expenses".into(), "Tapped Sign in".into())
    );
    assert_eq!(turn.timeline.device_steps().count(), 2);
}

#[test]
fn a_call_of_a_subagent_is_told_in_its_block_and_not_twice() {
    let mut turn = Turn::new();
    let agent = ade_core::EventId::new();
    let tapped = call(
        &mut turn,
        "usta: device_tap",
        json!({ "ref": "e1" }),
        ToolStatus::Completed,
    );
    turn.push(by(agent, tapped));
    let told = step(&mut turn, "tap", "Sign in");
    turn.push(told);
    assert!(rows(&turn).is_empty(), "the chat repeats the subagent");
    assert_eq!(turn.timeline.device_steps().count(), 1);
}

#[test]
fn a_call_that_failed_is_not_told_as_done() {
    let mut turn = Turn::new();
    let failed = said(
        &mut turn,
        "usta: open_app",
        "Opening Settings on Pixel 9 Pro",
        json!({}),
        ToolStatus::Failed,
    );
    turn.push(failed);
    assert_eq!(rows(&turn)[0].label().text, "Open Settings on Pixel 9 Pro");
}

#[test]
fn many_servers_are_counted_and_two_are_named() {
    let mut turn = Turn::new();
    let mut used = |tools: &[&str]| {
        for tool in tools {
            let event = call(&mut turn, tool, json!({}), ToolStatus::Completed);
            turn.push(event);
        }
        rows(&turn)[0].label().text
    };
    assert_eq!(
        used(&["memory: memory_read", "memory: memory_list"]),
        "Used Memory 2 times"
    );
    assert_eq!(used(&["figma: whoami"]), "Used Memory and Figma");
    assert_eq!(used(&["jira: search"]), "Used 3 services");
    assert_eq!(used(&["Skill"]), "Used 3 services and 1 tool");
}
