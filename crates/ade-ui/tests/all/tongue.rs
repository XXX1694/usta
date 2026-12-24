use std::sync::Arc;

use ade_ui::ids;
use ade_ui::tongue;
use ade_words::Tongue;
use gpui_kit::test::TestWindowExt;

use crate::own_process::ran_in_its_own_process;
use crate::support::heard::Heard;
use crate::support::{cockpit, frame, open};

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
    for gone in [
        "New sessions",
        "Orchestrator",
        "Reduce motion",
        "Font size",
    ] {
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
