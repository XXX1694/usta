use std::sync::Arc;

use crate::support::keys::onto_the_search_row;
use crate::support::{self, cockpit, feed, frame, open, project, session, wait_until, world};
use ade_core::{
    AgentKind, AgentStatus, BusEvent, Effort, ModelChoice, PermissionMode, Prefs, SessionId,
};
use ade_ui::cockpit::{CenterView, Choices, Cockpit, PanelTab};
use ade_ui::prefs::{self, Loaded};
use ade_ui::{Shell, command_palette, ids, shortcuts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Focusable as _, TestAppContext, VisualTestContext, px, size};
use tempfile::TempDir;

fn with_keys(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<Cockpit> {
    let shell = shell.clone();
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    cockpit(&shell, cx)
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.update(|window, cx| window.press(keys, cx));
    frame(cx);
}

fn shown(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> (CenterView, Option<SessionId>) {
    cockpit.read_with(cx, |cockpit, _| (cockpit.view(), cockpit.shown_session()))
}

#[gpui_kit::test]
fn the_palette_goes_to_a_session_by_its_name(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, ready, events) = world();
    feed(&shell, cx, events);
    let cockpit = with_keys(&shell, cx);

    press(cx, "cmd-k");
    cx.update(|window, cx| {
        assert!(window.has_active_dialog(cx));
        assert!(window.try_find(ids::PALETTE).is_some());
        window.input("currency", cx);
    });
    frame(cx);
    press(cx, "enter");

    assert_eq!(shown(&cockpit, cx), (CenterView::Session, Some(ready.id)));
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn the_palette_runs_a_command_and_escape_leaves_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    let cockpit = with_keys(&shell, cx);

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("settings", cx));
    frame(cx);
    press(cx, "enter");
    assert_eq!(shown(&cockpit, cx).0, CenterView::Settings);
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));

    press(cx, "cmd-k");
    press(cx, "cmd-k");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    press(cx, "escape");
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
    assert_eq!(shown(&cockpit, cx).0, CenterView::Settings);
}

#[gpui_kit::test]
fn the_palette_lists_sessions_projects_and_every_command(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    let empty: Vec<&str> = cockpit.read_with(cx, |cockpit, cx| {
        command_palette::sections(cockpit, cx)
            .iter()
            .map(|section| section.title)
            .collect()
    });
    assert_eq!(empty, ["Commands"]);

    let (_, running, ready, events) = world();
    feed(&shell, cx, events);
    cockpit.read_with(cx, |cockpit, cx| {
        let sections = command_palette::sections(cockpit, cx);
        let titles: Vec<&str> = sections.iter().map(|section| section.title).collect();
        assert_eq!(titles, ["Sessions", "Projects", "Commands"]);
        let sessions: Vec<&str> = sections[0].rows.iter().map(|row| &*row.label).collect();
        assert_eq!(sessions, [&*running.title, &*ready.title]);
        assert_eq!(sections[0].rows[0].keywords, ["harbor_app"]);
        assert_eq!(&*sections[1].rows[0].label, "harbor_app");
        assert!(
            sections[1].rows[0]
                .keywords
                .iter()
                .any(|word| word == "project")
        );
        let commands = shortcuts::commands().into_iter();
        let commands = commands.filter(|command| !command.needs_a_file());
        let commands = commands.filter(|command| !command.needs_a_linked_phone());
        let pages = ["Connections"].len();
        assert_eq!(sections[2].rows.len(), commands.count() + pages);
    });
}

#[gpui_kit::test]
fn the_palette_offers_the_sessions_that_wait_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let working = session(&harbor, "Export to CSV", AgentStatus::Working);
    let failed = session(&harbor, "Fix the login", AgentStatus::GateFailed);
    let asking = session(&harbor, "Rename the invoice", AgentStatus::NeedsYou);
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend(
        [&working, &failed, &asking].map(|session| BusEvent::Session(Arc::new(session.clone()))),
    );
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    cockpit.read_with(cx, |cockpit, cx| {
        let sections = command_palette::sections(cockpit, cx);
        let sessions: Vec<&str> = sections[0].rows.iter().map(|row| &*row.label).collect();
        assert_eq!(sessions, [&*failed.title, &*asking.title, &*working.title]);
    });
}

