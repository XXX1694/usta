use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{AgentStatus, BusEvent, Project};
use ade_lsp::{Mistake, Weight};
use ade_ui::editor::desk::How;
use ade_ui::editor::page::CodePage;
use gpui_kit::component::input::RopeExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, Keystroke, TestAppContext, VisualTestContext};

use super::{Frames, memory, steps};
use crate::support::{feed, frame, open, open_session, session, wait_until};

const KEY_BUDGET: Duration = Duration::from_millis(8);
const KEYS: usize = 120;
const MISTAKES: usize = 1_000;
const TABS: usize = 20;
const TALK: usize = 600;
const HAS_MARKS: usize = 30_000;
const ITEM: &str = "pub fn total_of_trip(items: &[Item], rate: Money) -> Money {\n    let mut sum = Money::zero();\n    for item in items {\n        // the price is for one\n        sum += item.price * item.count;\n    }\n    let label = format!(\"sum {sum}\");\n    tracing::debug!(%label);\n    sum * rate\n}\n";

fn git(root: &Path, args: &[&str]) {
    let mut git = Command::new("git");
    let who = ["-c", "user.name=perf", "-c", "user.email=perf@usta.dev"];
    let told = git.current_dir(root).args(who).args(args).output();
    let told = told.unwrap();
    assert!(told.status.success(), "git {args:?}");
}

fn a_project(root: &Path, lines: usize) {
    fs::create_dir_all(root.join("src")).unwrap();
    let text = ITEM.repeat(lines / ITEM.lines().count());
    fs::write(root.join("src/total.rs"), &text).unwrap();
    for tab in 0..TABS {
        fs::write(root.join(format!("src/part_{tab}.rs")), ITEM).unwrap();
    }
    git(root, &["init", "--quiet"]);
    git(root, &["add", "."]);
    git(root, &["commit", "--quiet", "--message", "shop"]);
    let every_fifth = text.split(ITEM).count() / 5;
    let changed = text.replacen("Money::zero()", "Money::none()", every_fifth);
    fs::write(root.join("src/total.rs"), changed).unwrap();
}

fn has_its_mistakes(page: &Entity<CodePage>, cx: &mut VisualTestContext) {
    let front = page.read_with(cx, |page, _| page.front().cloned()).unwrap();
    front.update(cx, |document, cx| {
        let text: Arc<str> = document.field().unwrap().read(cx).text().to_string().into();
        let found = text.match_indices("item.price").take(MISTAKES);
        let mistakes = found.map(|(at, word)| Mistake {
            place: at..at + word.len(),
            weight: Weight::Error,
            words: "no field `price`".to_owned(),
            source: None,
            code: None,
        });
        let mistakes = mistakes.collect();
        document.has_mistakes(Arc::clone(&text), mistakes, cx);
    });
}

fn stands_in_the_middle(page: &Entity<CodePage>, lines: usize, cx: &mut VisualTestContext) {
    let front = page.read_with(cx, |page, _| page.front().cloned()).unwrap();
    let field = front
        .read_with(cx, |front, _| front.field().cloned())
        .unwrap();
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            let middle = field.text().line_start_offset(lines / 2);
            field.set_selected_range(middle..middle, cx);
            field.focus(window, cx);
        });
    });
    frame(cx);
}

fn types(
    [name, by_itself]: [&'static str; 2],
    keys: &[&'static str],
    cx: &mut VisualTestContext,
) -> Duration {
    let (mut frames, mut alone) = (Frames::new(name), Frames::new(by_itself));
    for key in 0..KEYS {
        let key = Keystroke::parse(keys[key % keys.len()]).unwrap();
        let started = Instant::now();
        cx.update(|window, cx| window.dispatch_keystroke(key, cx));
        alone.took.push(started.elapsed());
        cx.update(|window, cx| window.render_frame(cx));
        frames.took.push(started.elapsed());
        cx.run_until_parked();
    }
    frames.report();
    alone.report()
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_key_on_the_whole_page_is_drawn_within_its_budget(cx: &mut TestAppContext) {
    let room = tempfile::tempdir().unwrap();
    let root = room.path().canonicalize().unwrap().join("shop");
    for lines in [10_000, 100_000] {
        a_project(&root.join(lines.to_string()), lines);
    }
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let project = Project::new("shop", root.clone());
    let session = session(&project, "Basket", AgentStatus::Working);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(project)),
            BusEvent::Session(Arc::new(session.clone())),
        ],
    );
    open_session(&shell, cx, session.id);
    feed(&shell, cx, steps(&session, 0, TALK));
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    let home = room.path().join("data");
    cx.update(|window, cx| {
        page.update(cx, |page, cx| page.keeps_at(&home, window, cx));
    });
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    for lines in [10_000, 100_000] {
        let root = root.join(lines.to_string());
        for tab in 0..TABS {
            let path = root.join(format!("src/part_{tab}.rs"));
            cx.update(|window, cx| {
                page.update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
            });
        }
        let began = Instant::now();
        let path = root.join("src/total.rs");
        cockpit.update(cx, |cockpit, cx| cockpit.open_at(path.clone(), None, cx));
        wait_until(cx, "the long file with its marks", |cx| {
            page.read_with(cx, |page, cx| {
                let front = page.front().map(|front| front.read(cx));
                front.is_some_and(|front| {
                    let has_marks = front.git_changes().len() > lines / 60;
                    let is_read = front.field().is_some();
                    front.path() == path && is_read && (has_marks || lines > HAS_MARKS)
                })
            })
        });
        println!(
            "PERF a page of {lines} lines opened in {:?}",
            began.elapsed()
        );
        has_its_mistakes(&page, cx);
        stands_in_the_middle(&page, lines, cx);
        memory("a_whole_page");
        for (names, keys) in [
            (
                ["page_letters", "page_letters_by_itself"],
                &["l", "e", "t", "x"][..],
            ),
            (["page_enter", "page_enter_by_itself"], &["enter"]),
            (
                ["page_brackets", "page_brackets_by_itself"],
                &["(", "[", "{", "a"],
            ),
            (["page_walks_down", "page_walks_down_by_itself"], &["down"]),
            (
                ["page_leafs", "page_leafs_by_itself"],
                &["pagedown", "pagedown", "pageup"],
            ),
        ] {
            let (name, took) = (names[1], types(names, keys, cx));
            let is_measured = !cfg!(debug_assertions) && lines == 10_000;
            assert!(
                !is_measured || took < KEY_BUDGET,
                "{name}: 95% of keys must be drawn within {KEY_BUDGET:?}, took {took:?}"
            );
        }
    }
}
