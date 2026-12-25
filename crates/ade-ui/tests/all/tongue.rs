use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{ProjectId, SessionId, TextSize};
use ade_ui::closed::as_in_a_release;
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use ade_ui::prefs::{self, Loaded};
use ade_ui::{Shell, tongue};
use ade_words::{Entry, Tongue};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, VisualTestContext, px, size};

use crate::own_process::ran_in_its_own_process;
use crate::support::heard::Heard;
use crate::support::{cockpit, feed, frame, open, open_session, world};

#[test]
fn the_tongue_changes_in_an_open_window() {
    if ran_in_its_own_process() {
        return;
    }
    let heard = Arc::new(Heard::default());
    let mut cx = heard.context();
    let (shell, cx) = open(&mut cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let told = heard.told();
    for word in [
        "Settings",
        "New sessions",
        "Orchestrator",
        "Reduce motion",
        "Font size",
    ] {
        assert!(told.iter().any(|line| line == word), "{word}: {told:#?}");
    }

    cx.update(|_, cx| tongue::speak(Tongue::Russian, cx));
    frame(cx);

    let told = heard.told();
    for word in [
        "Настройки",
        "Новые сессии",
        "Ведущий",
        "Меньше движения",
        "Размер шрифта",
    ] {
        assert!(told.iter().any(|line| line == word), "{word}: {told:#?}");
    }
    for gone in ["New sessions", "Orchestrator", "Reduce motion", "Font size"] {
        assert!(!told.iter().any(|line| line == gone), "{gone}: {told:#?}");
    }
    let menus = cx.update(|_, cx| cx.get_menus());
    let names: Vec<String> = menus
        .into_iter()
        .flatten()
        .map(|menu| menu.name.to_string())
        .collect();
    assert_eq!(
        names,
        ["Usta", "Правка", "Вид", "Сессия", "Окно", "Справка"]
    );
    cx.update(|window, _| {
        assert!(
            window.try_find(ids::setting("Orchestrator")).is_some(),
            "an id knows no tongue"
        );
    });
    cx.update(|_, cx| tongue::speak(Tongue::English, cx));
    frame(cx);
    assert!(heard.told().iter().any(|line| line == "New sessions"));
}

#[test]
fn the_chosen_tongue_is_spoken_from_the_start_and_can_be_let_go() {
    if ran_in_its_own_process() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("settings.json");
    std::fs::write(&file, r#"{ "tongue": "ru" }"#).unwrap();
    let heard = Arc::new(Heard::default());
    let mut cx = heard.context();
    let (shell, cx) = open(&mut cx, None);
    cx.update(|_, cx| prefs::install(Loaded::read(Some(file)), cx));
    assert_eq!(ade_words::tongue(), Tongue::Russian);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    assert!(heard.told().iter().any(|line| line == "Русский"));
    cx.update(|window, _| assert!(window.try_find(ids::SETTINGS_TONGUE).is_some()));
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.tongue = None));
    frame(cx);
    assert_eq!(ade_words::tongue(), Tongue::English);
    assert!(heard.told().iter().any(|line| line == "As in macOS"));
}

struct Stage {
    project: ProjectId,
    sessions: [SessionId; 2],
}

fn whole_sentences(here: usize) -> HashSet<&'static str> {
    let differs =
        |entry: &&Entry| !entry.said[here].is_empty() && entry.said[0] != entry.said[here];
    let texts = ade_words::ALL.iter().filter(differs);
    let texts = texts.flat_map(|entry| entry.said[0].iter().copied());
    let has_letters = |text: &&str| text.chars().any(char::is_alphabetic);
    let whole = texts.filter(|text| !text.contains('{'));
    whole.filter(has_letters).collect()
}

fn walks_through(shell: &Entity<Shell>, cx: &mut VisualTestContext, stage: &Stage) {
    let cockpit = cockpit(shell, cx);
    for session in stage.sessions {
        open_session(shell, cx, session);
        for tab in PanelTab::ALL {
            cockpit.update(cx, |cockpit, cx| cockpit.show_panel(tab, cx));
            frame(cx);
        }
    }
    cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    frame(cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_project(stage.project, cx));
    frame(cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
}

#[test]
fn no_english_sentence_is_left_on_the_main_screens_after_the_change() {
    if ran_in_its_own_process() {
        return;
    }
    let (project, working, ready, events) = world();
    let stage = Stage {
        project: project.id,
        sessions: [working.id, ready.id],
    };
    let heard = Arc::new(Heard::default());
    let mut cx = heard.context();
    let (shell, cx) = open(&mut cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    feed(&shell, cx, events);
    walks_through(&shell, cx, &stage);
    let told = heard.told();
    for (here, tongue, percent) in [(1, Tongue::Russian, 120), (2, Tongue::Kazakh, 110)] {
        let english = whole_sentences(here);
        let is_english = |line: &&String| english.contains(line.as_str());
        assert!(told.iter().filter(is_english).count() > 20);
        cx.update(|_, cx| tongue::speak(tongue, cx));
        let size = TextSize::nearest(percent);
        cx.update(|_, cx| prefs::change(cx, |prefs| prefs.text_size = size));
        cx.update(|_, cx| tongue::speak(tongue, cx));
        heard.told();
        walks_through(&shell, cx, &stage);
        let after = heard.told();
        let left: Vec<&String> = after.iter().filter(is_english).collect();
        assert!(left.is_empty(), "{tongue:?}: {left:#?}");
    }
}

#[test]
fn a_tongue_that_is_not_ready_is_not_spoken_in_a_release() {
    if ran_in_its_own_process() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("settings.json");
    std::fs::write(&file, r#"{ "tongue": "kk" }"#).unwrap();
    let heard = Arc::new(Heard::default());
    let mut cx = heard.context();
    let (_, cx) = open(&mut cx, None);
    let chosen = |cx: &mut VisualTestContext| {
        let loaded = Loaded::read(Some(file.clone()));
        cx.update(|_, cx| prefs::install(loaded, cx));
        ade_words::tongue()
    };
    let in_a_release = as_in_a_release(|| chosen(cx));
    let is_ready = Tongue::Kazakh.is_ready();
    assert_eq!(in_a_release == Tongue::Kazakh, is_ready, "{in_a_release:?}");
    assert_eq!(chosen(cx), Tongue::Kazakh);
}