#[gpui_kit::test]
fn keys_step_through_the_sessions_in_the_order_of_the_strip(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let ledger = project("ledger_web");
    let idle = session(&harbor, "Tidy the theme", AgentStatus::Idle);
    let working = session(&ledger, "Export to CSV", AgentStatus::Working);
    let asking = session(&ledger, "Rename the invoice", AgentStatus::NeedsYou);
    let failed = session(&harbor, "Fix the login", AgentStatus::GateFailed);
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Project(Arc::new(ledger)),
    ];
    events.extend(
        [&idle, &working, &asking, &failed]
            .map(|session| BusEvent::Session(Arc::new(session.clone()))),
    );
    feed(&shell, cx, events);
    let cockpit = with_keys(&shell, cx);
    let listed = cockpit.read_with(cx, |cockpit, _| cockpit.listed_sessions());
    assert_eq!(listed.len(), 4);
    assert_eq!(
        listed,
        [failed.id, asking.id, working.id, idle.id],
        "who needs me leads the strip, then who works, in the order of their projects"
    );

    press(cx, "ctrl-tab");
    assert_eq!(shown(&cockpit, cx), (CenterView::Session, Some(listed[0])));
    press(cx, "ctrl-tab");
    assert_eq!(shown(&cockpit, cx).1, Some(listed[1]));
    press(cx, "ctrl-shift-tab");
    press(cx, "ctrl-shift-tab");
    assert_eq!(
        shown(&cockpit, cx).1,
        Some(listed[3]),
        "stepping wraps around"
    );
    press(cx, "ctrl-tab");
    assert_eq!(shown(&cockpit, cx).1, Some(listed[0]));

    let waiting: Vec<SessionId> = listed
        .iter()
        .copied()
        .filter(|id| *id == asking.id || *id == failed.id)
        .collect();
    assert_eq!(shown(&cockpit, cx).1, Some(waiting[0]));
    press(cx, "cmd-shift-a");
    assert_eq!(shown(&cockpit, cx).1, Some(waiting[1]));
    press(cx, "cmd-shift-a");
    assert_eq!(shown(&cockpit, cx).1, Some(waiting[0]));
    press(cx, "cmd-shift-a");
    let over = shown(&cockpit, cx).1;
    assert_eq!(over, Some(waiting[0]), "back where it began");
    press(cx, "cmd-shift-a");
    let anew = shown(&cockpit, cx).1;
    assert_eq!(anew, Some(waiting[1]), "and the next one begins anew");

    press(cx, "cmd-shift-h");
    assert_eq!(shown(&cockpit, cx), (CenterView::Home, None));
    press(cx, "ctrl-shift-tab");
    assert_eq!(shown(&cockpit, cx).1, Some(listed[3]));
}

#[gpui_kit::test]
fn keys_reach_the_panel_the_composer_and_the_settings(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    let cockpit = with_keys(&shell, cx);
    support::open_session(&shell, cx, running.id);
    let panel = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            (cockpit.panel_tab(), cockpit.panel_collapsed())
        })
    };

    press(cx, "cmd-shift-v");
    assert_eq!(panel(cx), (PanelTab::Preview, false));
    press(cx, "cmd-j");
    assert_eq!(panel(cx), (PanelTab::Preview, true));
    press(cx, "cmd-shift-g");
    assert_eq!(panel(cx), (PanelTab::Changes, false));

    let composer = shell.read_with(cx, |shell, cx| shell.session().read(cx).composer().clone());
    let focused = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| composer.focus_handle(cx).is_focused(window))
    };
    onto_the_search_row(cx);
    assert!(!focused(cx));
    press(cx, "cmd-l");
    assert!(focused(cx));
    cx.update(|window, cx| window.input("ship it", cx));
    frame(cx);
    assert_eq!(
        composer.read_with(cx, |composer, _| composer.value()),
        "ship it"
    );

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("write a message", cx));
    frame(cx);
    press(cx, "enter");
    assert!(focused(cx), "the composer has the focus after the palette");

    press(cx, "cmd-,");
    assert_eq!(shown(&cockpit, cx), (CenterView::Settings, None));
    cx.update(|window, _| assert!(window.try_find(ids::SETTINGS).is_some()));
    press(cx, "cmd-l");
    assert_eq!(shown(&cockpit, cx).0, CenterView::Settings);
}

#[gpui_kit::test]
fn the_guard_is_turned_off_and_on_again_in_settings(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = with_keys(&shell, cx);
    press(cx, "cmd-,");
    assert_eq!(shown(&cockpit, cx).0, CenterView::Settings);
    for asks in [false, true] {
        cx.update(|window, cx| window.click(ids::SETTINGS_ASKS_BEFORE_FINAL, cx));
        frame(cx);
        let kept = cx.update(|_, cx| prefs::current(cx).asks_before_final);
        assert_eq!(kept, asks);
    }
}

