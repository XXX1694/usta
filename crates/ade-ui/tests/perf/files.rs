use std::fs::{self, File};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Project};
use ade_ui::{command_palette, ids};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px};

use super::{Frames, memory};
use crate::support::{feed, frame, open, open_session, session, wait_until};

const FILES: usize = 50_000;
const FRAME: Duration = Duration::from_millis(8);
const FOUND: Duration = Duration::from_millis(50);
const STEPS: usize = 200;
const FOLDS: usize = 40;

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn fifty_thousand_files_scroll_and_filter_within_a_frame(cx: &mut TestAppContext) {
    let room = tempfile::tempdir().unwrap();
    let root = room.path().canonicalize().unwrap().join("shop");
    for at in 0..FILES {
        let folder = root.join("lib").join(format!("part_{}", at / 25_000));
        if at % 25_000 == 0 {
            fs::create_dir_all(&folder).unwrap();
        }
        File::create(folder.join(format!("file_{at}.dart"))).unwrap();
    }
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let project = Project::new("shop", root.clone());
    let session = session(&project, "Basket", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, session.id);
    let (cockpit, trees) = shell.read_with(cx, |shell, _| {
        (shell.cockpit().clone(), shell.trees().clone())
    });
    cx.update(|window, cx| {
        trees.show(ade_ui::cockpit::PanelTab::Files, &cockpit, window, cx);
    });
    frame(cx);
    let files = trees.files().clone();
    let has_rows = |least: usize, cx: &mut VisualTestContext| {
        wait_until(cx, "the folder to be read", |cx| {
            files.read_with(cx, |files, _| files.rows().len() > least)
        });
    };
    has_rows(0, cx);
    for (folder, least) in [("lib", 1), ("lib/part_0", FILES / 2), ("lib/part_1", FILES)] {
        files.update(cx, |files, cx| files.toggles(&root.join(folder), cx));
        has_rows(least, cx);
    }
    memory("fifty_thousand_files");
    let mut unfolded = Frames::new("files_a_folder_is_shut_and_opened");
    for _ in 0..FOLDS {
        unfolded.frame(cx, |cx| {
            files.update(cx, |files, cx| files.toggles(&root.join("lib/part_1"), cx));
        });
    }
    let unfolded = unfolded.report();
    let place = cx.update(|window, _| window.find(ids::FILES).bounds().center());
    let mut frames = Frames::new("files_scroll");
    for step in 0..STEPS {
        frames.frame(cx, |cx| {
            let by = if step % 2 == 0 { -900. } else { 450. };
            cx.simulate_event(ScrollEvent {
                position: place,
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..ScrollEvent::default()
            });
        });
    }
    let scrolled = frames.report();
    let mut frames = Frames::new("files_filter");
    for letter in ["f", "i", "l", "e", "_", "4", "9"] {
        frames.frame(cx, |cx| {
            files.update(cx, |files, cx| files.types(letter, cx));
        });
    }
    frames.report();
    cx.update(|window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        command_palette::open(&cockpit, window, cx);
    });
    frame(cx);
    let mut frames = Frames::new("palette_letters");
    for letter in "file_49999 part_1 dart 12345".chars() {
        frames.frame(cx, |cx| cx.simulate_input(&letter.to_string()));
    }
    let found = frames.report();
    assert!(
        cfg!(debug_assertions) || unfolded < FRAME,
        "a folder must open within {FRAME:?}, took {unfolded:?}"
    );
    assert!(
        cfg!(debug_assertions) || found < FOUND,
        "the rows must be there within {FOUND:?} of a letter, took {found:?}"
    );
    assert!(
        cfg!(debug_assertions) || scrolled < FRAME,
        "95% of frames must be built within {FRAME:?}, took {scrolled:?}"
    );
}
