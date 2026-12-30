use std::sync::Arc;

use crate::support::{cockpit, feed, frame, open_on, project, session};
use ade_core::{AgentStatus, BusEvent, EventBus, LAYOUT_FILE, Layout};
use ade_ui::cockpit::PanelTab;
use ade_ui::{Launch, layout_memory, prefs};
use gpui_kit::TestAppContext;

fn launch(arguments: &[&str]) -> Launch {
    Launch::from_args(arguments.iter().map(|argument| (*argument).to_owned())).unwrap()
}

#[test]
fn only_a_real_run_has_a_layout_file_and_it_sits_beside_the_settings() {
    let real = launch(&["--data", "/tmp/usta-home/usta.db"]);
    let beside = real.prefs_file().unwrap().with_file_name(LAYOUT_FILE);
    assert_eq!(real.layout_file(), Some(beside));
    for flag in ["--demo", "--gallery", "--smoke"] {
        let other = launch(&[flag, "--data", "/tmp/usta-home/usta.db"]);
        assert_eq!(other.layout_file(), None, "{flag}");
    }
}

#[gpui_kit::test]
fn pins_are_written_after_a_pause(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join(LAYOUT_FILE);
    let kept_file = file.clone();
    cx.update(|cx| layout_memory::install(Some(kept_file), Layout::default(), cx));
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    let harbor = project("harbor_app");
    let running = session(&harbor, "Biometric unlock", AgentStatus::Working);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(running.clone())),
        ],
    );
    let view = cockpit(&shell, cx);
    view.update(cx, |view, cx| {
        view.toggle_pin(running.id, cx);
    });
    frame(cx);

    assert!(
        !file.exists(),
        "nothing is written while changes keep coming"
    );
    cx.executor().advance_clock(prefs::SAVE_DELAY * 2);
    cx.run_until_parked();

    let written = Layout::load(&file);
    assert_eq!(written.pinned, [running.id]);
}

#[gpui_kit::test]
fn a_new_window_takes_up_what_the_last_one_left(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let running = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let left = Layout {
        panel_width: Some(9_000.),
        panel_hidden: true,
        pinned: vec![running.id],
        folded: vec!["active".to_owned()],
        ..Layout::default()
    };
    cx.update(|cx| layout_memory::install(None, left.clone(), cx));
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(running.clone())),
        ],
    );

    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert!(!view.projects_open(), "the projects come only when called");
        assert!(view.panel_collapsed());
        assert_eq!(view.pinned(), [running.id]);
        assert_eq!(f32::from(view.fit_widths().panel), 760.);
    });
    let sidebar = shell.read_with(cx, |shell, _| shell.sidebar().clone());
    assert_eq!(
        sidebar.read_with(cx, |sidebar, _| sidebar.folded()),
        ["working"],
        "the one group of before is the working one now"
    );
}

#[gpui_kit::test]
fn the_commits_tab_is_kept_across_a_restart(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let running = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let left = Layout {
        panel_hidden: false,
        panel_tab: Some("commits".to_owned()),
        pinned: vec![running.id],
        ..Layout::default()
    };
    cx.update(|cx| layout_memory::install(None, left, cx));
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(running.clone())),
        ],
    );
    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.panel_tab(), PanelTab::Commits);
        assert!(!view.panel_collapsed());
    });
}

#[gpui_kit::test]
fn the_commits_tab_is_written_after_a_pause(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join(LAYOUT_FILE);
    let kept_file = file.clone();
    cx.update(|cx| layout_memory::install(Some(kept_file), Layout::default(), cx));
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    let harbor = project("harbor_app");
    let running = session(&harbor, "Biometric unlock", AgentStatus::Working);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(running.clone())),
        ],
    );
    let view = cockpit(&shell, cx);
    view.update(cx, |view, cx| {
        view.show_panel(PanelTab::Commits, cx);
    });
    frame(cx);
    cx.executor().advance_clock(prefs::SAVE_DELAY * 2);
    cx.run_until_parked();
    let written = Layout::load(&file);
    assert_eq!(written.panel_tab.as_deref(), Some("commits"));
}

#[test]
fn files_and_commits_are_named_for_keeping() {
    assert_eq!(PanelTab::Files.kept().as_deref(), Some("files"));
    assert_eq!(PanelTab::from_kept("files"), Some(PanelTab::Files));
    assert_eq!(PanelTab::Commits.kept().as_deref(), Some("commits"));
    assert_eq!(PanelTab::from_kept("commits"), Some(PanelTab::Commits));
}