#[gpui_kit::test]
fn settings_change_at_once_and_are_kept_in_their_file(cx: &mut TestAppContext) {
    let home = TempDir::new().unwrap();
    let file = home.path().join("settings.json");
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file.clone())), cx));
    let cockpit = with_keys(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(2600.)));
    assert_eq!(cx.update(|_, cx| prefs::current(cx)), Prefs::default());

    press(cx, "cmd-,");
    assert_eq!(shown(&cockpit, cx).0, CenterView::Settings);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::fault(ids::SETTINGS_FAULT)).is_none());
        window.click(ids::SETTINGS_DEVICE_TOOLS, cx);
    });
    frame(cx);
    cx.update(|window, cx| window.click(ids::SETTINGS_OPTION_META, cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::SETTINGS_FONT_LARGER, cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::SETTINGS_FONT_LARGER, cx));
    frame(cx);

    let wanted = Prefs {
        allow_device_tools: true,
        option_as_meta: false,
        terminal_font_size: 14.,
        ..Prefs::default()
    };
    assert_eq!(cx.update(|_, cx| prefs::current(cx)), wanted);
    cx.update(|window, _| assert!(window.find(ids::SETTINGS_FONT_SIZE).visible()));
    assert!(!file.exists(), "saving waits for the changes to settle");
    cx.executor().advance_clock(prefs::SAVE_DELAY);
    wait_until(cx, "the settings file", |_| {
        Prefs::load(&file).is_ok_and(|kept| kept == wanted)
    });

    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.terminal_font_size = 64.));
    assert_eq!(
        cx.update(|_, cx| prefs::current(cx)).terminal_font_size,
        20.
    );
    frame(cx);
    cx.update(|window, cx| window.click(ids::SETTINGS_FONT_LARGER, cx));
    frame(cx);
    assert_eq!(
        cx.update(|_, cx| prefs::current(cx)).terminal_font_size,
        20.
    );
}

#[gpui_kit::test]
fn a_settings_file_that_cannot_be_read_is_said_and_left_alone(cx: &mut TestAppContext) {
    let home = TempDir::new().unwrap();
    let file = home.path().join("settings.json");
    std::fs::write(&file, "{ not json").unwrap();
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file.clone())), cx));
    let cockpit = with_keys(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(3_000.)));

    press(cx, "cmd-,");
    assert_eq!(shown(&cockpit, cx).0, CenterView::Settings);
    cx.update(|window, cx| {
        assert!(window.find(ids::fault(ids::SETTINGS_FAULT)).visible());
        let fault = prefs::fault(cx).unwrap();
        assert_eq!(fault.headline(), "Your Usta settings have a mistake");
        assert!(fault.advice().contains("Line 1"), "{}", fault.advice());
        let details = fault.details().unwrap_or_default();
        assert!(details.contains("is not valid"), "{details}");
        window.click(ids::SETTINGS_SYSTEM_NOTES, cx);
    });
    frame(cx);

    assert!(!cx.update(|_, cx| prefs::current(cx)).system_notifications);
    cx.executor()
        .advance_clock(prefs::SAVE_DELAY + prefs::SAVE_DELAY);
    frame(cx);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "{ not json");
}

#[gpui_kit::test]
fn a_setting_changed_just_before_quitting_is_kept(cx: &mut TestAppContext) {
    let home = TempDir::new().unwrap();
    let file = home.path().join("settings.json");
    cx.executor().allow_parking();
    cx.update(|cx| prefs::install(Loaded::read(Some(file.clone())), cx));
    cx.update(|cx| prefs::change(cx, |prefs| prefs.default_mode = PermissionMode::Plan));
    cx.update(|cx| prefs::change(cx, |prefs| prefs.terminal_font_size = 15.));
    assert!(!file.exists(), "saving waits for the changes to settle");

    cx.quit();

    let kept = Prefs::load(&file).unwrap();
    assert_eq!(kept.default_mode, PermissionMode::Plan);
    assert_eq!(kept.terminal_font_size, 15.);
    let left: Vec<_> = std::fs::read_dir(home.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left, vec![std::ffi::OsString::from("settings.json")]);
}

#[gpui_kit::test]
fn a_new_session_starts_with_what_was_chosen_in_settings(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (harbor, _, _, events) = world();
    feed(&shell, cx, events);
    let cockpit = with_keys(&shell, cx);
    press(cx, "cmd-,");
    cx.update(|window, cx| {
        assert!(window.find(ids::SETTINGS_MODEL).visible());
        assert!(window.find(ids::SETTINGS_EFFORT).visible());
        window.click(ids::SETTINGS_ORCHESTRATOR, cx);
        prefs::change(cx, |prefs| {
            prefs.default_mode = PermissionMode::Plan;
            prefs.default_model = ModelChoice::Sonnet;
            prefs.default_effort = Effort::Max;
        });
    });

    let form = cx.update(|window, cx| {
        cx.new(|cx| {
            ade_ui::new_session::NewSessionForm::new(cockpit.clone(), Some(harbor.id), window, cx)
        })
    });
    assert_eq!(
        form.read_with(cx, |form, _| form.choices()),
        Choices {
            agent: AgentKind::Claude,
            guest: None,
            mode: PermissionMode::Plan,
            model: ModelChoice::Sonnet,
            effort: Effort::Max,
            orchestrates: false,
            team_by_size: false,
        }
    );
}
