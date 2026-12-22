#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    AgentStatus, BusEvent, BusRecv, Project, Surface, TaskSession, TraceKind, TracePayload,
};
use ade_ui::cockpit::PanelTab;
use ade_ui::terminal::TerminalViewEvent;
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    ElementId, Entity, Modifiers, ScrollDelta, TestAppContext, VisualTestContext, point, px,
};

use support::pointer::bounds;
use support::review::{Desk, FILE, desk};
use support::wakeups::{nudge, pass};
use support::{agent, open, trace};

const MORE: &str = "src/more.txt";

const SETTLED: usize = 90;
const A_BLINK: Duration = Duration::from_millis(600);
const OPENED: usize = 40;

fn everything(cx: &mut VisualTestContext) -> BTreeSet<String> {
    cx.update(|window, _| {
        let elements = window.elements();
        elements.iter().map(|it| format!("{it:?}")).collect()
    })
}

fn is_as_fresh_as_a_full_redraw(after: &str, cx: &mut VisualTestContext) {
    for _ in 0..OPENED {
        nudge(cx);
        cx.run_until_parked();
    }
    let kept = everything(cx);
    cx.update(|window, cx| window.render_frame(cx));
    let drawn = everything(cx);
    let stale: Vec<_> = kept.symmetric_difference(&drawn).collect();
    assert!(stale.is_empty(), "stale after {after}: {stale:#?}");
}

fn draws_the_diff(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| {
        let drawn = texts(window);
        drawn
            .iter()
            .any(|text| text.path().contains(&ids::PANEL_BODY.into()))
    })
}

fn at_rest(cx: &mut TestAppContext) -> (Entity<Shell>, Desk, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    pass(SETTLED, cx);
    (shell, desk, cx)
}

fn tick_of_the_chat(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    let chat = shell.read_with(cx, |shell, _| shell.session().clone());
    chat.update(cx, |_, cx| cx.notify());
}

fn draws_the_diff_within(time: Duration, cx: &mut VisualTestContext) -> bool {
    cx.executor().advance_clock(time);
    let mut drawn = draws_the_diff(cx);
    while cx.executor().tick() {
        drawn |= draws_the_diff(cx);
    }
    drawn
}

fn unseen(
    cx: &mut VisualTestContext,
    what: &str,
    mut done: impl FnMut(&mut VisualTestContext) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done(cx) {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(5));
        nudge(cx);
        cx.run_until_parked();
    }
}

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    bounds(cx, id).is_some()
}

fn show(desk: &Desk, tab: PanelTab, cx: &mut VisualTestContext) {
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(tab, cx));
}

fn tell(desk: &Desk, event: BusEvent, cx: &mut VisualTestContext) {
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(vec![BusRecv::Event(event)], cx);
    });
    cx.run_until_parked();
}

#[gpui_kit::test]
fn an_agent_at_work_leaves_an_open_diff_alone(cx: &mut TestAppContext) {
    let (shell, desk, cx) = at_rest(cx);
    assert!(draws_the_diff(cx), "a full redraw draws it");
    agent::status(&shell, desk.session, AgentStatus::Working, cx);
    tick_of_the_chat(&shell, cx);
    assert!(!draws_the_diff(cx), "a tick of the chat draws the diff");

    show(&desk, PanelTab::Terminal, cx);
    assert!(!draws_the_diff(cx));
    show(&desk, PanelTab::Changes, cx);
    assert!(draws_the_diff(cx));
}

#[gpui_kit::test]
fn a_new_title_of_a_terminal_leaves_an_open_diff_alone(cx: &mut TestAppContext) {
    let (shell, desk, cx) = at_rest(cx);
    let terminal = desk.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.active(desk.session).unwrap().view.clone()
    });
    tick_of_the_chat(&shell, cx);
    assert!(!draws_the_diff(cx));
    terminal.update(cx, |_, cx| cx.emit(TerminalViewEvent::TitleChanged));
    assert!(!draws_the_diff(cx), "nobody reads the title");
}

#[gpui_kit::test]
fn what_git_tells_reaches_a_kept_diff(cx: &mut TestAppContext) {
    let (shell, desk, cx) = at_rest(cx);
    tick_of_the_chat(&shell, cx);
    desk.repo.write(MORE, "one more file\n");
    unseen(cx, "the new file", |cx| {
        let view = desk.view(cx).unwrap();
        view.files.iter().any(|file| file.path == MORE)
    });
    assert!(shows(cx, ids::changed_file_name(MORE)));
    is_as_fresh_as_a_full_redraw("a new file", cx);

    fs::remove_file(desk.repo.root.join(MORE)).unwrap();
    unseen(cx, "the file to go", |cx| {
        let view = desk.view(cx).unwrap();
        view.files.iter().all(|file| file.path != MORE)
    });
    assert!(!shows(cx, ids::changed_file_name(MORE)));
    is_as_fresh_as_a_full_redraw("a file that went", cx);
}

#[gpui_kit::test]
fn checks_and_shells_arrive_in_the_other_tabs(cx: &mut TestAppContext) {
    let (shell, desk, cx) = at_rest(cx);
    tick_of_the_chat(&shell, cx);
    let web = desk.cockpit.read_with(cx, |cockpit, _| {
        let project = Project::clone(cockpit.state().project(desk.project).unwrap());
        project.with_surfaces([Surface::Web])
    });
    tell(&desk, BusEvent::Project(Arc::new(web)), cx);
    show(&desk, PanelTab::Preview, cx);
    is_as_fresh_as_a_full_redraw("a look at Preview", cx);
    let session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    for (action, detail) in [("verify_begin", "checkout"), ("check_passed", "two items")] {
        let step = trace(&session, TraceKind::DeviceAction, action)
            .with_payload(TracePayload::Device {
                platform: "web".to_owned(),
                action: action.to_owned(),
                detail: detail.to_owned(),
                capture: None,
            })
            .finished();
        tell(&desk, BusEvent::Trace(Arc::new(step)), cx);
        assert!(shows(cx, ids::QA_CARD));
        is_as_fresh_as_a_full_redraw(action, cx);
    }
    show(&desk, PanelTab::Terminal, cx);
    is_as_fresh_as_a_full_redraw("a look at the terminal", cx);
    show(&desk, PanelTab::Changes, cx);
    is_as_fresh_as_a_full_redraw("the way back", cx);
}

#[gpui_kit::test]
fn the_caret_of_the_commit_message_blinks(cx: &mut TestAppContext) {
    let (shell, _, cx) = at_rest(cx);
    let message = bounds(cx, ids::CHANGES_MESSAGE).unwrap().center();
    cx.simulate_click(message, Modifiers::default());
    cx.run_until_parked();
    tick_of_the_chat(&shell, cx);
    assert!(!draws_the_diff(cx));
    assert!(draws_the_diff_within(A_BLINK, cx));
}

#[gpui_kit::test]
fn nothing_in_a_kept_diff_goes_stale(cx: &mut TestAppContext) {
    let (shell, desk, cx) = at_rest(cx);
    is_as_fresh_as_a_full_redraw("the first look", cx);

    let message = bounds(cx, ids::CHANGES_MESSAGE).unwrap().center();
    cx.simulate_click(message, Modifiers::default());
    is_as_fresh_as_a_full_redraw("a click into the message", cx);
    for letter in ["a", "b", "c"] {
        cx.simulate_input(letter);
        is_as_fresh_as_a_full_redraw(letter, cx);
    }
    tick_of_the_chat(&shell, cx);
    cx.simulate_input("d");
    is_as_fresh_as_a_full_redraw("a letter after a tick of the chat", cx);

    let view = desk.view(cx).unwrap();
    let hunk = &view.files[0].hunks[1];
    let line = bounds(cx, ids::diff_line(FILE, hunk.old_start, 0)).unwrap();
    cx.simulate_mouse_move(line.center(), None, Modifiers::default());
    is_as_fresh_as_a_full_redraw("a pointer over a line", cx);
    cx.simulate_click(line.center(), Modifiers::default());
    is_as_fresh_as_a_full_redraw("an open comment", cx);
    cx.simulate_input("why");
    is_as_fresh_as_a_full_redraw("a comment", cx);
    cx.update(|window, cx| {
        let down = ScrollDelta::Pixels(point(px(0.), px(-60.)));
        window.scroll(ids::CHANGES_SCROLL, down, cx);
    });
    is_as_fresh_as_a_full_redraw("a scroll", cx);
}
